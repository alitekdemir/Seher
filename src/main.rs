#![windows_subsystem = "windows"]

mod ayar;
mod dini;
mod ezan;
mod renk;
mod ses;
mod sistem;
mod uygulama;
mod vakit;
mod yer;
mod yerlesim;

fn main() {
    if let Err(h) = uygulama::calistir() {
        // Pencere açılamadıysa nedeni dosyada kalsın; grafik programında konsol görünmez.
        let _ = std::fs::write(ayar::dizin().join("seher-hata.txt"), h.to_string());
    }
}
