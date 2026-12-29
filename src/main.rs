#![windows_subsystem = "windows"]

mod ag;
mod ayar;
mod bildirim;
mod bilgi;
mod dini;
mod ezan;
mod guncelle;
mod kayit;
#[cfg(target_os = "macos")]
mod mac;
mod renk;
mod ses;
mod sistem;
mod uygulama;
mod vakit;
mod yer;
mod yerlesim;

fn main() {
    let secenek = std::env::args().nth(1).unwrap_or_default();
    if let Err(h) = uygulama::calistir(&secenek) {
        kayit::yaz(format!("SORUN: Açılamadı: {h}"));
        sistem::hata_goster(&format!("Seher açılamadı.\n\n{h}\n\nAyrıntı, programın yanındaki seher.log dosyasında."));
    }
}
