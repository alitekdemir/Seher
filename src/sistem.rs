//! İşletim sistemine özel davranışlar. Windows dışındaki sistemlerde yalnız ortak olanlar çalışır.

use slint::winit_030::winit::window::Window;
use crate::yerlesim::{Alan, Cubuk};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, Receiver};

pub fn klasor_ac(yol: &Path) {
    let _ = std::fs::create_dir_all(yol);
    let komut = if cfg!(windows) { "explorer" } else if cfg!(target_os = "macos") { "open" } else { "xdg-open" };
    let _ = std::process::Command::new(komut).arg(yol).spawn();
}

/// Ses dosyası seçme penceresini açar. Pencere kapanınca seçilen dosyalar, böyle bir pencere yoksa `None` gelir.
pub fn dosya_sec(w: &Window) -> Receiver<Option<Vec<PathBuf>>> {
    let (ver, al) = channel();
    let sahip = pencere_no(w);
    // Ayrı iş parçacığı: seçim sürerken geri sayım durmasın.
    std::thread::spawn(move || {
        let _ = ver.send(dosya_penceresi(sahip));
    });
    al
}

#[cfg(windows)]
pub use windows::*;

#[cfg(windows)]
mod windows {
    use super::*;
    use slint::winit_030::winit::raw_window_handle::{HasWindowHandle, RawWindowHandle};
    use std::ptr::{null, null_mut};
    use std::sync::atomic::{AtomicBool, AtomicIsize, Ordering};
    use windows_sys::Win32::Foundation::*;
    use windows_sys::Win32::Graphics::Dwm::DwmSetWindowAttribute;
    use windows_sys::Win32::Graphics::Gdi::{GetMonitorInfoW, MonitorFromPoint, MonitorFromWindow, MONITORINFO, MONITOR_DEFAULTTONEAREST};
    use windows_sys::Win32::System::Registry::*;
    use windows_sys::Win32::UI::Controls::Dialogs::*;
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::*;
    use windows_sys::Win32::UI::Shell::{DefSubclassProc, SetWindowSubclass};
    use windows_sys::Win32::UI::WindowsAndMessaging::*;

    /// Windows'un ana ses düzeyi (0-1). COM nesnesi oluşturulduğu iş parçacığında kullanılır.
    pub struct SesOlcer(Option<ses_com::IAudioEndpointVolume>);
    use ::windows::Win32::Media::Audio::Endpoints as ses_com;
    impl SesOlcer {
        pub fn yeni() -> Self {
            use ::windows::Win32::Media::Audio::{eConsole, eRender, IMMDeviceEnumerator, MMDeviceEnumerator};
            use ::windows::Win32::System::Com::{CoCreateInstance, CoInitializeEx, CLSCTX_ALL, COINIT_MULTITHREADED};
            SesOlcer(unsafe {
                let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
                CoCreateInstance::<_, IMMDeviceEnumerator>(&MMDeviceEnumerator, None, CLSCTX_ALL)
                    .and_then(|e| e.GetDefaultAudioEndpoint(eRender, eConsole))
                    .and_then(|a| a.Activate(CLSCTX_ALL, None))
                    .ok()
            })
        }
        pub fn duzey(&self) -> Option<f32> {
            unsafe { self.0.as_ref()?.GetMasterVolumeLevelScalar().ok() }
        }
    }

    fn hwnd(w: &Window) -> HWND {
        match w.window_handle().map(|h| h.as_raw()) {
            Ok(RawWindowHandle::Win32(h)) => h.hwnd.get() as HWND,
            _ => null_mut(),
        }
    }
    fn utf16(s: &str) -> Vec<u16> {
        s.encode_utf16().chain([0]).collect()
    }
    pub fn pencere_no(w: &Window) -> isize {
        hwnd(w) as isize
    }

