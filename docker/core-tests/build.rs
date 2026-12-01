// o mesmo protobuf que src-tauri/build.rs gera para o app
fn main() {
    let proto = "../../src-tauri/proto";
    let descriptors = protox::compile(["xiaomi.proto"], [proto]).expect("xiaomi.proto");
    prost_build::Config::new().compile_fds(descriptors).expect("prost");
    println!("cargo:rerun-if-changed={proto}");
}
