//! Xiaomi SPP protocol, ported from Gadgetbridge (AGPL-3.0-or-later),
//! `service/devices/xiaomi/` — Copyright (C) 2023-2024 Andreas Shimokawa,
//! José Rebelo, Yoran Vulker and contributors.
pub mod activity;
pub mod crypto;
pub mod daily;
pub mod manual;
pub mod packet;
pub mod schedule;
pub mod session;
pub mod sleep;

#[allow(clippy::all)]
pub mod pb {
    include!(concat!(env!("OUT_DIR"), "/xiaomi.rs"));
}
