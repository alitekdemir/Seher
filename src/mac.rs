//! macOS'a özel davranışlar: Dock'ta görünmeyen uygulama, menü çubuğu simgesi, `Seher.app` paketi.

use objc2::rc::Retained;
use objc2::runtime::{AnyObject, NSObject};
use objc2::{define_class, msg_send, sel, AnyThread, MainThreadMarker, MainThreadOnly};
use objc2_app_kit::*;
use objc2_foundation::*;
use slint::winit_030::winit::raw_window_handle::{HasWindowHandle, RawWindowHandle};
use slint::winit_030::winit::window::Window;
use std::cell::{Cell, RefCell};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::rc::Rc;

/// `kurulum/mac/Info.plist` içindeki kimlikle aynı olmalı.
const KIMLIK: &str = "io.github.alitekdemir.seher";

/// Menü çubuğundaki menünün komutları.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Komut {
    Ac = 1,
    YeniSurum,
    Ses,
    Gizle,
    Kapat,
}
const KOMUTLAR: [Komut; 5] = [Komut::Ac, Komut::YeniSurum, Komut::Ses, Komut::Gizle, Komut::Kapat];

/// Menü çubuğunda görünecekler. Değişmediyse simgeye dokunulmaz.
#[derive(Clone, PartialEq)]
pub struct Cubuk {
    /// Simgenin yanındaki yazı; boş olabilir.
    pub yazi: String,
    /// Menünün başındaki, tıklanmayan bilgi.
    pub bilgi: String,
    pub satirlar: Vec<(Komut, String)>,
}

thread_local! {
    static ISLEM: RefCell<Option<Rc<dyn Fn(Komut)>>> = const { RefCell::new(None) };
    static HEDEF: RefCell<Option<Retained<Hedef>>> = const { RefCell::new(None) };
    static SIMGE: RefCell<Option<(Retained<NSStatusItem>, Cubuk)>> = const { RefCell::new(None) };
    static HAZIR: Cell<bool> = const { Cell::new(false) };
}

fn yap(k: Komut) {
    // Menü kapanırken gelir; olay döngüsünde sırasını bekler.
    let _ = slint::invoke_from_event_loop(move || {
        let f = ISLEM.with_borrow(Clone::clone);
        if let Some(f) = f { f(k) }
    });
}

define_class!(
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "SeherHedef"]
    struct Hedef;

    impl Hedef {
        #[unsafe(method(sec:))]
        fn sec(&self, satir: &NSMenuItem) {
            if let Some(k) = KOMUTLAR.into_iter().find(|k| *k as isize == satir.tag()) {
                yap(k);
            }
        }
        /// Çalışan Seher'e yeniden çift tıklandı.
        #[unsafe(method(yenidenAc:yanit:))]
        fn yeniden_ac(&self, _olay: &AnyObject, _yanit: &AnyObject) {
            yap(Komut::Ac);
        }
    }
);

fn hedef(mt: MainThreadMarker) -> Retained<Hedef> {
    HEDEF.with_borrow_mut(|h| h.get_or_insert_with(|| unsafe { msg_send![Hedef::alloc(mt), init] }).clone())
}

pub fn menu_bagla(f: impl Fn(Komut) + 'static) {
    ISLEM.with_borrow_mut(|i| *i = Some(Rc::new(f)));
}

/// Menü çubuğundaki simge; `None` ise kaldırılır.
pub fn menu_cubugu(yeni: Option<Cubuk>) {
    let Some(mt) = MainThreadMarker::new() else { return };
    SIMGE.with_borrow_mut(|s| {
        let cubuk = NSStatusBar::systemStatusBar();
        let Some(yeni) = yeni else {
            if let Some((o, _)) = s.take() {
                cubuk.removeStatusItem(&o);
            }
            return;
        };
        if s.as_ref().is_some_and(|(_, eski)| *eski == yeni) {
            return;
        }
        let (oge, eski) = match s.take() {
            Some((o, e)) => (o, Some(e)),
            None => (cubuk.statusItemWithLength(NSVariableStatusItemLength), None),
        };
        if let Some(d) = oge.button(mt) {
            if eski.is_none() {
                let veri = NSData::with_bytes(include_bytes!("../kurulum/mac/menu.png"));
                if let Some(resim) = NSImage::initWithData(NSImage::alloc(), &veri) {
                    resim.setSize(NSSize::new(18.0, 18.0));
                    resim.setTemplate(true); // rengini açık ve koyu çubuğa göre sistem verir
                    d.setImage(Some(&resim));
                }
                d.setImagePosition(NSCellImagePosition::ImageLeft);
            }
            let bosluk = if yeni.yazi.is_empty() { "" } else { " " };
            d.setTitle(&NSString::from_str(&format!("{bosluk}{}", yeni.yazi)));
            d.setToolTip(Some(&NSString::from_str(&yeni.bilgi)));
        }
        // Menü açıkken yalnız bilgi satırı yenilenir; satırlar değişmedikçe menü yerinde kalır.
        let ayni = eski.is_some_and(|e| e.satirlar == yeni.satirlar);
        match oge.menu(mt).filter(|_| ayni).and_then(|m| m.itemAtIndex(0)) {
            Some(ilk) => ilk.setTitle(&NSString::from_str(&yeni.bilgi)),
            None => oge.setMenu(Some(&menu(mt, &yeni))),
        }
        *s = Some((oge, yeni));
    });
}