    pub fn dosya_penceresi(sahip: isize) -> Option<Vec<PathBuf>> {
        let suzgec = utf16("Ses dosyaları (MP3, WAV, OGG)\0*.mp3;*.wav;*.ogg\0");
        let baslik = utf16("Ses ekle");
        let mut ad = vec![0u16; 32 * 1024];
        let secildi = unsafe {
            let mut o: OPENFILENAMEW = std::mem::zeroed();
            o.lStructSize = size_of::<OPENFILENAMEW>() as u32;
            o.hwndOwner = sahip as HWND;
            o.lpstrFilter = suzgec.as_ptr();
            o.lpstrTitle = baslik.as_ptr();
            o.lpstrFile = ad.as_mut_ptr();
            o.nMaxFile = ad.len() as u32;
            o.Flags = OFN_EXPLORER | OFN_FILEMUSTEXIST | OFN_ALLOWMULTISELECT | OFN_NOCHANGEDIR | OFN_HIDEREADONLY;
            GetOpenFileNameW(&mut o) != 0
        };
        if !secildi {
            return Some(Vec::new());
        }
        // Tek dosyada tam yol; birden çoğunda önce klasör, sonra adlar gelir.
        let p: Vec<PathBuf> = ad.split(|&c| c == 0).take_while(|x| !x.is_empty()).map(|x| String::from_utf16_lossy(x).into()).collect();
        Some(match p.as_slice() {
            [klasor, adlar @ ..] if !adlar.is_empty() => adlar.iter().map(|a| klasor.join(a)).collect(),
            _ => p,
        })
    }

    fn sinif(h: HWND) -> String {
        let mut ad = [0u16; 64];
        let n = unsafe { GetClassNameW(h, ad.as_mut_ptr(), 64) };
        String::from_utf16_lossy(&ad[..n.max(0) as usize])
    }

    /// Windows küçük pencerelere en az boyut dayatır ve tıklanan pencereye odak verir; ikisi de istenmez.
    unsafe extern "system" fn alt_islem(h: HWND, m: u32, w: WPARAM, l: LPARAM, _: usize, _: usize) -> LRESULT {
        match m {
            WM_GETMINMAXINFO => {
                let s = DefSubclassProc(h, m, w, l);
                (*(l as *mut MINMAXINFO)).ptMinTrackSize = POINT { x: 1, y: 1 };
                s
            }
            // winit görünürlük ya da katman değişince stili baştan yazar; bizim bitler kalsın.
            WM_STYLECHANGING if w as i32 == GWL_EXSTYLE => {
                let s = l as *mut STYLESTRUCT;
                (*s).styleNew = (*s).styleNew & !WS_EX_APPWINDOW | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE;
                if KATMANLI.load(Ordering::SeqCst) == h as isize {
                    (*s).styleNew |= WS_EX_LAYERED;
                    if GECIRGEN.load(Ordering::SeqCst) { (*s).styleNew |= WS_EX_TRANSPARENT; }
                }
                0
            }
            WM_MOUSEACTIVATE => MA_NOACTIVATE as LRESULT,
            _ => DefSubclassProc(h, m, w, l),
        }
    }

    /// Görev çubuğunda düğmesi olmayan, odak almayan küçük pencere.
    pub fn kucuk_pencere(w: &Window, yuvarlak: bool) {
        let h = hwnd(w);
        unsafe {
            SetWindowSubclass(h, Some(alt_islem), 1, 0);
            let ex = GetWindowLongPtrW(h, GWL_EXSTYLE);
            if ex as u32 & WS_EX_TOOLWINDOW == 0 {
                // Görev çubuğu düğmesi ancak pencere gizlenip yeniden gösterilince kalkar.
                let gorunur = IsWindowVisible(h) != 0;
                if gorunur { ShowWindow(h, SW_HIDE); }
                SetWindowLongPtrW(h, GWL_EXSTYLE, ex); // gerekli bitleri alt_islem ekler
                if gorunur { ShowWindow(h, SW_SHOWNA); }
            }
        }
        kose(w, yuvarlak);
    }

    /// Tıklamayı alttaki pencereye geçirebilen pencere ve o an geçirip geçirmediği.
    static KATMANLI: AtomicIsize = AtomicIsize::new(0);
    static GECIRGEN: AtomicBool = AtomicBool::new(false);

