#![windows_subsystem = "windows"]
mod gerak; mod layar; mod otak; mod perintah; mod setelan;
use setelan::Setelan;
use std::{mem::{size_of, zeroed}, ptr::{null, null_mut}, sync::atomic::{AtomicBool, AtomicIsize, Ordering::SeqCst}, thread, time::Duration};
use windows_sys::Win32::{Foundation::*, Graphics::Gdi::*, System::{LibraryLoader::GetModuleHandleW, Threading::CreateMutexW}, UI::{HiDpi::*, Input::KeyboardAndMouse::*, Shell::*, WindowsAndMessaging::*}};

/// Bahasa mengikuti Windows: Indonesia, selain itu Inggris.
pub fn l(id: &'static str, en: &'static str) -> &'static str {
    static ID: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    if *ID.get_or_init(|| match std::env::var("DESKMOTH_LANG").as_deref() { Ok(b) => b == "id", _ => unsafe { windows_sys::Win32::Globalization::GetUserDefaultUILanguage() & 0x3FF == 0x21 } }) { id } else { en }
}
pub fn w(s: &str) -> Vec<u16> { s.encode_utf16().chain(Some(0)).collect() }

const KABAR: u32 = WM_APP + 1; const BERES: u32 = WM_APP + 2; const BAKI: u32 = WM_APP + 3;
const HK_BUKA: i32 = 1; const HK_STOP: i32 = 2;
const B_SETELAN: usize = 10; const B_SIMPAN: usize = 11; const B_GEMINI: usize = 12; const B_LOKAL: usize = 13; const M_BUKA: usize = 20; const M_KELUAR: usize = 21;
const LATAR: u32 = 0x00261B16; const KOLOM: u32 = 0x003A2A22; const TERANG: u32 = 0x00FAF5F0; const REDUP: u32 = 0x00C8B4A8; // 0xBBGGRR
static BATAL: AtomicBool = AtomicBool::new(false); static SIBUK: AtomicBool = AtomicBool::new(false);
macro_rules! gagang { ($($n:ident),*) => { $(static $n: AtomicIsize = AtomicIsize::new(0);)* } }
gagang!(BAR, ISI, INFO, SEBELUM, SET, E_ALAMAT, E_MODEL, E_KUNCI, HURUF, HURUF_K, KUAS, KUAS_K);
fn h(a: &AtomicIsize) -> HWND { a.load(SeqCst) as HWND }

fn teks(k: HWND) -> String { unsafe { let n = GetWindowTextLengthW(k); let mut b = vec![0u16; n as usize + 1]; let m = GetWindowTextW(k, b.as_mut_ptr(), n + 1); String::from_utf16_lossy(&b[..m as usize]) } }
fn isi(k: HWND, s: &str) { unsafe { SetWindowTextW(k, w(s).as_ptr()); } }
fn pos(m: u32, s: String) { unsafe { let p = Box::into_raw(Box::new(s)); if PostMessageW(h(&BAR), m, 0, p as LPARAM) == 0 { drop(Box::from_raw(p)); } } }

