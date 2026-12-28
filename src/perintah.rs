//! Perintah yang jalan tanpa AI, dan pembuka aplikasi/situs.
use crate::{gerak, l};
use std::{thread::sleep, time::Duration};

pub fn bantuan() -> &'static str { l("Tanpa AI:  buka downloads · buka youtube.com · buka kalkulator · cari resep soto · ketik halo · tekan ctrl+s · scroll turun · volume naik · screenshot",
  "No AI needed:  open downloads · open youtube.com · open calculator · search pasta recipe · type hello · press ctrl+s · scroll down · volume up · screenshot") }

fn folder(n: &str) -> Option<&'static str> { Some(match n {
    "downloads" | "download" | "unduhan" => "shell:Downloads", "dokumen" | "documents" => "shell:Personal",
    "gambar" | "pictures" | "foto" => "shell:My Pictures", "video" | "videos" => "shell:My Video", "musik" | "music" => "shell:My Music",
    "desktop" => "shell:Desktop", "recycle bin" | "sampah" => "shell:RecycleBinFolder", "komputer" | "this pc" | "file explorer" => "shell:MyComputerFolder",
    _ => return None }) }
fn aplikasi(n: &str) -> Option<&'static str> { Some(match n {
    "kalkulator" | "calculator" => "calc.exe", "notepad" | "catatan" => "notepad.exe", "paint" => "mspaint.exe",
    "chrome" | "google chrome" => "chrome.exe", "edge" => "msedge.exe", "firefox" => "firefox.exe", "word" => "winword.exe", "excel" => "excel.exe", "powerpoint" => "powerpnt.exe",
    "pengaturan" | "settings" => "ms-settings:", "task manager" => "taskmgr.exe",
    "youtube" => "https://www.youtube.com", "gmail" => "https://mail.google.com", "google" => "https://www.google.com", "whatsapp" => "https://web.whatsapp.com",
    _ => return None }) }

