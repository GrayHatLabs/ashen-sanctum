//! Embeds every `levels/*.json` (made with the level editor) into the binary, so the
//! game, including the handheld build, ships with them. A `levels/` folder next to the
//! running game still overrides them at runtime.
use std::fmt::Write;

fn main() {
    windows_details();
    mac_details();
    println!("cargo:rerun-if-changed=levels");
    // The Android crate (android/rust) builds the same source from two folders down.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let dir = [root.join("levels"), root.join("../../levels")].into_iter().find(|d| d.is_dir()).unwrap_or_else(|| root.join("levels"));
    println!("cargo:rerun-if-changed={}", dir.display());
    let mut files: Vec<_> = std::fs::read_dir(&dir)
        .map(|rd| rd.filter_map(|e| e.ok()).map(|e| e.path()).filter(|p| p.extension().map_or(false, |x| x == "json")).collect())
        .unwrap_or_default();
    files.sort();
    let mut out = String::from("/// Level files embedded at build time: (file name without .json, contents).\npub static EMBEDDED: &[(&str, &str)] = &[\n");
    for p in &files {
        println!("cargo:rerun-if-changed={}", p.display());
        let stem = p.file_stem().unwrap().to_string_lossy();
        writeln!(out, "    ({:?}, include_str!({:?})),", stem, p.display().to_string()).unwrap();
    }
    out.push_str("];\n");
    let dest = std::path::Path::new(&std::env::var("OUT_DIR").unwrap()).join("levels_gen.rs");
    std::fs::write(dest, out).unwrap();
    embed_prefabs(root);
}

/// The same for `prefabs/*.json` (prefab.rs): hand-made pieces the generator stamps into random maps.
fn embed_prefabs(root: &std::path::Path) {
    let dir = [root.join("prefabs"), root.join("../../prefabs")].into_iter().find(|d| d.is_dir()).unwrap_or_else(|| root.join("prefabs"));
    println!("cargo:rerun-if-changed={}", dir.display());
    let mut files: Vec<_> = std::fs::read_dir(&dir)
        .map(|rd| rd.filter_map(|e| e.ok()).map(|e| e.path()).filter(|p| p.extension().map_or(false, |x| x == "json")).collect())
        .unwrap_or_default();
    files.sort();
    let mut out = String::from("/// Prefab files embedded at build time: (file name without .json, contents).\npub static EMBEDDED_PREFABS: &[(&str, &str)] = &[\n");
    for p in &files {
        println!("cargo:rerun-if-changed={}", p.display());
        let stem = p.file_stem().unwrap().to_string_lossy();
        writeln!(out, "    ({:?}, include_str!({:?})),", stem, p.display().to_string()).unwrap();
    }
    out.push_str("];\n");
    let dest = std::path::Path::new(&std::env::var("OUT_DIR").unwrap()).join("prefabs_gen.rs");
    std::fs::write(dest, out).unwrap();
}

/// On macOS, SDL2 (built in) asks clang's runtime which macOS it's running on (`___isPlatformVersionAtLeast`, from
/// `@available`), and Rust links without clang's runtime: link it in.
fn mac_details() {
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("macos") {
        return;
    }
    let Ok(out) = std::process::Command::new("clang").arg("--print-resource-dir").output() else { return };
    let dir = std::path::PathBuf::from(String::from_utf8_lossy(&out.stdout).trim()).join("lib/darwin");
    if dir.join("libclang_rt.osx.a").exists() {
        println!("cargo:rustc-link-search=native={}", dir.display());
        println!("cargo:rustc-link-lib=static=clang_rt.osx");
    } else {
        println!("cargo:warning=no clang runtime in {}", dir.display());
    }
}

/// On Windows, the .exe carries an icon and its name, version and maker (an unlabelled .exe is more likely to
/// be taken for malware by virus scanners).
fn windows_details() {
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    // SDL2's registry calls need advapi32, which the sdl2 crate doesn't link on its own.
    println!("cargo:rustc-link-lib=advapi32");
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let icon = root.join("assets/icon.ico");
    println!("cargo:rerun-if-changed={}", icon.display());
    let mut res = winresource::WindowsResource::new();
    if icon.exists() {
        res.set_icon(&icon.display().to_string());
    }
    res.set("ProductName", "Ashen Sanctum")
        .set("FileDescription", "Ashen Sanctum, an isometric action RPG")
        .set("CompanyName", "GrayHatLabs")
        .set("LegalCopyright", "GrayHatLabs")
        .set("OriginalFilename", "AshenSanctum.exe")
        .set("InternalName", "AshenSanctum");
    if let Err(e) = res.compile() {
        println!("cargo:warning=no Windows resources: {e}");
    }
}
