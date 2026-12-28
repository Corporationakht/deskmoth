//! Mouse, papan ketik, dan membuka aplikasi.
use crate::w;
use std::{mem::{size_of, zeroed}, ptr::{null, null_mut}, thread::sleep, time::Duration};
use windows_sys::Win32::{Foundation::POINT, UI::{Input::KeyboardAndMouse::*, Shell::ShellExecuteW, WindowsAndMessaging::*}};

fn kirim(i: &[INPUT]) { unsafe { SendInput(i.len() as u32, i.as_ptr(), size_of::<INPUT>() as i32); } }
fn mouse(x: i32, y: i32, data: i32, f: u32) -> INPUT { unsafe {
    let mut i: INPUT = zeroed(); i.r#type = INPUT_MOUSE;
    i.Anonymous.mi = MOUSEINPUT { dx: x, dy: y, mouseData: data as u32, dwFlags: f, time: 0, dwExtraInfo: 0 }; i } }
fn papan(vk: u16, scan: u16, f: u32) -> INPUT { unsafe {
    let mut i: INPUT = zeroed(); i.r#type = INPUT_KEYBOARD;
    i.Anonymous.ki = KEYBDINPUT { wVk: vk, wScan: scan, dwFlags: f, time: 0, dwExtraInfo: 0 }; i } }

/// x dan y dalam skala 0..1000 terhadap layar utama.
pub fn arahkan(x: f64, y: f64) {
    let k = |v: f64| (v.clamp(0.0, 1000.0) * 65.535) as i32;
    kirim(&[mouse(k(x), k(y), 0, MOUSEEVENTF_MOVE | MOUSEEVENTF_ABSOLUTE)]);
    sleep(Duration::from_millis(60));
}
/// Jendela yang baru dibuka sering belum aktif; tanpa ini ketikan pertama bisa hilang.
fn aktifkan_di_bawah_kursor() { unsafe {
    let mut p: POINT = zeroed(); GetCursorPos(&mut p);
    let j = GetAncestor(WindowFromPoint(p), GA_ROOT);
    if !j.is_null() && j != GetDesktopWindow() && GetForegroundWindow() != j && GetLastActivePopup(j) == j { SetForegroundWindow(j); sleep(Duration::from_millis(120)); }
} }
pub fn klik(x: f64, y: f64, kanan: bool, kali: u32) {
    arahkan(x, y); aktifkan_di_bawah_kursor();
    let (t, n) = if kanan { (MOUSEEVENTF_RIGHTDOWN, MOUSEEVENTF_RIGHTUP) } else { (MOUSEEVENTF_LEFTDOWN, MOUSEEVENTF_LEFTUP) };
    for _ in 0..kali { kirim(&[mouse(0, 0, 0, t), mouse(0, 0, 0, n)]); sleep(Duration::from_millis(50)); }
}
/// Positif = ke atas.
pub fn gulir(langkah: i32) {
    for _ in 0..langkah.abs().min(30) { kirim(&[mouse(0, 0, 120 * langkah.signum(), MOUSEEVENTF_WHEEL)]); sleep(Duration::from_millis(15)); }
}
/// Baris baru sengaja diganti spasi: Enter hanya lewat tombol(), supaya pesan tidak terkirim diam-diam.
pub fn ketik(s: &str, batal: &dyn Fn() -> bool) {
    for u in s.replace(['\r', '\n'], " ").encode_utf16() {
        if batal() { return; }
        kirim(&[papan(0, u, KEYEVENTF_UNICODE), papan(0, u, KEYEVENTF_UNICODE | KEYEVENTF_KEYUP)]);
        sleep(Duration::from_millis(4));
    }
}
pub fn kode(n: &str) -> Option<u16> {
    Some(match n {
        "ctrl" | "control" => VK_CONTROL, "shift" => VK_SHIFT, "alt" => VK_MENU, "win" | "windows" => VK_LWIN,
        "enter" | "return" => VK_RETURN, "tab" => VK_TAB, "spasi" | "space" => VK_SPACE,
        "backspace" | "hapus" => VK_BACK, "delete" | "del" => VK_DELETE, "home" => VK_HOME, "end" => VK_END,
        "pageup" => VK_PRIOR, "pagedown" => VK_NEXT, "atas" | "up" => VK_UP, "bawah" | "down" => VK_DOWN,
        "kiri" | "left" => VK_LEFT, "kanan" | "right" => VK_RIGHT,
        "volup" => VK_VOLUME_UP, "voldown" => VK_VOLUME_DOWN, "mute" => VK_VOLUME_MUTE, "playpause" => VK_MEDIA_PLAY_PAUSE,
        _ => {
            if let Some(f) = n.strip_prefix('f').and_then(|x| x.parse::<u16>().ok()) { if (1..=12).contains(&f) { return Some(VK_F1 + f - 1); } }
            let c = n.chars().next()?;
            if n.len() == 1 && c.is_ascii_alphanumeric() { return Some(c.to_ascii_uppercase() as u16); }
            return None;
        }
    })
}
pub fn urai(s: &str) -> Option<Vec<u16>> {
    let v: Option<Vec<u16>> = s.to_lowercase().split('+').map(|t| kode(t.trim())).collect();
    v.filter(|v| !v.is_empty() && v.len() <= 4)
}
pub fn tombol(s: &str) -> Result<(), String> {
    let v = urai(s).ok_or_else(|| format!("{}: {s}", crate::l("Tombol tidak dikenal", "Unknown key")))?;
    let e = |k: u16| if matches!(k, VK_LWIN | VK_DELETE | VK_HOME | VK_END | VK_PRIOR | VK_NEXT | VK_UP | VK_DOWN | VK_LEFT | VK_RIGHT) { KEYEVENTF_EXTENDEDKEY } else { 0 };
    let mut i: Vec<INPUT> = v.iter().map(|&k| papan(k, 0, e(k))).collect();
    i.extend(v.iter().rev().map(|&k| papan(k, 0, e(k) | KEYEVENTF_KEYUP)));
    kirim(&i); Ok(())
}
pub fn jalankan(apa: &str, arg: &str) -> bool {
    let (o, a, g) = (w("open"), w(apa), w(arg));
    unsafe { ShellExecuteW(null_mut(), o.as_ptr(), a.as_ptr(), if arg.is_empty() { null() } else { g.as_ptr() }, null(), SW_SHOWNORMAL) as isize > 32 }
}