fn menu(mt: MainThreadMarker, c: &Cubuk) -> Retained<NSMenu> {
    let m = NSMenu::new(mt);
    m.setAutoenablesItems(false);
    let h = hedef(mt);
    let ekle = |yazi: &str, k: Option<Komut>| {
        let bos = NSString::new();
        let s = unsafe {
            NSMenuItem::initWithTitle_action_keyEquivalent(NSMenuItem::alloc(mt), &NSString::from_str(yazi), k.map(|_| sel!(sec:)), &bos)
        };
        if let Some(k) = k {
            s.setTag(k as isize);
            unsafe { s.setTarget(Some(&h)) };
        }
        s.setEnabled(k.is_some());
        m.addItem(&s);
    };
    ekle(&c.bilgi, None);
    m.addItem(&NSMenuItem::separatorItem(mt));
    for (k, yazi) in &c.satirlar {
        if *k == Komut::Kapat {
            m.addItem(&NSMenuItem::separatorItem(mt));
        }
        ekle(yazi, Some(*k));
    }
    m
}

/// Uygulamanın bir kez yapılan hazırlığı; olay döngüsü başladıktan sonra çağrılır.
fn hazirla(mt: MainThreadMarker) {
    if HAZIR.replace(true) {
        return;
    }
    // Paketteyken Info.plist da aynısını söyler; bu satır paketsiz çalışan programı da Dock'tan kaldırır.
    NSApplication::sharedApplication(mt).setActivationPolicy(NSApplicationActivationPolicy::Accessory);
    // Widget gizliyken macOS uygulamayı yavaşlatıp vakti geciktirmesin. Bilgisayarın uyumasını engellemez.
    let is = NSProcessInfo::processInfo()
        .beginActivityWithOptions_reason(NSActivityOptions::UserInitiatedAllowingIdleSystemSleep, &NSString::from_str("Namaz vaktini bekliyor"));
    std::mem::forget(is);
    let h = hedef(mt);
    let (sinif, olay) = (u32::from_be_bytes(*b"aevt"), u32::from_be_bytes(*b"rapp"));
    unsafe {
        let y = NSAppleEventManager::sharedAppleEventManager();
        let _: () = msg_send![&*y, setEventHandler: &*h, andSelector: sel!(yenidenAc:yanit:), forEventClass: sinif, andEventID: olay];
    }
}

/// Widget ve kutu bütün masaüstlerinde görünür, pencereler arasında geçerken çıkmaz.
pub fn kucuk_pencere(w: &Window) {
    let Some(mt) = MainThreadMarker::new() else { return };
    hazirla(mt);
    let Ok(RawWindowHandle::AppKit(h)) = w.window_handle().map(|h| h.as_raw()) else { return };
    let gorunum: &NSView = unsafe { h.ns_view.cast().as_ref() };
    if let Some(p) = gorunum.window() {
        p.setCollectionBehavior(NSWindowCollectionBehavior::CanJoinAllSpaces | NSWindowCollectionBehavior::Stationary | NSWindowCollectionBehavior::IgnoresCycle);
    }
}

/// Program `Seher.app` paketinin içindeyse paketin yolu.
fn paket(exe: &Path) -> Option<PathBuf> {
    let p = exe.parent()?.parent()?.parent()?;
    (exe.parent()?.ends_with("Contents/MacOS") && p.extension().is_some_and(|u| u == "app")).then(|| p.to_path_buf())
}
/// Paketin içine ayar yazılmaz: imzası bozulur, yeni sürüm gelince de silinir.
pub fn pakette() -> bool {
    std::env::current_exe().is_ok_and(|e| paket(&e).is_some())
}

/// Oturum açılınca çalışacak komut. Paket kimliğiyle açılır; yeri değişse de bulunur.
pub fn baslat_komutu(exe: &Path) -> Vec<String> {
    match paket(exe) {
        Some(_) => ["/usr/bin/open", "-g", "-b", KIMLIK].map(String::from).to_vec(),
        None => vec![exe.display().to_string()],
    }
}

pub fn hata_goster(metin: &str) {
    let _ = Command::new("osascript")
        .args(["-e", "on run argv", "-e", "display alert \"Seher\" message (item 1 of argv) as critical", "-e", "end run", metin])
        .output();
}

pub fn surum() -> String {
    let s = Command::new("sw_vers").arg("-productVersion").output().map(|c| String::from_utf8_lossy(&c.stdout).trim().to_string()).unwrap_or_default();
    format!("macOS {s}").trim().into()
}

#[cfg(test)]
mod testler {
    use super::*;

    #[test]
    fn paket_yolu() {
        assert_eq!(paket(Path::new("/Applications/Seher.app/Contents/MacOS/Seher")), Some("/Applications/Seher.app".into()));
        assert_eq!(paket(Path::new("/Users/ali/Downloads/Seher")), None);
        assert_eq!(baslat_komutu(Path::new("/tmp/Seher")), ["/tmp/Seher"]);
    }
}
