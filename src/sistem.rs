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

/// Dosyayı ya da internet adresini, onu açan programla açar.
#[cfg(not(windows))]
pub fn ac(ne: &str) {
    let _ = std::process::Command::new(if cfg!(target_os = "macos") { "open" } else { "xdg-open" }).arg(ne).spawn();
}

#[cfg(windows)]
pub use windows::*;

#[cfg(windows)]
mod windows {
    use super::*;
    use slint::winit_030::winit::raw_window_handle::{HasWindowHandle, RawWindowHandle};
    use std::ptr::{null, null_mut};
    use std::sync::atomic::{AtomicBool, AtomicIsize, AtomicU32, Ordering};
    use windows_sys::Win32::Foundation::*;
    use windows_sys::Win32::Graphics::Dwm::DwmSetWindowAttribute;
    use windows_sys::Win32::Graphics::Gdi::*;
    use windows_sys::Win32::System::Registry::*;
    use windows_sys::Win32::UI::Controls::Dialogs::*;
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::*;
    use windows_sys::Win32::Security::Cryptography::{BCryptHash, BCRYPT_SHA256_ALG_HANDLE};
    use windows_sys::Win32::System::Diagnostics::Debug::{SetUnhandledExceptionFilter, EXCEPTION_POINTERS};
    use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows_sys::Win32::UI::Shell::*;
    use std::cell::RefCell;
    use std::rc::Rc;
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
            TEPSI_ILETISI => {
                // Pencere iletisi başka bir işin ortasında gelebilir; olay döngüsünde sırasını bekler.
                if let Some(sag) = match l as u32 & 0xffff { WM_LBUTTONUP => Some(false), WM_RBUTTONUP => Some(true), _ => None } {
                    let _ = slint::invoke_from_event_loop(move || {
                        let f = TEPSI_TIK.with_borrow(Clone::clone);
                        if let Some(f) = f { f(sag) }
                    });
                }
                0
            }
            // Gezgin yeniden başladı: simge kayboldu, bir saniye içinde yeniden eklenir.
            _ if m != 0 && m == TEPSI_KURULDU.load(Ordering::SeqCst) => {
                TEPSI.with_borrow_mut(|t| *t = None);
                DefSubclassProc(h, m, w, l)
            }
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

    /// Tıklamayı geçiren, odak almayan saydam pencere. Resmi bir kez verilir, sonra yalnız yeri ve görünürlüğü değişir.
    pub struct Kat { h: HWND, dc: HDC, eski: HGDIOBJ, bmp: HBITMAP, benek: *mut u8, w: i32, b: i32 }

    impl Kat {
        pub fn ac(w: i32, b: i32) -> Option<Kat> {
            unsafe {
                let ad = utf16("SeherBilgi");
                let sinif = WNDCLASSW { lpfnWndProc: Some(DefWindowProcW), hInstance: GetModuleHandleW(null()), lpszClassName: ad.as_ptr(), ..std::mem::zeroed() };
                RegisterClassW(&sinif); // ikinci kez çağrılınca başarısız olur; sınıf zaten vardır
                let ek = WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE;
                let h = CreateWindowExW(ek, ad.as_ptr(), ad.as_ptr(), WS_POPUP, 0, 0, w, b, null_mut(), null_mut(), GetModuleHandleW(null()), null());
                if h.is_null() {
                    return None;
                }
                let mut bi: BITMAPINFO = std::mem::zeroed();
                bi.bmiHeader = BITMAPINFOHEADER { biSize: size_of::<BITMAPINFOHEADER>() as u32, biWidth: w, biHeight: -b, biPlanes: 1, biBitCount: 32, ..std::mem::zeroed() };
                let dc = CreateCompatibleDC(null_mut());
                let mut benek = null_mut();
                let bmp = CreateDIBSection(dc, &bi, DIB_RGB_COLORS, &mut benek, null_mut(), 0);
                if bmp.is_null() {
                    DeleteDC(dc);
                    DestroyWindow(h);
                    return None;
                }
                Some(Kat { h, dc, eski: SelectObject(dc, bmp), bmp, benek: benek as *mut u8, w, b })
            }
        }
        pub fn boyu(&self) -> (i32, i32) {
            (self.w, self.b)
        }
        /// `rgba`: pencere boyunda, saydamlığı renge çarpılmamış benekler.
        pub fn resim(&mut self, rgba: &[u8]) {
            let hedef = unsafe { std::slice::from_raw_parts_mut(self.benek, (self.w * self.b * 4) as usize) };
            for (h, k) in hedef.chunks_exact_mut(4).zip(rgba.chunks_exact(4)) {
                let c = |v: u8| ((v as u32 * k[3] as u32 + 127) / 255) as u8;
                h.copy_from_slice(&[c(k[2]), c(k[1]), c(k[0]), k[3]]);
            }
        }
        /// `gorunurluk`: 0-1, resmin kendi saydamlığıyla çarpılır.
        pub fn goster(&self, x: i32, y: i32, gorunurluk: f32) -> bool {
            unsafe {
                let karisim = BLENDFUNCTION { BlendOp: AC_SRC_OVER as u8, BlendFlags: 0, SourceConstantAlpha: (gorunurluk * 255.0).round() as u8, AlphaFormat: AC_SRC_ALPHA as u8 };
                let oldu = UpdateLayeredWindow(self.h, null_mut(), &POINT { x, y }, &SIZE { cx: self.w, cy: self.b }, self.dc, &POINT { x: 0, y: 0 }, 0, &karisim, ULW_ALPHA) != 0;
                if oldu && IsWindowVisible(self.h) == 0 {
                    ShowWindow(self.h, SW_SHOWNOACTIVATE);
                }
                oldu
            }
        }
    }
    impl Drop for Kat {
        fn drop(&mut self) {
            unsafe {
                SelectObject(self.dc, self.eski);
                DeleteObject(self.bmp);
                DeleteDC(self.dc);
                DestroyWindow(self.h);
            }
        }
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

