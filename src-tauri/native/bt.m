// Thin IOBluetooth (RFCOMM/SPP) bridge. Every IOBluetooth call and callback runs on
// the main thread, whose run loop Tauri already drives.
#import <Foundation/Foundation.h>
#import <IOBluetooth/IOBluetooth.h>

enum { BT_OPEN = 1, BT_DATA = 2, BT_CLOSED = 3, BT_ERROR = 4, BT_INFO = 5, BT_FOUND = 6, BT_SCAN_DONE = 7 };

typedef void (*bt_callback)(uint32_t session, int kind, const uint8_t *data, size_t len);

static bt_callback gCallback = NULL;

static void emitText(uint32_t session, int kind, NSString *text) {
    NSData *d = [text dataUsingEncoding:NSUTF8StringEncoding];
    if (gCallback) gCallback(session, kind, d.bytes, d.length);
}

static NSString *describe(IOBluetoothDevice *device) {
    return [NSString stringWithFormat:@"%@\t%@", device.addressString ?: @"", device.name ?: @""];
}

#pragma mark - Connection

@interface BTLink : NSObject <IOBluetoothRFCOMMChannelDelegate>
@property uint32_t session;
@property(strong) IOBluetoothDevice *device;
@property(strong) IOBluetoothRFCOMMChannel *channel;
@property(strong) NSMutableArray<NSData *> *pending;
@property(strong) NSData *inFlight;
@property BOOL dead;
@end

static BTLink *gLink = nil;

@implementation BTLink

- (void)fail:(NSString *)message {
    if (self.dead) return;
    emitText(self.session, BT_ERROR, message);
    [self shutdown];
}

- (void)shutdown {
    if (self.dead) return;
    self.dead = YES;
    [self.channel setDelegate:nil];
    [self.channel closeChannel];
    [self.device closeConnection];
    self.channel = nil;
    [self.pending removeAllObjects];
}

// On recent macOS, performSDPQuery: never calls back when the device is not connected
// yet, so a reconnection must not depend on it.
- (void)start {
    BluetoothRFCOMMChannelID channelID = 0;
    if ([self cachedChannel:&channelID]) {
        [self openChannel:channelID];
    } else if (self.device.isConnected) {
        [self querySDP];
    } else {
        emitText(self.session, BT_INFO, @"Conectando ao relógio...");
        IOReturn r = [self.device openConnection:self];
        if (r != kIOReturnSuccess)
            [self fail:[NSString stringWithFormat:@"Não consegui conectar (0x%08x). O relógio está ligado, perto e com o Bluetooth do celular desligado?", r]];
    }
}

- (void)connectionComplete:(IOBluetoothDevice *)device status:(IOReturn)status {
    if (self.dead || self.channel) return;
    if (status != kIOReturnSuccess) {
        [self fail:[NSString stringWithFormat:@"O relógio não aceitou a conexão (0x%08x). Desligue o Bluetooth do celular e tente de novo.", status]];
        return;
    }
    [self querySDP];
}

- (void)querySDP {
    emitText(self.session, BT_INFO, @"Consultando os serviços do relógio (SDP)...");
    IOReturn r = [self.device performSDPQuery:self];
    if (r != kIOReturnSuccess)
        [self fail:[NSString stringWithFormat:@"Não consegui iniciar a consulta SDP (0x%08x).", r]];
}

/// The Serial Port channel from the service records macOS already knows.
- (BOOL)cachedChannel:(BluetoothRFCOMMChannelID *)channelID {
    IOBluetoothSDPServiceRecord *record = [self.device getServiceRecordForUUID:[IOBluetoothSDPUUID uuid16:0x1101]];
    return record && [record getRFCOMMChannelID:channelID] == kIOReturnSuccess;
}

- (void)sdpQueryComplete:(IOBluetoothDevice *)device status:(IOReturn)status {
    if (self.dead || self.channel) return;
    if (status != kIOReturnSuccess) {
        [self fail:[NSString stringWithFormat:@"O relógio não respondeu à consulta SDP (0x%08x). Desligue o Bluetooth do celular e tente de novo.", status]];
        return;
    }
    BluetoothRFCOMMChannelID channelID = 0;
    if (![self cachedChannel:&channelID]) {
        NSMutableArray *names = [NSMutableArray array];
        for (IOBluetoothSDPServiceRecord *s in device.services) [names addObject:[s getServiceName] ?: @"(sem nome)"];
        [self fail:[NSString stringWithFormat:@"Serviço Serial Port (0x1101) não encontrado. Serviços anunciados: %@", [names componentsJoinedByString:@", "]]];
        return;
    }
    [self openChannel:channelID];
}

- (void)openChannel:(BluetoothRFCOMMChannelID)channelID {
    emitText(self.session, BT_INFO, [NSString stringWithFormat:@"Abrindo canal RFCOMM %d...", channelID]);
    IOBluetoothRFCOMMChannel *channel = nil;
    IOReturn r = [self.device openRFCOMMChannelAsync:&channel withChannelID:channelID delegate:self];
    if (r != kIOReturnSuccess) {
        [self fail:[NSString stringWithFormat:@"Conexão RFCOMM recusada (0x%08x). Tente parear o relógio em Ajustes do Sistema > Bluetooth.", r]];
        return;
    }
    self.channel = channel;
}

