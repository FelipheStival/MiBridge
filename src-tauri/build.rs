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

    tauri_build::build()
}