fn main() { unsafe {
    SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
    CreateMutexW(null(), 1, w("DeskMothSingleInstance").as_ptr());
    if GetLastError() == ERROR_ALREADY_EXISTS { MessageBoxW(null_mut(), w(l("DeskMoth sudah jalan. Tekan Ctrl+Spasi.", "DeskMoth is already running. Press Ctrl+Space.")).as_ptr(), w("DeskMoth").as_ptr(), MB_OK); return; }
    let hi = GetModuleHandleW(null()); let sk = |n: i32| n * GetDpiForSystem() as i32 / 96;
    let huruf = |t: i32| CreateFontW(-sk(t), 0, 0, 0, 400, 0, 0, 0, 1, 0, 0, 5, 0, w("Segoe UI").as_ptr()) as isize;
    HURUF.store(huruf(20), SeqCst); HURUF_K.store(huruf(14), SeqCst); KUAS.store(CreateSolidBrush(LATAR) as isize, SeqCst); KUAS_K.store(CreateSolidBrush(KOLOM) as isize, SeqCst);
    for (n, f) in [("DeskMothBar", bar as unsafe extern "system" fn(HWND, u32, WPARAM, LPARAM) -> LRESULT), ("DeskMothSet", jendela_set)] {
        let nm = w(n); let mut c: WNDCLASSW = zeroed();
        c.lpfnWndProc = Some(f); c.hInstance = hi; c.hCursor = LoadCursorW(null_mut(), IDC_ARROW); c.hIcon = LoadIconW(hi, 1 as _); c.hbrBackground = KUAS.load(SeqCst) as _; c.lpszClassName = nm.as_ptr();
        RegisterClassW(&c);
    }
    let (lw, lh) = (sk(660), sk(112)); let (sw, sh) = (GetSystemMetrics(SM_CXSCREEN), GetSystemMetrics(SM_CYSCREEN));
    let b = CreateWindowExW(WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_LAYERED, w("DeskMothBar").as_ptr(), w("DeskMoth").as_ptr(), WS_POPUP, (sw - lw) / 2, sh - lh - sk(90), lw, lh, null_mut(), null_mut(), hi, null());
    BAR.store(b as isize, SeqCst); SetLayeredWindowAttributes(b, 0, 245, LWA_ALPHA);
    SetWindowRgn(b, CreateRoundRectRgn(0, 0, lw + 1, lh + 1, sk(22), sk(22)), 1);
    SetWindowDisplayAffinity(b, WDA_EXCLUDEFROMCAPTURE); // kotak ini tidak ikut terkirim ke AI
    let anak = |k: &str, t: &str, g: u32, x: i32, y: i32, lb: i32, tg: i32, id: usize, f: &AtomicIsize| { let c = CreateWindowExW(0, w(k).as_ptr(), w(t).as_ptr(), WS_CHILD | WS_VISIBLE | g, sk(x), sk(y), sk(lb), sk(tg), b, id as _, hi, null()); SendMessageW(c, WM_SETFONT, f.load(SeqCst) as _, 1); c };
    ISI.store(anak("EDIT", "", ES_AUTOHSCROLL as u32, 18, 16, 530, 30, 1, &HURUF) as isize, SeqCst);
    anak("BUTTON", l("Setelan", "Settings"), 0, 562, 14, 82, 32, B_SETELAN, &HURUF_K);
    INFO.store(anak("STATIC", perintah::bantuan(), 0x80, 18, 56, 624, 46, 2, &HURUF_K) as isize, SeqCst); // SS_NOPREFIX
    let mut ic: NOTIFYICONDATAW = zeroed(); ic.cbSize = size_of::<NOTIFYICONDATAW>() as u32; ic.hWnd = b; ic.uID = 1; ic.uFlags = NIF_ICON | NIF_MESSAGE | NIF_TIP; ic.uCallbackMessage = BAKI; ic.hIcon = LoadIconW(hi, 1 as _);
    for (a, c) in ic.szTip.iter_mut().zip(w(l("DeskMoth (Ctrl+Spasi)", "DeskMoth (Ctrl+Space)"))) { *a = c; }
    Shell_NotifyIconW(NIM_ADD, &ic);
    if RegisterHotKey(b, HK_BUKA, MOD_CONTROL | MOD_NOREPEAT, VK_SPACE as u32) == 0 { isi(h(&INFO), l("Ctrl+Spasi dipakai aplikasi lain. Buka DeskMoth lewat ikon di pojok kanan bawah.", "Ctrl+Space is used by another app. Open DeskMoth from the tray icon.")); }
    tampil();
    let mut m: MSG = zeroed();
    while GetMessageW(&mut m, null_mut(), 0, 0) > 0 {
        if m.message == WM_KEYDOWN && m.hwnd == h(&ISI) { match m.wParam as u16 { VK_RETURN => { mulai(); continue; } VK_ESCAPE => { ShowWindow(b, SW_HIDE); continue; } _ => {} } }
        let s = h(&SET); if !s.is_null() && IsDialogMessageW(s, &m) != 0 { continue; }
        TranslateMessage(&m); DispatchMessageW(&m);
    }
    Shell_NotifyIconW(NIM_DELETE, &ic);
} }

unsafe fn tampil() {
    if SIBUK.load(SeqCst) { return; }
    let b = h(&BAR); let f = GetForegroundWindow(); if f != b && f != h(&SET) { SEBELUM.store(f as isize, SeqCst); }
    ShowWindow(b, SW_SHOW); SetForegroundWindow(b); SetFocus(h(&ISI)); SendMessageW(h(&ISI), 0xB1, 0, -1); // EM_SETSEL
}
unsafe fn tembus(ya: bool) { let b = h(&BAR); let g = GetWindowLongPtrW(b, GWL_EXSTYLE); let t = (WS_EX_TRANSPARENT | WS_EX_NOACTIVATE) as isize; SetWindowLongPtrW(b, GWL_EXSTYLE, if ya { g | t } else { g & !t }); }

