fn main() {
    println!("cargo:rerun-if-changed=assets/deskmoth.ico");
    let o = std::env::var("OUT_DIR").unwrap(); let rc = format!("{o}/a.rc"); let res = format!("{o}/icon.o");
    let ico = std::fs::canonicalize("assets/deskmoth.ico").unwrap().display().to_string().replace('\\', "/").replace("//?/", "");
    std::fs::write(&rc, format!("1 ICON \"{ico}\"\n")).unwrap();
    for t in ["x86_64-w64-mingw32-windres", "windres"] {
        if std::process::Command::new(t).args([&rc, "-O", "coff", "-o", &res]).status().map(|s| s.success()).unwrap_or(false) { println!("cargo:rustc-link-arg-bins={res}"); return; }
    }
    println!("cargo:warning=windres not found, building without icon");
}
