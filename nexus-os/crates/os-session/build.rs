//! Embeds the Nexus icon and version info into `nexus-os.exe` when building
//! for Windows. Needs `windres` (mingw-w64 or binutils); skipped quietly if it
//! is not installed so a plain `cargo check` never fails because of it.

use std::path::PathBuf;

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=../../packaging/windows/nexus.ico");
    println!("cargo:rerun-if-changed=../../packaging/windows/nexus.manifest.xml");
    println!("cargo:rerun-if-env-changed=NEXUS_RELEASE");
    // Installer sets NEXUS_RELEASE=0.3.0-preview so logs and crash files show
    // the same version as the download, not just the crate semver.
    let release = std::env::var("NEXUS_RELEASE")
        .unwrap_or_else(|_| std::env::var("CARGO_PKG_VERSION").unwrap_or_else(|_| "0.3.0".into()));
    println!("cargo:rustc-env=NEXUS_RELEASE={release}");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let manifest = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap());
    let icon = manifest.join("../../packaging/windows/nexus.ico");
    if !icon.exists() {
        return;
    }
    let out = PathBuf::from(std::env::var("OUT_DIR").unwrap());
    let version = std::env::var("NEXUS_RELEASE").unwrap_or_else(|_| release.clone());
    let nums: Vec<u32> = version
        .split(['.', '-'])
        .take(3)
        .map(|p| p.parse().unwrap_or(0))
        .collect();
    let (a, b, c) = (
        nums.first().copied().unwrap_or(0),
        nums.get(1).copied().unwrap_or(0),
        nums.get(2).copied().unwrap_or(0),
    );
    let rc = out.join("nexus.rc");
    let icon_path = rc_path(icon);
    // gpui's own manifest is embedded from a *library* build script. With the
    // GNU toolchain that resource object is never pulled into the final exe
    // (nothing references it), so the exe had no manifest at all: no Common
    // Controls 6, so TaskDialogIndirect failed to resolve at load time. Embed
    // the full Nexus manifest here for GNU targets. MSVC links gpui's .res and
    // two manifests would collide there, so it is skipped for MSVC.
    let manifest_file = manifest.join("../../packaging/windows/nexus.manifest.xml");
    let gnu = std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("gnu");
    let manifest_line = if gnu && manifest_file.exists() {
        format!("1 24 \"{}\"\n", rc_path(manifest_file))
    } else {
        String::new()
    };
    let body = format!(
        r#"{manifest_line}1 ICON "{icon_path}"
1 VERSIONINFO
FILEVERSION {a},{b},{c},0
PRODUCTVERSION {a},{b},{c},0
BEGIN
  BLOCK "StringFileInfo"
  BEGIN
    BLOCK "040904b0"
    BEGIN
      VALUE "CompanyName", "Nexus-OS"
      VALUE "FileDescription", "Nexus"
      VALUE "FileVersion", "{version}"
      VALUE "InternalName", "nexus-os"
      VALUE "OriginalFilename", "nexus-os.exe"
      VALUE "ProductName", "Nexus"
      VALUE "ProductVersion", "{version}"
    END
  END
  BLOCK "VarFileInfo"
  BEGIN
    VALUE "Translation", 0x409, 1200
  END
END
"#
    );
    if std::fs::write(&rc, body).is_err() {
        return;
    }
    if gnu {
        // embed-resource uses RC.EXE on a Windows host even for a GNU target
        // and leaves a raw .res file that ld cannot link. Compile the same
        // resource with windres into a COFF object for GNU targets.
        let obj = out.join("nexus_res.o");
        let status = std::process::Command::new("windres")
            .arg("--input")
            .arg(&rc)
            .arg("--output")
            .arg(&obj)
            .arg("--output-format=coff")
            .arg("--include-dir")
            .arg(&out)
            .status();
        match status {
            Ok(s) if s.success() => {
                println!("cargo:rustc-link-arg-bins={}", obj.display());
            }
            _ => {
                println!("cargo:warning=windres not found or failed; nexus-os.exe will have no icon/manifest");
            }
        }
        return;
    }
    embed_resource::compile(&rc, embed_resource::NONE)
        .manifest_optional()
        .unwrap();
}

fn rc_path(path: PathBuf) -> String {
    let path = path.canonicalize().unwrap_or(path);
    let text = path.display().to_string();
    let text = text
        .strip_prefix(r"\\?\")
        .or_else(|| text.strip_prefix("//?/"))
        .unwrap_or(&text);
    text.replace('\\', "/")
}
