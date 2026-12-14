fn main() {
    // Android phones with 16 KB memory pages will not load a library laid
    // out for 4 KB ones, and newer phones warn about it when the app starts.
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("android") {
        println!("cargo:rustc-link-arg=-Wl,-z,max-page-size=16384");
    }
    tauri_build::build()
}