    // ------------------------------------------------------- bildirim alanı

    const TEPSI_ILETISI: u32 = WM_APP + 7;
    static TEPSI_KURULDU: AtomicU32 = AtomicU32::new(0);
    thread_local! {
        /// Eklenmiş simgenin ipucu ve noktası.
        static TEPSI: RefCell<Option<(String, bool)>> = const { RefCell::new(None) };
        static TEPSI_TIK: RefCell<Option<Rc<dyn Fn(bool)>>> = const { RefCell::new(None) };
    }

    /// Simgeye tıklanınca çağrılır; sağ tıksa doğru gelir.
    pub fn tepsi_bagla(f: impl Fn(bool) + 'static) {
        TEPSI_TIK.with_borrow_mut(|t| *t = Some(Rc::new(f)));
        TEPSI_KURULDU.store(unsafe { RegisterWindowMessageW(utf16("TaskbarCreated").as_ptr()) }, Ordering::SeqCst);
    }

    /// Bildirim alanındaki simge. `ipucu` boşsa kaldırılır. `nokta`: yeni sürüm işareti.
    pub fn tepsi(w: &Window, ipucu: Option<&str>, nokta: bool) {
        TEPSI.with_borrow_mut(|t| unsafe {
            let yeni = ipucu.map(|i| (i.to_string(), nokta));
            if *t == yeni {
                return;
            }
            let mut n: NOTIFYICONDATAW = std::mem::zeroed();
            n.cbSize = size_of::<NOTIFYICONDATAW>() as u32;
            n.hWnd = hwnd(w);
            n.uID = 1;
            if yeni.is_none() {
                Shell_NotifyIconW(NIM_DELETE, &n);
                *t = None;
                return;
            }
            n.uFlags = NIF_MESSAGE | NIF_ICON | NIF_TIP;
            n.uCallbackMessage = TEPSI_ILETISI;
            // Exe'deki simgeler: 1 programınki, 2 noktalı olanı.
            let boy = GetSystemMetrics(SM_CXSMICON);
            n.hIcon = LoadImageW(GetModuleHandleW(null()), if nokta { 2 } else { 1 } as *const u16, IMAGE_ICON, boy, boy, LR_SHARED) as _;
            for (h, c) in n.szTip.iter_mut().take(127).zip(ipucu.unwrap_or("").encode_utf16()) {
                *h = c;
            }
            if Shell_NotifyIconW(if t.is_some() { NIM_MODIFY } else { NIM_ADD }, &n) != 0 {
                *t = yeni;
            } else {
                *t = None; // sonraki saniye yeniden eklenir
            }
        });
    }

    // ---------------------------------------------------------------- kayıt

    pub fn ac(ne: &str) {
        unsafe {
            let ne = utf16(ne);
            if ShellExecuteW(null_mut(), utf16("open").as_ptr(), ne.as_ptr(), null(), null(), SW_SHOWNORMAL) as isize <= 32 {
                // .log dosyasını açan program seçilmemiş olabilir.
                ShellExecuteW(null_mut(), utf16("open").as_ptr(), utf16("notepad.exe").as_ptr(), ne.as_ptr(), null(), SW_SHOWNORMAL);
            }
        }
    }

    pub fn hata_goster(metin: &str) {
        unsafe { MessageBoxW(null_mut(), utf16(metin).as_ptr(), utf16("Seher").as_ptr(), MB_OK | MB_ICONERROR) };
    }

    /// Rust'ın yakalayamadığı çökmeler de kayda geçsin.
    pub fn cokmeyi_yakala() {
        unsafe extern "system" fn yakala(p: *const EXCEPTION_POINTERS) -> i32 {
            let k = (*p).ExceptionRecord;
            if !k.is_null() {
                crate::kayit::yaz(format!("ÇÖKTÜ: Windows hatası {:#010X}, adres {:?}", (*k).ExceptionCode, (*k).ExceptionAddress));
            }
            0
        }
        unsafe { SetUnhandledExceptionFilter(Some(yakala)) };
    }

