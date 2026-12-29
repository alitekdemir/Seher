/// Geri bildirimi alan betiğin adresi: önce ortam değişkeni (GitHub'da gizli değişken), yoksa `.env`.
fn bildirim_adresi() -> String {
    println!("cargo:rerun-if-env-changed=WEB_APP_URL");
    println!("cargo:rerun-if-changed=.env");
    let a = std::env::var("WEB_APP_URL").ok().filter(|a| !a.trim().is_empty())
        .or_else(|| std::fs::read_to_string(".env").ok()?.lines().find_map(|s| Some(s.trim().strip_prefix("WEB_APP_URL=")?.to_string())))
        .unwrap_or_default();
    let a = a.trim().trim_matches('"');
    assert!(a.is_empty() || a.starts_with("https://script.google.com/macros/s/") && a.ends_with("/exec"), "WEB_APP_URL beklenen biçimde değil");
    if a.is_empty() {
        println!("cargo:warning=WEB_APP_URL yok; geri bildirim yalnız GitHub'da yazılabilir");
    }
    a.into()
}

fn main() {
    let ayar = slint_build::CompilerConfiguration::new().with_style("fluent".into());
    slint_build::compile_with_config("ui/uygulama.slint", ayar).expect("arayüz derlenemedi");

    println!("cargo:rustc-env=SEHER_BILDIRIM={}", bildirim_adresi());

    // Windows: simge, sürüm bilgisi ve manifest exe'ye gömülür.
    println!("cargo:rerun-if-changed=seher.ico");
    println!("cargo:rerun-if-changed=seher-nokta.ico");
    println!("cargo:rerun-if-changed=seher.manifest");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let mut r = winresource::WindowsResource::new();
        r.set_icon("seher.ico");
        r.set_icon_with_id("seher-nokta.ico", "2"); // bildirim alanında yeni sürüm işareti
        r.set_manifest_file("seher.manifest");
        r.set("ProductName", "Seher");
        r.set("FileDescription", "Seher");
        r.set_language(0x041F);
        r.compile().expect("kaynak dosyası derlenemedi");
    }
}