    /// Doğruysa fare pencereyi yokmuş gibi geçer.
    pub fn gecirgen_yap(w: &Window, evet: bool) {
        let h = hwnd(w);
        let katmanli = KATMANLI.load(Ordering::SeqCst) == h as isize;
        if !evet && !katmanli || katmanli && GECIRGEN.load(Ordering::SeqCst) == evet {
            return;
        }
        KATMANLI.store(h as isize, Ordering::SeqCst);
        GECIRGEN.store(evet, Ordering::SeqCst);
        unsafe {
            // Gereken bitleri alt_islem ekler; geçirgenliği kaldırmak için burada silinir.
            SetWindowLongPtrW(h, GWL_EXSTYLE, GetWindowLongPtrW(h, GWL_EXSTYLE) & !(WS_EX_TRANSPARENT as isize));
            SetLayeredWindowAttributes(h, 0, 255, LWA_ALPHA);
        }
    }

    pub fn fare_yeri() -> Option<(i32, i32)> {
        unsafe {
            let mut n: POINT = std::mem::zeroed();
            (GetCursorPos(&mut n) != 0).then_some((n.x, n.y))
        }
    }

    /// Verilen ekranın görev çubuğu dışındaki alanı ve alttaki görev çubuğu. `k`: ölçek.
    pub fn is_alani(ekran: Alan, k: f32) -> (Alan, Option<Cubuk>) {
        let alan = |r: RECT| Alan { x: r.left, y: r.top, w: r.right - r.left, h: r.bottom - r.top };
        unsafe {
            let m = MonitorFromPoint(POINT { x: ekran.x + ekran.w / 2, y: ekran.y + ekran.h / 2 }, MONITOR_DEFAULTTONEAREST);
            let mut mi: MONITORINFO = std::mem::zeroed();
            mi.cbSize = size_of::<MONITORINFO>() as u32;
            if GetMonitorInfoW(m, &mut mi) == 0 {
                return (ekran, None);
            }
            // Birinci ekranınki ve öteki ekranlarınki ayrı sınıflardır.
            let mut h = FindWindowW(utf16("Shell_TrayWnd").as_ptr(), null());
            let ikinci = utf16("Shell_SecondaryTrayWnd");
            if !h.is_null() && MonitorFromWindow(h, MONITOR_DEFAULTTONEAREST) != m {
                h = null_mut();
                loop {
                    h = FindWindowExW(null_mut(), h, ikinci.as_ptr(), null());
                    if h.is_null() || MonitorFromWindow(h, MONITOR_DEFAULTTONEAREST) == m {
                        break;
                    }
                }
            }
            let kutu = |h: HWND| {
                let mut r: RECT = std::mem::zeroed();
                (!h.is_null() && IsWindowVisible(h) != 0 && GetWindowRect(h, &mut r) != 0).then(|| alan(r))
            };
            let cubuk = kutu(h).filter(|c| c.w > c.h && c.h > 8 && c.alt() >= ekran.alt()).map(|mut c| {
                // Kendini gizleyen çubuk ekranın dışına kayar; yeri görünürken olduğu yer sayılır.
                c.y = c.y.min(ekran.alt() - c.h);
                let saat = kutu(FindWindowExW(h, null_mut(), utf16("TrayNotifyWnd").as_ptr(), null()));
                let saat_x = saat.filter(|s| s.w > 0 && s.w < c.w / 2).map_or(c.sag() - (120.0 * k) as i32, |s| s.x);
                Cubuk { alan: c, saat_x }
            });
            (alan(mi.rcWork), cubuk)
        }
    }

    /// Windows 11 köşeleri yuvarlar; eski sürümler bunu yok sayar.
    pub fn kose(w: &Window, yuvarlak: bool) {
        let v: i32 = if yuvarlak { 3 } else { 1 };
        unsafe { DwmSetWindowAttribute(hwnd(w), 33, &v as *const _ as _, 4) };
    }

