//! Gives the Windows program its icon: compiles windows/minos.rc with mingw's
//! windres and links the result into minos.exe. Other platforms take their
//! icon elsewhere (Cargo.toml for Android, web/index.html for the browser).

use std::env;
use std::path::PathBuf;
use std::process::Command;

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=windows");
    println!("cargo:rerun-if-env-changed=WINDRES_x86_64_pc_windows_gnu");
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    // flake.nix names both by path, as it does the rest of mingw.
    let windres = env::var("WINDRES_x86_64_pc_windows_gnu").unwrap_or("x86_64-w64-mingw32-windres".into());
    let gcc = env::var("CC_x86_64_pc_windows_gnu").unwrap_or("x86_64-w64-mingw32-gcc".into());
    let icon = PathBuf::from(env::var("OUT_DIR").expect("cargo sets OUT_DIR")).join("icon.o");
    let done = Command::new(&windres)
        .arg("windows/minos.rc")
        .arg(format!("--preprocessor={gcc}"))
        .args(["-E", "-xc", "-DRC_INVOKED"].map(|arg| format!("--preprocessor-arg={arg}")))
        .args(["--output-format=coff", "--output"])
        .arg(&icon)
        .status()
        .unwrap_or_else(|error| panic!("could not run {windres}: {error}"));
    assert!(done.success(), "{windres} could not compile windows/minos.rc");
    println!("cargo:rustc-link-arg-bins={}", icon.display());
}
