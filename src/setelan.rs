//! Setelan AI. Kunci API disandikan dengan DPAPI, jadi hanya akun Windows ini yang bisa membacanya.
use base64::{engine::general_purpose::STANDARD, Engine};
use serde_json::{json, Value};
use std::{path::PathBuf, ptr::{null, null_mut}};
use windows_sys::Win32::{Foundation::LocalFree, Security::Cryptography::*};

#[derive(Clone, Default)]
pub struct Setelan { pub alamat: String, pub model: String, pub kunci: String }

impl Setelan { pub fn siap(&self) -> bool { !self.alamat.is_empty() && !self.model.is_empty() } }

fn berkas() -> PathBuf {
    let d = PathBuf::from(std::env::var("APPDATA").unwrap_or_else(|_| ".".into())).join("DeskMoth");
    let _ = std::fs::create_dir_all(&d);
    d.join("settings.json")
}

fn dpapi(data: &[u8], kunci: bool) -> Option<Vec<u8>> {
    if data.is_empty() { return Some(vec![]); }
    unsafe {
        let masuk = CRYPT_INTEGER_BLOB { cbData: data.len() as u32, pbData: data.as_ptr() as *mut u8 };
        let mut keluar = CRYPT_INTEGER_BLOB { cbData: 0, pbData: null_mut() };
        let ok = if kunci { CryptProtectData(&masuk, null(), null(), null(), null(), 1, &mut keluar) }
                 else { CryptUnprotectData(&masuk, null_mut(), null(), null(), null(), 1, &mut keluar) };
        if ok == 0 { return None; }
        let v = std::slice::from_raw_parts(keluar.pbData, keluar.cbData as usize).to_vec();
        LocalFree(keluar.pbData as _);
        Some(v)
    }
}

pub fn baca() -> Setelan {
    let v: Value = std::fs::read_to_string(berkas()).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or(Value::Null);
    let t = |k: &str| v[k].as_str().unwrap_or("").to_string();
    let kunci = STANDARD.decode(t("kunci")).ok().and_then(|b| dpapi(&b, false)).and_then(|b| String::from_utf8(b).ok()).unwrap_or_default();
    Setelan { alamat: t("alamat"), model: t("model"), kunci }
}

pub fn simpan(s: &Setelan) -> Result<(), String> {
    let k = dpapi(s.kunci.as_bytes(), true).ok_or(crate::l("Kunci gagal disandikan", "Could not encrypt the key"))?;
    let v = json!({"alamat": s.alamat, "model": s.model, "kunci": STANDARD.encode(k)});
    std::fs::write(berkas(), v.to_string()).map_err(|e| e.to_string())
}