    /// Görev çubuğu tıklanınca üstte duran pencerelerin de önüne geçer; o zaman yeniden öne al.
    pub fn one_al(w: &Window) {
        let h = hwnd(w);
        unsafe {
            let mut u = GetWindow(h, GW_HWNDPREV);
            while !u.is_null() {
                if IsWindowVisible(u) != 0 && matches!(sinif(u).as_str(), "Shell_TrayWnd" | "Shell_SecondaryTrayWnd") {
                    SetWindowPos(h, HWND_TOPMOST, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE);
                    return;
                }
                u = GetWindow(u, GW_HWNDPREV);
            }
        }
    }

    /// Son çağrıdan beri `w` dışında bir yere tıklandı ya da Esc'e basıldı mı?
    /// Menü odak almadığı için "odak gitti" olayı gelmez; tuşlara doğrudan bakılır.
    pub fn disari_tiklandi(w: &Window) -> bool {
        unsafe {
            let basildi = |t: u16| GetAsyncKeyState(t as i32) != 0;
            // Hepsi okunur ki eski basışlar sonraki çağrıya kalmasın.
            let fare = [VK_LBUTTON, VK_RBUTTON, VK_MBUTTON].map(basildi).contains(&true);
            let esc = basildi(VK_ESCAPE);
            let (mut n, mut r): (POINT, RECT) = std::mem::zeroed();
            GetCursorPos(&mut n);
            GetWindowRect(hwnd(w), &mut r);
            let icinde = (r.left..r.right).contains(&n.x) && (r.top..r.bottom).contains(&n.y);
            esc || fare && !icinde
        }
    }

