//! Os módulos portáveis do app, compilados fora dele para rodar os testes no Linux.
//! Um módulo novo sem dependência do Tauri nem do macOS entra nesta lista.
#![allow(dead_code)]

#[path = "../../src-tauri/src/data.rs"]
mod data;
#[path = "../../src-tauri/src/database.rs"]
pub mod database;
#[path = "../../src-tauri/src/export.rs"]
pub mod export;
#[path = "../../src-tauri/src/face/mod.rs"]
pub mod face;
#[path = "../../src-tauri/src/protocol/mod.rs"]
pub mod protocol;
#[path = "../../src-tauri/src/summary.rs"]
pub mod summary;
#[path = "../../src-tauri/src/xiaomi.rs"]
pub mod xiaomi;
#[path = "../../src-tauri/src/worker.rs"]
pub mod worker;
