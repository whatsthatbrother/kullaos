//! Puts the KullaOS mark into kullabox.exe as its icon (a Windows resource, compiled by MinGW's windres).
use std::{env, path::PathBuf, process::Command};

fn main() {
    println!("cargo:rerun-if-changed=assets/kullabox.rc");
    println!("cargo:rerun-if-changed=assets/kullabox.ico");
    let target = env::var("TARGET").unwrap_or_default();
    if !target.ends_with("windows-gnu") { return; }
    let out = PathBuf::from(env::var("OUT_DIR").unwrap()).join("kullabox_res.o");
    let tool = env::var("WINDRES").unwrap_or_else(|_| format!("{}-w64-mingw32-windres", target.split('-').next().unwrap_or("x86_64")));
    match Command::new(&tool).arg("--include-dir=assets").arg("assets/kullabox.rc").arg("-O").arg("coff").arg("-o").arg(&out).status() {
        Ok(s) if s.success() => println!("cargo:rustc-link-arg-bins={}", out.display()),
        // the program works without it, only its icon in Explorer is the default one
        r => println!("cargo:warning=no icon in kullabox.exe: {tool}: {r:?}"),
    }
}
