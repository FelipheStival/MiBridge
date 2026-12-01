//! Safe wrapper around the Objective-C IOBluetooth bridge (`native/bt.m`).
use std::ffi::CString;
use std::sync::mpsc::Sender;
use std::sync::OnceLock;

#[derive(Debug)]
pub enum BtEvent {
    Open,
    Data(Vec<u8>),
    Closed,
    Error(String),
    Info(String),
    Found { address: String, name: String },
    ScanDone(String),
}

static SINK: OnceLock<Sender<(u32, BtEvent)>> = OnceLock::new();

type Callback = extern "C" fn(u32, i32, *const u8, usize);

extern "C" {
    fn bt_init(callback: Callback);
    fn bt_list_paired();
    fn bt_scan();
    fn bt_connect(session: u32, address: *const std::ffi::c_char);
    fn bt_write(session: u32, data: *const u8, len: usize);
    fn bt_close(session: u32);
}

extern "C" fn on_event(session: u32, kind: i32, data: *const u8, len: usize) {
    // SAFETY: the bridge passes a buffer valid for `len` bytes during this call.
    let bytes = if len == 0 { Vec::new() } else { unsafe { std::slice::from_raw_parts(data, len) }.to_vec() };
    let text = || String::from_utf8_lossy(&bytes).into_owned();
    let event = match kind {
        1 => BtEvent::Open,
        2 => BtEvent::Data(bytes),
        3 => BtEvent::Closed,
        4 => BtEvent::Error(text()),
        5 => BtEvent::Info(text()),
        6 => {
            let t = text();
            let (address, name) = t.split_once('\t').unwrap_or((&t, ""));
            BtEvent::Found { address: address.into(), name: name.into() }
        }
        7 => BtEvent::ScanDone(text()),
        _ => return,
    };
    if let Some(sink) = SINK.get() {
        let _ = sink.send((session, event));
    }
}

pub fn init(sink: Sender<(u32, BtEvent)>) {
    let _ = SINK.set(sink);
    unsafe { bt_init(on_event) }
}

pub fn list_paired() {
    unsafe { bt_list_paired() }
}

pub fn scan() {
    unsafe { bt_scan() }
}

pub fn connect(session: u32, address: &str) {
    if let Ok(address) = CString::new(address) {
        unsafe { bt_connect(session, address.as_ptr()) }
    }
}

pub fn write(session: u32, data: &[u8]) {
    unsafe { bt_write(session, data.as_ptr(), data.len()) }
}

pub fn close(session: u32) {
    unsafe { bt_close(session) }
}