fn izin(s: &str) -> bool { unsafe { MessageBoxW(null_mut(), w(&format!("{}\n\n{s}\n\n{}", l("DeskMoth mau:", "DeskMoth wants to:"), l("Boleh?", "Allow?"))).as_ptr(), w(l("DeskMoth minta izin", "DeskMoth asks first")).as_ptr(), MB_YESNO | MB_ICONWARNING | MB_DEFBUTTON2 | MB_TOPMOST | MB_SETFOREGROUND) == IDYES } }

unsafe fn mulai() {
    let t = teks(h(&ISI)).trim().to_string(); if t.is_empty() || SIBUK.swap(true, SeqCst) { return; }
    BATAL.store(false, SeqCst); let b = h(&BAR);
    RegisterHotKey(b, HK_STOP, MOD_NOREPEAT, VK_ESCAPE as u32);
    // Kembalikan fokus ke jendela semula, supaya ketikan masuk ke sana.
    ShowWindow(b, SW_HIDE); let p = h(&SEBELUM); if !p.is_null() && IsWindow(p) != 0 { SetForegroundWindow(p); }
    isi(h(&INFO), l("Mengerjakan… (Esc = berhenti)", "Working… (Esc = stop)")); tembus(true);
    SetWindowPos(b, HWND_TOPMOST, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_SHOWWINDOW);
    thread::spawn(move || {
        thread::sleep(Duration::from_millis(250));
        let r = perintah::lokal(&t).unwrap_or_else(|| {
            let s = setelan::baca();
            if !s.siap() { return Err(l("Perintah ini butuh AI. Klik Setelan untuk menyambungkan. Ketik \"bantuan\" untuk perintah tanpa AI.", "This needs an AI. Click Settings to connect one. Type \"help\" for commands that work without AI.").into()); }
            otak::kerjakan(&s, &t, &otak::Alat { kabar: &|s| pos(KABAR, s.into()), batal: &|| BATAL.load(SeqCst), izin: &izin })
        });
        pos(BERES, match r { Ok(s) => format!("✓ {s}"), Err(s) => format!("✗ {s}") });
    });
}

unsafe fn warna(wp: WPARAM, kolom: bool) -> LRESULT { let d = wp as HDC; SetTextColor(d, if kolom { TERANG } else { REDUP }); SetBkColor(d, if kolom { KOLOM } else { LATAR }); if kolom { KUAS_K.load(SeqCst) } else { KUAS.load(SeqCst) } }

unsafe extern "system" fn bar(j: HWND, m: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match m {
        WM_HOTKEY => { if wp as i32 == HK_BUKA { if IsWindowVisible(j) != 0 && !SIBUK.load(SeqCst) && GetForegroundWindow() == j { ShowWindow(j, SW_HIDE); } else { tampil(); } } else { BATAL.store(true, SeqCst); isi(h(&INFO), l("Menghentikan…", "Stopping…")); } 0 }
        KABAR | BERES => {
            isi(h(&INFO), &Box::from_raw(lp as *mut String));
            if m == BERES { UnregisterHotKey(j, HK_STOP); tembus(false); SIBUK.store(false, SeqCst); isi(h(&ISI), ""); if GetForegroundWindow() == j { SetFocus(h(&ISI)); } }
            0
        }
        BAKI => { match lp as u32 { WM_LBUTTONUP => tampil(), WM_RBUTTONUP => {
            let mn = CreatePopupMenu(); for (i, t) in [(M_BUKA, l("Buka", "Open")), (B_SETELAN, l("Setelan", "Settings")), (M_KELUAR, l("Keluar", "Quit"))] { AppendMenuW(mn, MF_STRING, i, w(t).as_ptr()); }
            let mut p: POINT = zeroed(); GetCursorPos(&mut p); SetForegroundWindow(j); TrackPopupMenu(mn, TPM_RIGHTBUTTON, p.x, p.y, 0, j, null()); DestroyMenu(mn); } _ => {} } 0 }
        WM_COMMAND => { match wp & 0xFFFF { B_SETELAN => buka_set(), M_BUKA => tampil(), M_KELUAR => PostQuitMessage(0), _ => {} } 0 }
        WM_CTLCOLOREDIT => warna(wp, true), WM_CTLCOLORSTATIC => warna(wp, false),
        WM_NCHITTEST => { let r = DefWindowProcW(j, m, wp, lp); if r == HTCLIENT as LRESULT { HTCAPTION as LRESULT } else { r } } // bisa digeser
        WM_DESTROY => { PostQuitMessage(0); 0 }
        _ => DefWindowProcW(j, m, wp, lp),
    }
}

