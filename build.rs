fn main() {
    let ayar = slint_build::CompilerConfiguration::new().with_style("fluent".into());
    slint_build::compile_with_config("ui/uygulama.slint", ayar).expect("arayüz derlenemedi");

    // Windows: simge, sürüm bilgisi ve manifest exe'ye gömülür.
    println!("cargo:rerun-if-changed=seher.ico");
    println!("cargo:rerun-if-changed=seher.manifest");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let mut r = winresource::WindowsResource::new();
        r.set_icon("seher.ico");
        r.set_manifest_file("seher.manifest");
        r.set("ProductName", "Seher");
        r.set("FileDescription", "Seher");
        r.set_language(0x041F);
        r.compile().expect("kaynak dosyası derlenemedi");
    }
}