    /// Windows'ta uygulamalar için seçili kip koyu mu?
    pub fn koyu_mu(_: &Window) -> Option<bool> {
        let (yol, ad) = (utf16(r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize"), utf16("AppsUseLightTheme"));
        let (mut v, mut n) = (0u32, 4u32);
        let s = unsafe { RegGetValueW(HKEY_CURRENT_USER, yol.as_ptr(), ad.as_ptr(), RRF_RT_REG_DWORD, null_mut(), &mut v as *mut _ as _, &mut n) };
        (s == 0).then_some(v == 0)
    }

    /// Öndeki pencere, widget'ın bulunduğu ekranın tamamını kaplıyor mu?
    pub fn tam_ekran_var(w: &Window) -> bool {
        unsafe {
            let (h, on) = (hwnd(w), GetForegroundWindow());
            // Masaüstü, görev görünümü ve Alt+Tab da ekranı kaplar ama tam ekran uygulama değildir.
            const KABUK: [&str; 7] = ["Progman", "WorkerW", "Shell_TrayWnd", "#32769", "MultitaskingViewFrame", "XamlExplorerHostIslandWindow", "ForegroundStaging"];
            if on.is_null() || on == h || on == GetDesktopWindow() || on == GetShellWindow() || KABUK.contains(&sinif(on).as_str()) {
                return false;
            }
            let ekran = MonitorFromWindow(h, MONITOR_DEFAULTTONEAREST);
            let mut mi: MONITORINFO = std::mem::zeroed();
            mi.cbSize = size_of::<MONITORINFO>() as u32;
            let mut r: RECT = std::mem::zeroed();
            if MonitorFromWindow(on, MONITOR_DEFAULTTONEAREST) != ekran || GetMonitorInfoW(ekran, &mut mi) == 0 || GetWindowRect(on, &mut r) == 0 {
                return false;
            }
            let e = mi.rcMonitor;
            // Büyütülmüş sıradan pencerenin başlık çubuğu vardır; tam ekranın yoktur.
            let baslik = GetWindowLongPtrW(on, GWL_STYLE) as u32 & WS_CAPTION == WS_CAPTION;
            !baslik && r.left <= e.left && r.top <= e.top && r.right >= e.right && r.bottom >= e.bottom
        }
    }

    const ANAHTAR: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";

    pub fn baslat_acik() -> bool {
        unsafe {
            RegGetValueW(HKEY_CURRENT_USER, utf16(ANAHTAR).as_ptr(), utf16("Seher").as_ptr(), RRF_RT_REG_SZ,
                null_mut(), null_mut(), null_mut()) == ERROR_SUCCESS
        }
    }

    pub fn baslat_ayarla(acik: bool) {
        unsafe {
            let (anahtar, ad) = (utf16(ANAHTAR), utf16("Seher"));
            if acik {
                let Ok(exe) = std::env::current_exe() else { return };
                let v = utf16(&format!("\"{}\"", exe.display()));
                RegSetKeyValueW(HKEY_CURRENT_USER, anahtar.as_ptr(), ad.as_ptr(), REG_SZ, v.as_ptr() as _, v.len() as u32 * 2);
            } else {
                RegDeleteKeyValueW(HKEY_CURRENT_USER, anahtar.as_ptr(), ad.as_ptr());
            }
        }
    }
}

#[cfg(not(windows))]
pub use diger::*;

#[cfg(not(windows))]
mod diger {
    use super::*;
    use std::process::Command;

    pub struct SesOlcer;
    impl SesOlcer {
        pub fn yeni() -> Self {
            SesOlcer
        }
        pub fn duzey(&self) -> Option<f32> {
            None
        }
    }

    pub fn pencere_no(_: &Window) -> isize {
        0
    }

    pub fn dosya_penceresi(_: isize) -> Option<Vec<PathBuf>> {
        let komutlar: &[(&str, &[&str])] = if cfg!(target_os = "macos") {
            &[("osascript", &["-e", "POSIX path of (choose file of type {\"mp3\", \"wav\", \"ogg\"})"])]
        } else {
            &[
                ("zenity", &["--file-selection", "--multiple", "--separator=\n", "--title=Ses ekle", "--file-filter=Ses dosyaları | *.mp3 *.wav *.ogg"]),
                ("kdialog", &["--multiple", "--separate-output", "--getopenfilename", ".", "*.mp3 *.wav *.ogg"]),
            ]
        };
        komutlar.iter().find_map(|(ad, p)| Command::new(ad).args(*p).output().ok())
            .map(|c| String::from_utf8_lossy(&c.stdout).lines().map(PathBuf::from).collect())
    }

    pub fn kucuk_pencere(_: &Window, _: bool) {}
    pub fn kose(_: &Window, _: bool) {}
    pub fn one_al(_: &Window) {}
    // Farenin yeri başka pencerelerin üstündeyken okunamadığı için tıklama geçirme yalnız Windows'ta var.
    pub fn gecirgen_yap(_: &Window, _: bool) {}
    pub fn fare_yeri() -> Option<(i32, i32)> {
        None
    }
    pub fn is_alani(ekran: Alan, _: f32) -> (Alan, Option<Cubuk>) {
        (ekran, None)
    }
    pub fn disari_tiklandi(w: &Window) -> bool {
        !w.has_focus() // menü açılırken odak alır; başka yere tıklanınca kaybeder
    }
    pub fn koyu_mu(w: &Window) -> Option<bool> {
        w.theme().map(|t| t == slint::winit_030::winit::window::Theme::Dark)
    }
    pub fn tam_ekran_var(_: &Window) -> bool {
        false
    }

    fn baslat_dosyasi() -> PathBuf {
        let ev = PathBuf::from(std::env::var_os("HOME").unwrap_or_default());
        if cfg!(target_os = "macos") {
            ev.join("Library/LaunchAgents/seher.plist")
        } else {
            ev.join(".config/autostart/seher.desktop")
        }
    }

    pub fn baslat_acik() -> bool {
        baslat_dosyasi().exists()
    }

    pub fn baslat_ayarla(acik: bool) {
        let d = baslat_dosyasi();
        if !acik {
            let _ = std::fs::remove_file(d);
            return;
        }
        let Ok(exe) = std::env::current_exe() else { return };
        let metin = if cfg!(target_os = "macos") {
            format!("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<plist version=\"1.0\"><dict><key>Label</key><string>seher</string><key>ProgramArguments</key><array><string>{}</string></array><key>RunAtLoad</key><true/></dict></plist>\n", exe.display())
        } else {
            format!("[Desktop Entry]\nType=Application\nName=Seher\nExec=\"{}\"\n", exe.display())
        };
        if let Some(k) = d.parent() {
            let _ = std::fs::create_dir_all(k);
        }
        let _ = std::fs::write(d, metin);
    }
}