unsafe fn buka_set() {
    if !h(&SET).is_null() { SetForegroundWindow(h(&SET)); return; }
    let hi = GetModuleHandleW(null()); let sk = |n: i32| n * GetDpiForSystem() as i32 / 96; let s = setelan::baca();
    let j = CreateWindowExW(WS_EX_TOPMOST, w("DeskMothSet").as_ptr(), w(l("Setelan DeskMoth", "DeskMoth settings")).as_ptr(), WS_CAPTION | WS_SYSMENU, CW_USEDEFAULT, CW_USEDEFAULT, sk(500), sk(330), null_mut(), null_mut(), hi, null());
    SetWindowDisplayAffinity(j, WDA_EXCLUDEFROMCAPTURE);
    let anak = |k: &str, t: &str, g: u32, x: i32, y: i32, lb: i32, tg: i32, id: usize| { let c = CreateWindowExW(0, w(k).as_ptr(), w(t).as_ptr(), WS_CHILD | WS_VISIBLE | g, sk(x), sk(y), sk(lb), sk(tg), j, id as _, hi, null()); SendMessageW(c, WM_SETFONT, HURUF_K.load(SeqCst) as _, 1); c as isize };
    let e = WS_TABSTOP | ES_AUTOHSCROLL as u32;
    anak("STATIC", l("Isi cepat:", "Presets:"), 0, 20, 20, 80, 22, 0); anak("BUTTON", "Gemini", WS_TABSTOP, 110, 14, 110, 30, B_GEMINI); anak("BUTTON", l("Lokal (Ollama)", "Local (Ollama)"), WS_TABSTOP, 230, 14, 140, 30, B_LOKAL);
    anak("STATIC", l("Alamat AI", "AI address"), 0, 20, 60, 440, 20, 0); E_ALAMAT.store(anak("EDIT", &s.alamat, e, 20, 80, 440, 24, 3), SeqCst);
    anak("STATIC", l("Model (harus bisa membaca gambar)", "Model (must accept images)"), 0, 20, 114, 440, 20, 0); E_MODEL.store(anak("EDIT", &s.model, e, 20, 134, 440, 24, 4), SeqCst);
    anak("STATIC", l("Kunci API (kosongkan kalau lokal)", "API key (leave empty for local)"), 0, 20, 168, 440, 20, 0); E_KUNCI.store(anak("EDIT", &s.kunci, e | ES_PASSWORD as u32, 20, 188, 440, 24, 5), SeqCst);
    anak("STATIC", l("Saat AI bekerja, tangkapan layarmu dikirim ke alamat di atas.", "While the AI works, screenshots are sent to the address above."), 0, 20, 224, 440, 20, 0);
    anak("BUTTON", l("Simpan", "Save"), WS_TABSTOP | BS_DEFPUSHBUTTON as u32, 360, 250, 100, 32, B_SIMPAN);
    SET.store(j as isize, SeqCst); ShowWindow(j, SW_SHOW); SetForegroundWindow(j);
}
unsafe extern "system" fn jendela_set(j: HWND, m: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match m {
        WM_COMMAND => { match wp & 0xFFFF {
            B_GEMINI => { isi(h(&E_ALAMAT), "https://generativelanguage.googleapis.com/v1beta/openai"); isi(h(&E_MODEL), "gemini-flash-latest"); }
            B_LOKAL => { isi(h(&E_ALAMAT), "http://localhost:11434/v1"); isi(h(&E_MODEL), "qwen2.5vl:3b"); isi(h(&E_KUNCI), ""); }
            B_SIMPAN | 1 => {
                let s = Setelan { alamat: teks(h(&E_ALAMAT)).trim().into(), model: teks(h(&E_MODEL)).trim().into(), kunci: teks(h(&E_KUNCI)).trim().into() };
                let lok = s.alamat.starts_with("http://localhost") || s.alamat.starts_with("http://127.0.0.1");
                let e = if !(s.alamat.is_empty() || lok || s.alamat.starts_with("https://")) { Err(l("Alamat harus https://, kecuali AI lokal.", "The address must use https:// unless it is local.").to_string()) } else { setelan::simpan(&s) };
                match e { Ok(()) => { isi(h(&INFO), l("Setelan tersimpan.", "Settings saved.")); DestroyWindow(j); } Err(e) => { MessageBoxW(j, w(&e).as_ptr(), w("DeskMoth").as_ptr(), MB_ICONWARNING); } }
            }
            2 => { DestroyWindow(j); } _ => {} } 0 }
        WM_CTLCOLOREDIT => warna(wp, true), WM_CTLCOLORSTATIC => warna(wp, false),
        WM_DESTROY => { SET.store(0, SeqCst); 0 }
        _ => DefWindowProcW(j, m, wp, lp),
    }
}
