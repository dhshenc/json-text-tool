fn main() {
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("macos") {
        println!("cargo:rerun-if-changed=macos/open_documents.m");
        cc::Build::new()
            .file("macos/open_documents.m")
            .flag("-fobjc-arc")
            .compile("open_documents");
        println!("cargo:rustc-link-lib=framework=AppKit");
    }
}