    fn kayit_defteri(yol: &str, ad: &str, kok: HKEY) -> Option<String> {
        let (mut v, mut n) = ([0u16; 512], 1024u32);
        let s = unsafe { RegGetValueW(kok, utf16(yol).as_ptr(), utf16(ad).as_ptr(), RRF_RT_REG_SZ, null_mut(), v.as_mut_ptr() as _, &mut n) };
        (s == ERROR_SUCCESS).then(|| String::from_utf16_lossy(v.split(|&c| c == 0).next().unwrap_or(&[])))
    }

    pub fn surum() -> String {
        format!("Windows derleme {}", kayit_defteri(r"SOFTWARE\Microsoft\Windows NT\CurrentVersion", "CurrentBuildNumber", HKEY_LOCAL_MACHINE).unwrap_or_default())
    }

    /// Program, kurulum programının koyduğu yerde mi çalışıyor?
    pub fn kurulu() -> bool {
        let burada = std::env::current_exe().ok().and_then(|e| e.parent().map(Path::to_path_buf));
        burada.is_some() && burada == kayit_defteri(KURULUM, "InstallLocation", HKEY_CURRENT_USER).map(PathBuf::from)
    }

    const KURULUM: &str = r"Software\Microsoft\Windows\CurrentVersion\Uninstall\Seher_is1";

    /// Kurulumla gelen program kendini güncelleyince "Yüklü uygulamalar" listesindeki sürüm de değişsin.
    pub fn yuklu_surumu_yaz() {
        let bizim = env!("CARGO_PKG_VERSION");
        if kurulu() && kayit_defteri(KURULUM, "DisplayVersion", HKEY_CURRENT_USER).as_deref() != Some(bizim) {
            let v = utf16(bizim);
            unsafe { RegSetKeyValueW(HKEY_CURRENT_USER, utf16(KURULUM).as_ptr(), utf16("DisplayVersion").as_ptr(), REG_SZ, v.as_ptr() as _, v.len() as u32 * 2) };
        }
    }

    pub fn sha256(b: &[u8]) -> Option<String> {
        let mut o = [0u8; 32];
        let s = unsafe { BCryptHash(BCRYPT_SHA256_ALG_HANDLE, null(), 0, b.as_ptr(), b.len() as u32, o.as_mut_ptr(), 32) };
        (s == 0).then(|| o.iter().map(|x| format!("{x:02x}")).collect())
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

    #[cfg(target_os = "macos")]
    pub use crate::mac::{hata_goster, surum};
    #[cfg(not(target_os = "macos"))]
    pub fn hata_goster(metin: &str) {
        eprintln!("{metin}");
    }
    #[cfg(not(target_os = "macos"))]
    pub fn surum() -> String {
        "Linux".into()
    }

    pub fn kucuk_pencere(_w: &Window, _: bool) {
        #[cfg(target_os = "macos")]
        crate::mac::kucuk_pencere(_w);
    }
    // Windows'un bildirim alanı; macOS'taki karşılığı mac.rs içindedir.
    #[cfg(not(target_os = "macos"))]
    pub fn tepsi_bagla(_: impl Fn(bool) + 'static) {}
    #[cfg(not(target_os = "macos"))]
    pub fn tepsi(_: &Window, _: Option<&str>, _: bool) {}
    pub fn cokmeyi_yakala() {}
    pub fn kurulu() -> bool {
        false
    }
    /// Program güncellendi ya da taşındıysa oturum açılışındaki kayıt da yeni yerini göstersin.
    pub fn yuklu_surumu_yaz() {
        if cfg!(target_os = "macos") && baslat_acik() {
            baslat_ayarla(true);
        }
    }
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

    /// Saydam bilgi penceresi şimdilik yalnız Windows'ta var.
    pub struct Kat;
    impl Kat {
        pub fn ac(_: i32, _: i32) -> Option<Kat> { None }
        pub fn boyu(&self) -> (i32, i32) { (0, 0) }
        pub fn resim(&mut self, _: &[u8]) {}
        pub fn goster(&self, _: i32, _: i32, _: f32) -> bool { false }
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
        #[cfg(target_os = "macos")]
        let metin = {
            let parca: String = crate::mac::baslat_komutu(&exe).iter()
                .map(|p| format!("<string>{}</string>", p.replace('&', "&amp;").replace('<', "&lt;"))).collect();
            format!("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<plist version=\"1.0\"><dict><key>Label</key><string>seher</string><key>ProgramArguments</key><array>{parca}</array><key>RunAtLoad</key><true/></dict></plist>\n")
        };
        #[cfg(not(target_os = "macos"))]
        let metin = format!("[Desktop Entry]\nType=Application\nName=Seher\nExec=\"{}\"\n", exe.display());
        if let Some(k) = d.parent() {
            let _ = std::fs::create_dir_all(k);
        }
        let _ = std::fs::write(d, metin);
    }
}

#[cfg(all(test, windows))]
mod testler {
    #[test]
    fn ozet() {
        assert_eq!(super::sha256(b"abc").unwrap(), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
    }
}
