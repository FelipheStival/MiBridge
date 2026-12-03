//! SPP framing, ported from `XiaomiSppPacketV1.java` and `XiaomiSppPacketV2.java`.

pub const V1_PREAMBLE: [u8; 3] = [0xba, 0xdc, 0xfe];
pub const V1_EPILOGUE: u8 = 0xef;
pub const V2_PREAMBLE: [u8; 2] = [0xa5, 0xa5];

pub mod v1 {
    pub const CHANNEL_VERSION: u8 = 0;
    pub const CHANNEL_PROTO_RX: u8 = 1;
    pub const CHANNEL_PROTO_TX: u8 = 2;
    pub const CHANNEL_ACTIVITY: u8 = 3;
    /// Bulk data to the watch (watch faces).
    pub const CHANNEL_MASS: u8 = 5;
    pub const DATA_PLAIN: u8 = 0;
    pub const DATA_ENCRYPTED: u8 = 1;
    pub const DATA_AUTH: u8 = 2;
    pub const OPCODE_READ: u8 = 0;
    pub const OPCODE_SEND: u8 = 2;
    pub const FLAG: u8 = 0x80;
    pub const NEEDS_RESPONSE: u8 = 0x40;
}

pub mod v2 {
    pub const NACK: u8 = 0;
    pub const ACK: u8 = 1;
    pub const SESSION_CONFIG: u8 = 2;
    pub const DATA: u8 = 3;
    pub const CHANNEL_PROTOBUF: u8 = 1;
    /// Bulk data to the watch; not encrypted.
    pub const CHANNEL_DATA: u8 = 2;
    pub const CHANNEL_ACTIVITY: u8 = 5;
    pub const OPCODE_PLAINTEXT: u8 = 1;
    pub const OPCODE_ENCRYPTED: u8 = 2;
    /// Start-session request, copied from the official app (see the Java source).
    pub const SESSION_START: [u8; 22] = [
        1, 1, 3, 0, 1, 0, 0, // version 1.0.0
        2, 2, 0, 0x00, 0xfc, // max frame size 64512
        3, 2, 0, 0x20, 0x00, // tx window 32
        4, 2, 0, 0x10, 0x27, // send timeout 10000 ms
    ];
}

#[derive(Debug, Clone, PartialEq)]
pub struct PacketV1 {
    pub channel: u8,
    pub flags: u8,
    pub opcode: u8,
    pub serial: u8,
    pub data_type: u8,
    pub payload: Vec<u8>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PacketV2 {
    pub kind: u8,
    pub seq: u8,
    pub payload: Vec<u8>,
}

/// Result of trying to take one packet from the start of the receive buffer.
#[derive(Debug, PartialEq)]
pub enum Parsed<T> {
    Incomplete,
    /// Drop this many bytes and try again.
    Skip(usize),
    Packet(T, usize),
}

impl PacketV1 {
    pub fn encode(&self) -> Vec<u8> {
        let mut out = V1_PREAMBLE.to_vec();
        out.push(self.channel & 0x0f);
        out.push(self.flags);
        out.extend_from_slice(&((self.payload.len() + 3) as u16).to_le_bytes());
        out.extend_from_slice(&[self.opcode, self.serial, self.data_type]);
        out.extend_from_slice(&self.payload);
        out.push(V1_EPILOGUE);
        out
    }

    pub fn parse(buf: &[u8]) -> Parsed<PacketV1> {
        if let Some(skip) = resync(buf, &V1_PREAMBLE) {
            return Parsed::Skip(skip);
        }
        if buf.len() < 7 {
            return Parsed::Incomplete;
        }
        let length = u16::from_le_bytes([buf[5], buf[6]]) as usize;
        if length < 3 {
            return Parsed::Skip(1);
        }
        let total = length + 8;
        if buf.len() < total {
            return Parsed::Incomplete;
        }
        if buf[total - 1] != V1_EPILOGUE {
            return Parsed::Skip(1);
        }
        Parsed::Packet(
            PacketV1 {
                channel: buf[3] & 0x0f,
                flags: buf[4],
                opcode: buf[7],
                serial: buf[8],
                data_type: buf[9],
                payload: buf[10..total - 1].to_vec(),
            },
            total,
        )
    }
}

impl PacketV2 {
    pub fn encode(&self) -> Vec<u8> {
        let mut out = V2_PREAMBLE.to_vec();
        out.push(self.kind & 0x0f);
        out.push(self.seq);
        out.extend_from_slice(&(self.payload.len() as u16).to_le_bytes());
        out.extend_from_slice(&crc16(&self.payload).to_le_bytes());
        out.extend_from_slice(&self.payload);
        out
    }

