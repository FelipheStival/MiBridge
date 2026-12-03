//! O lado do relógio, para os testes da sessão e da conexão.

use super::activity::crc32;
use super::crypto::{derive_block, hmac_sha256, Keys};
use super::packet::{v2, PacketV1, PacketV2, Parsed};
use super::pb;

pub const SECRET: [u8; 16] = [7; 16];
pub const PHONE: [u8; 16] = [1; 16];
pub const WATCH: [u8; 16] = [2; 16];

pub fn version_reply(version: u8) -> Vec<u8> {
    PacketV1 { channel: 0, flags: 0, opcode: 0, serial: 0, data_type: 0, payload: vec![version, 0, 0] }.encode()
}

/// Keys as the watch sees them (same derivation; directions are the app's).
pub fn keys() -> Keys {
    Keys::from_block(&derive_block(&SECRET, &PHONE, &WATCH))
}

pub fn nonce_reply() -> pb::Command {
    let hmac = hmac_sha256(&keys().decryption_key, &[&WATCH, &PHONE]).to_vec();
    pb::Command {
        r#type: 1,
        subtype: Some(26),
        auth: Some(pb::Account { device_verify: Some(pb::auth::DeviceVerify { nonce: WATCH.to_vec(), hmac }), ..Default::default() }),
        ..Default::default()
    }
}

pub fn auth_ok() -> pb::Command {
    pb::Command { r#type: 1, subtype: Some(27), ..Default::default() }
}

pub fn v2_from_watch(seq: u8, opcode: u8, body: Vec<u8>) -> Vec<u8> {
    let mut payload = vec![1, opcode];
    payload.extend(body);
    PacketV2 { kind: v2::DATA, seq, payload }.encode()
}

pub fn v2_sent(frame: &[u8]) -> PacketV2 {
    match PacketV2::parse(frame) { Parsed::Packet(p, _) => p, other => panic!("{other:?}") }
}

pub fn ctr_from_watch(data: &[u8]) -> Vec<u8> {
    let k = keys();
    let watch = Keys { encryption_key: k.decryption_key, ..k };
    watch.encrypt_ctr(data)
}


/// Um arquivo de atividade inteiro, mandado num bloco só.
pub fn file_from_watch(id: [u8; 7]) -> Vec<u8> {
    let mut data = id.to_vec();
    data.extend([0, 42]);
    data.extend(crc32(&data).to_le_bytes());
    let mut block = vec![1, 0, 1, 0];
    block.extend(&data);
    let mut payload = vec![5, 2];
    payload.extend(ctr_from_watch(&block));
    PacketV2 { kind: v2::DATA, seq: 4, payload }.encode()
}
