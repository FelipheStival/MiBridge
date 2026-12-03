/// Os comandos do módulo do Bluetooth (`src/bluetooth.rs`); o Tauri gera as permissões deles.
const BLUETOOTH: &[&str] = &[
    "list_devices",
    "scan",
    "saved_watch",
    "forget_key",
    "connect",
    "disconnect",
    "xiaomi_open",
    "xiaomi_wait",
    "remember",
    "erase_watch_data",
    "list_watchfaces",
    "install_watchface",
    "delete_watchface",
    "confirm_file",
];

fn main() {
    // protobuf: compiled in pure Rust (no protoc needed)
    let descriptors = protox::compile(["xiaomi.proto"], ["proto"]).expect("xiaomi.proto");
    prost_build::Config::new().compile_fds(descriptors).expect("prost");
    println!("cargo:rerun-if-changed=proto");

    // IOBluetooth bridge (Bluetooth Classic is only reachable from Objective-C)
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("macos") {
        cc::Build::new()
            .file("native/bt.m")
            .flag("-fobjc-arc")
            .compile("btbridge");
        println!("cargo:rustc-link-lib=framework=Foundation");
        println!("cargo:rustc-link-lib=framework=IOBluetooth");
        println!("cargo:rerun-if-changed=native/bt.m");
    }

    let bluetooth = tauri_build::InlinedPlugin::new()
        .commands(BLUETOOTH)
        .default_permission(tauri_build::DefaultPermissionRule::AllowAllCommands);
    tauri_build::try_build(tauri_build::Attributes::new().plugin("bluetooth", bluetooth)).expect("tauri build");
}