- (void)rfcommChannelOpenComplete:(IOBluetoothRFCOMMChannel *)channel status:(IOReturn)error {
    if (self.dead) return;
    if (error != kIOReturnSuccess) {
        [self fail:[NSString stringWithFormat:@"Conexão RFCOMM recusada (0x%08x). Tente parear o relógio em Ajustes do Sistema > Bluetooth.", error]];
        return;
    }
    self.channel = channel;
    emitText(self.session, BT_OPEN, @"");
}

- (void)rfcommChannelData:(IOBluetoothRFCOMMChannel *)channel data:(void *)data length:(size_t)length {
    if (!self.dead && gCallback) gCallback(self.session, BT_DATA, data, length);
}

- (void)rfcommChannelClosed:(IOBluetoothRFCOMMChannel *)channel {
    if (self.dead) return;
    emitText(self.session, BT_CLOSED, @"");
    [self shutdown];
}

- (void)enqueue:(NSData *)data {
    if (self.dead || !self.channel) return;
    NSUInteger mtu = MAX((NSUInteger)[self.channel getMTU], (NSUInteger)1);
    for (NSUInteger off = 0; off < data.length; off += mtu)
        [self.pending addObject:[data subdataWithRange:NSMakeRange(off, MIN(mtu, data.length - off))]];
    [self pump];
}

- (void)pump {
    if (self.dead || self.inFlight || self.pending.count == 0) return;
    // inFlight keeps the buffer alive until the write completes
    self.inFlight = self.pending.firstObject;
    [self.pending removeObjectAtIndex:0];
    IOReturn r = [self.channel writeAsync:(void *)self.inFlight.bytes length:(UInt16)self.inFlight.length refcon:NULL];
    if (r != kIOReturnSuccess) [self fail:[NSString stringWithFormat:@"Falha ao enviar dados (0x%08x)", r]];
}

- (void)rfcommChannelWriteComplete:(IOBluetoothRFCOMMChannel *)channel refcon:(void *)refcon status:(IOReturn)error {
    if (self.dead) return;
    self.inFlight = nil;
    if (error != kIOReturnSuccess) {
        [self fail:[NSString stringWithFormat:@"Falha ao enviar dados (0x%08x)", error]];
        return;
    }
    [self pump];
}

@end

#pragma mark - Inquiry

@interface BTScan : NSObject <IOBluetoothDeviceInquiryDelegate>
@property(strong) IOBluetoothDeviceInquiry *inquiry;
@end

static BTScan *gScan = nil;

@implementation BTScan
- (void)deviceInquiryDeviceFound:(IOBluetoothDeviceInquiry *)sender device:(IOBluetoothDevice *)device {
    emitText(0, BT_FOUND, describe(device));
}
- (void)deviceInquiryDeviceNameUpdated:(IOBluetoothDeviceInquiry *)sender device:(IOBluetoothDevice *)device devicesRemaining:(uint32_t)remaining {
    emitText(0, BT_FOUND, describe(device));
}
- (void)deviceInquiryComplete:(IOBluetoothDeviceInquiry *)sender error:(IOReturn)error aborted:(BOOL)aborted {
    emitText(0, BT_SCAN_DONE, error == kIOReturnSuccess ? @"" : [NSString stringWithFormat:@"Busca falhou (0x%08x)", error]);
}
@end

#pragma mark - C API

void bt_init(bt_callback callback) { gCallback = callback; }

void bt_list_paired(void) {
    dispatch_async(dispatch_get_main_queue(), ^{
        for (IOBluetoothDevice *d in [IOBluetoothDevice pairedDevices]) emitText(0, BT_FOUND, describe(d));
    });
}

void bt_scan(void) {
    dispatch_async(dispatch_get_main_queue(), ^{
        [gScan.inquiry stop];
        gScan = [BTScan new];
        gScan.inquiry = [IOBluetoothDeviceInquiry inquiryWithDelegate:gScan];
        gScan.inquiry.updateNewDeviceNames = YES;
        IOReturn r = [gScan.inquiry start];
        if (r != kIOReturnSuccess)
            emitText(0, BT_SCAN_DONE, [NSString stringWithFormat:@"Não consegui iniciar a busca (0x%08x). Verifique a permissão de Bluetooth.", r]);
    });
}

void bt_connect(uint32_t session, const char *address) {
    NSString *addr = [NSString stringWithUTF8String:address];
    dispatch_async(dispatch_get_main_queue(), ^{
        [gScan.inquiry stop];
        [gLink shutdown];
        gLink = [BTLink new];
        gLink.session = session;
        gLink.pending = [NSMutableArray array];
        gLink.device = [IOBluetoothDevice deviceWithAddressString:addr];
        if (!gLink.device) {
            [gLink fail:@"Endereço Bluetooth inválido."];
            return;
        }
        [gLink start];
    });
}

void bt_write(uint32_t session, const uint8_t *data, size_t len) {
    NSData *copy = [NSData dataWithBytes:data length:len];
    dispatch_async(dispatch_get_main_queue(), ^{
        if (gLink.session == session) [gLink enqueue:copy];
    });
}

void bt_close(uint32_t session) {
    dispatch_async(dispatch_get_main_queue(), ^{
        if (gLink.session == session) [gLink shutdown];
    });
}