    pub fn parse(buf: &[u8]) -> Parsed<PacketV2> {
        if let Some(skip) = resync(buf, &V2_PREAMBLE) {
            return Parsed::Skip(skip);
        }
        if buf.len() < 8 {
            return Parsed::Incomplete;
        }
        let total = 8 + u16::from_le_bytes([buf[4], buf[5]]) as usize;
        if buf.len() < total {
            return Parsed::Incomplete;
        }
        let payload = buf[8..total].to_vec();
        if crc16(&payload) != u16::from_le_bytes([buf[6], buf[7]]) {
            return Parsed::Skip(total);
        }
        Parsed::Packet(PacketV2 { kind: buf[2] & 0x0f, seq: buf[3], payload }, total)
    }
}

/// `Some(n)` when the buffer does not start with the preamble: n bytes to discard.
fn resync(buf: &[u8], preamble: &[u8]) -> Option<usize> {
    let n = buf.len().min(preamble.len());
    if buf[..n] == preamble[..n] {
        return None;
    }
    Some(buf.iter().skip(1).position(|&b| b == preamble[0]).map_or(buf.len(), |p| p + 1))
}

/// CRC-16/ARC (poly 0x8005 reflected, init 0).
pub fn crc16(data: &[u8]) -> u16 {
    data.iter().fold(0u16, |mut crc, &byte| {
        crc ^= byte as u16;
        for _ in 0..8 {
            crc = if crc & 1 != 0 { (crc >> 1) ^ 0xa001 } else { crc >> 1 };
        }
        crc
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crc16_arc_check_value() {
        assert_eq!(crc16(b"123456789"), 0xbb3d);
    }

    #[test]
    fn v1_version_request_bytes() {
        let packet = PacketV1 {
            channel: v1::CHANNEL_VERSION,
            flags: v1::FLAG | v1::NEEDS_RESPONSE,
            opcode: v1::OPCODE_READ,
            serial: 0,
            data_type: v1::DATA_PLAIN,
            payload: vec![],
        };
        let bytes = [0xba, 0xdc, 0xfe, 0x00, 0xc0, 0x03, 0x00, 0x00, 0x00, 0x00, 0xef];
        assert_eq!(packet.encode(), bytes);
        assert_eq!(PacketV1::parse(&bytes), Parsed::Packet(packet, 11));
    }

    #[test]
    fn v1_partial_and_garbage() {
        let bytes = [0xba, 0xdc, 0xfe, 0x00, 0x00, 0x04, 0x00, 0x00, 0x00, 0x00, 0x02, 0xef];
        for cut in 0..bytes.len() {
            assert_eq!(PacketV1::parse(&bytes[..cut]), Parsed::Incomplete, "cut {cut}");
        }
        assert_eq!(PacketV1::parse(&[1, 2, 0xba, 0xdc]), Parsed::Skip(2));
        assert_eq!(PacketV1::parse(&[1, 2, 3]), Parsed::Skip(3));
    }

    #[test]
    fn v2_round_trip_and_bad_checksum() {
        let packet = PacketV2 { kind: v2::DATA, seq: 7, payload: b"123456789".to_vec() };
        let mut bytes = packet.encode();
        assert_eq!(bytes[..8], [0xa5, 0xa5, 3, 7, 9, 0, 0x3d, 0xbb]);
        assert_eq!(PacketV2::parse(&bytes), Parsed::Packet(packet, 17));
        assert_eq!(PacketV2::parse(&bytes[..10]), Parsed::Incomplete);
        bytes[16] ^= 1;
        assert_eq!(PacketV2::parse(&bytes), Parsed::Skip(17));
    }
}