/// Program yang bisa menjalankan perintah bebas: AI wajib tanya dulu.
pub fn rawan(n: &str) -> bool {
    let n = n.to_lowercase();
    ["cmd", "powershell", "terminal", "regedit", "registry", "pwsh", "wscript", "mshta", "command prompt"].iter().any(|k| n.contains(k))
}
fn situs(n: &str) -> Option<String> {
    let l = n.to_lowercase();
    if l.starts_with("https://") || l.starts_with("http://") { return Some(n.into()); }
    let host = l.split('/').next()?; let akhir = host.rsplit('.').next()?;
    let ok = host.contains('.') && !host.contains(' ') && ["com","id","org","net","io","dev","ai","app","co","gov","edu","me","tv","info","xyz"].contains(&akhir);
    ok.then(|| format!("https://{n}"))
}
pub fn buka(nama: &str) -> Result<String, String> {
    let n = nama.trim().trim_end_matches('.'); let k = n.to_lowercase();
    if n.is_empty() { return Err(l("Buka apa?", "Open what?").into()); }
    if let Some(f) = folder(&k) { return if gerak::jalankan("explorer.exe", f) { Ok(format!("{} {n}", l("Membuka", "Opening"))) } else { Err(format!("{} {n}", l("Gagal membuka", "Could not open"))) }; }
    if let Some(a) = aplikasi(&k) { if gerak::jalankan(a, "") { return Ok(format!("{} {n}", l("Membuka", "Opening"))); } }
    if let Some(s) = situs(n) { return if gerak::jalankan(&s, "") { Ok(format!("{} {s}", l("Membuka", "Opening"))) } else { Err(l("Browser gagal dibuka", "Could not open the browser").into()) }; }
    // Lainnya: cari lewat menu Start, persis seperti orang.
    gerak::tombol("win")?; sleep(Duration::from_millis(700));
    gerak::ketik(n, &|| false); sleep(Duration::from_millis(1100));
    gerak::tombol("enter")?;
    Ok(format!("{}: {n}", l("Mencari di menu Start", "Searching the Start menu")))
}
pub fn sandi_url(s: &str) -> String {
    s.bytes().map(|b| if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) { (b as char).to_string() } else { format!("%{b:02X}") }).collect()
}
/// None = bukan perintah lokal, serahkan ke AI.
pub fn lokal(teks: &str) -> Option<Result<String, String>> {
    let t = teks.trim(); let k = t.to_lowercase();
    // Kalimat bertingkat ("buka X lalu Y") butuh AI.
    let ketikan = k.starts_with("ketik ") || k.starts_with("type ");
    if !ketikan && [" lalu ", " terus ", " kemudian ", " dan ", " then ", " and "].iter().any(|x| k.contains(x)) { return None; }
    let sisa = |p: &str| k.starts_with(p).then(|| t[p.len()..].trim().to_string());
    if matches!(k.as_str(), "bantuan" | "help" | "?") { return Some(Ok(bantuan().into())); }
    if let Some(s) = sisa("buka ").or_else(|| sisa("open ")) { return Some(buka(&s)); }
    if let Some(s) = sisa("cari ").or_else(|| sisa("search for ")).or_else(|| sisa("search ")) {
        let kecil = s.to_lowercase();
        let (q, u) = match kecil.strip_suffix(" di youtube").or(kecil.strip_suffix(" on youtube")) { Some(q) => (q.to_string(), "https://www.youtube.com/results?search_query="), None => (s.trim_end_matches(" di google").trim_end_matches(" on google").to_string(), "https://www.google.com/search?q=") };
        return Some(if gerak::jalankan(&format!("{u}{}", sandi_url(&q)), "") { Ok(format!("{} {q}", l("Mencari", "Searching"))) } else { Err(l("Browser gagal dibuka", "Could not open the browser").into()) });
    }
    if let Some(s) = sisa("ketik ").or_else(|| sisa("type ")) { gerak::ketik(&s, &|| false); return Some(Ok(l("Selesai mengetik", "Typed").into())); }
    if let Some(s) = sisa("tekan ").or_else(|| sisa("press ")) { return gerak::urai(&s).map(|_| gerak::tombol(&s).map(|_| format!("{} {s}", l("Menekan", "Pressed")))); }
    let r = match k.as_str() {
        "scroll turun" | "scroll down" | "scroll bawah" | "scroll ke bawah" => { gerak::gulir(-6); l("Scroll turun", "Scrolled down") }
        "scroll naik" | "scroll up" | "scroll atas" | "scroll ke atas" => { gerak::gulir(6); l("Scroll naik", "Scrolled up") }
        "volume naik" | "volume up" => { for _ in 0..5 { let _ = gerak::tombol("volup"); } l("Volume naik", "Volume up") }
        "volume turun" | "volume down" => { for _ in 0..5 { let _ = gerak::tombol("voldown"); } l("Volume turun", "Volume down") }
        "mute" | "bisukan" => { let _ = gerak::tombol("mute"); l("Suara dibisukan / dinyalakan", "Mute toggled") }
        "screenshot" | "tangkap layar" => return Some(tangkap()),
        _ => return None,
    };
    Some(Ok(r.into()))
}
fn tangkap() -> Result<String, String> {
    let j = crate::layar::jpeg(10000, 92)?;
    let d = std::path::PathBuf::from(std::env::var("USERPROFILE").map_err(|e| e.to_string())?).join("Pictures");
    let _ = std::fs::create_dir_all(&d);
    let s = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|x| x.as_secs()).unwrap_or(0);
    let p = d.join(format!("deskmoth-{s}.jpg"));
    std::fs::write(&p, j).map_err(|e| e.to_string())?;
    Ok(format!("{}: {}", l("Tersimpan", "Saved"), p.display()))
}

#[cfg(test)]
mod uji {
    use super::*;
    #[test] fn alamat() {
        assert_eq!(situs("youtube.com/x").as_deref(), Some("https://youtube.com/x"));
        assert!(situs("laporan.docx").is_none() && situs("file:///c:/x").is_none() && situs("a b.com").is_none());
    }
    #[test] fn bertingkat_ke_ai() { assert!(lokal("buka notepad lalu ketik halo").is_none()); assert!(lokal("rapikan folder ini").is_none()); assert!(lokal("open notepad and type hi").is_none()); }
    #[test] fn sandi() { assert_eq!(sandi_url("soto & nasi"), "soto%20%26%20nasi"); }
    #[test] fn bahaya() { assert!(rawan("PowerShell") && !rawan("notepad")); }
    #[test] fn tombol() { assert!(gerak::urai("ctrl+shift+s").is_some() && gerak::urai("esc").is_none() && gerak::urai("ctrl+").is_none()); }
}
