use std::fs::{self, File};
use std::io::Read;
use std::path::Path;
use std::process::Command;

use anyhow::{Context, Result, bail};
use flate2::read::GzDecoder;

use crate::download;
use crate::progress::Progress;

struct Release {
    url: &'static str,
    size: u64,
    sha256: &'static str,
    dlls: &'static [&'static str],
}

const DXVK: Release = Release {
    url: "https://github.com/doitsujin/dxvk/releases/download/v3.2.1/dxvk-3.2.1.tar.gz",
    size: 18_671_440,
    sha256: "18798917339c189a6b310f7f72a52fb85bbffc3b2c947b7934b5d271e522405c",
    dlls: &["dxgi.dll", "d3d11.dll"],
};

const DXVK_NVAPI: Release = Release {
    url: "https://github.com/jp7677/dxvk-nvapi/releases/download/v0.9.3/dxvk-nvapi-v0.9.3.tar.gz",
    size: 6_547_960,
    sha256: "284033c38e463ba31d40466d650d0c411df6f64bbf8ed3d19c9ca0cadf31dfd3",
    dlls: &["nvapi64.dll"],
};

/// In the prefix, the releases its DLLs came from.
const INSTALLED: &str = "dxvk-releases";

fn releases() -> String {
    format!("{}\n{}\n", DXVK.url, DXVK_NVAPI.url)
}

pub fn create(
    prefix: &Path,
    downloads: &Path,
    relay: &Path,
    progress: &dyn Progress,
) -> Result<()> {
    let created = !prefix.join("system.reg").exists();
    if created {
        progress.step(&format!("Creating Wine prefix {}", prefix.display()));
        fs::create_dir_all(prefix)?;
        let status = Command::new("wineboot")
            .arg("-u")
            .env("WINEPREFIX", prefix)
            .env("WINEDEBUG", "-all")
            .env("WINEDLLOVERRIDES", "mscoree,mshtml=")
            .status()
            .context("running wineboot (is Wine installed?)")?;
        if !status.success() {
            bail!("wineboot failed with {status}");
        }
    }

    let system32 = prefix.join("drive_c/windows/system32");

    // Wine loads the relay's builtin nvcuda only if a placeholder exists in system32.
    let stub = relay.join("x86_64-windows/nvcuda.dll");
    if !stub.exists() || !relay.join("x86_64-unix/nvcuda.dll.so").exists() {
        bail!(
            "patched nvcuda relay not found in {} (set BROADCAST_LINUX_LIBDIR)",
            relay.display()
        );
    }
    write_if_changed(&system32.join("nvcuda.dll"), &fs::read(&stub)?)?;
    for release in [&DXVK, &DXVK_NVAPI] {
        let name = release.url.rsplit('/').next().unwrap_or("release.tar.gz");
        let archive = downloads.join(name);
        download::fetch(
            release.url,
            &archive,
            release.size,
            release.sha256,
            progress,
        )?;
        install_dlls(&archive, &system32, release.dlls)?;
    }
    fs::write(prefix.join(INSTALLED), releases())?;

    // Let a new prefix's background processes settle before the first worker. In an
    // existing prefix this would also wait for the service's running workers.
    if created {
        Command::new("wineserver")
            .arg("-w")
            .env("WINEPREFIX", prefix)
            .status()
            .context("running wineserver -w")?;
    }
    Ok(())
}

/// What is missing from the prefix, or `None` when it is complete.
pub fn problem(prefix: &Path) -> Option<String> {
    let system32 = prefix.join("drive_c/windows/system32");
    let complete = prefix.join("system.reg").exists()
        && ["nvcuda.dll", "dxgi.dll", "d3d11.dll", "nvapi64.dll"]
            .iter()
            .all(|dll| system32.join(dll).exists());
    (!complete).then(|| format!("{} is incomplete; {}", prefix.display(), crate::setup::HOW))
}

/// Whether setup would replace the DXVK DLLs. Older ones still work.
pub fn outdated(prefix: &Path) -> bool {
    problem(prefix).is_none()
        && !fs::read_to_string(prefix.join(INSTALLED))
            .is_ok_and(|installed| installed == releases())
}

/// Replaces the file instead of writing into it: a running worker may have it mapped.
fn write_if_changed(path: &Path, data: &[u8]) -> Result<()> {
    if fs::read(path).is_ok_and(|current| current == data) {
        return Ok(());
    }
    let temp = path.with_extension("new");
    fs::write(&temp, data)
        .and_then(|()| fs::rename(&temp, path))
        .with_context(|| format!("writing {}", path.display()))
}

fn install_dlls(archive: &Path, system32: &Path, dlls: &[&str]) -> Result<()> {
    let mut remaining: Vec<&str> = dlls.to_vec();
    let mut tar = tar::Archive::new(GzDecoder::new(File::open(archive)?));
    for entry in tar.entries()? {
        let mut entry = entry?;
        let path = entry.path()?.into_owned();
        let Some(file) = path.file_name().and_then(|f| f.to_str()) else {
            continue;
        };
        let in_x64 = path
            .parent()
            .and_then(|p| p.file_name())
            .is_some_and(|d| d == "x64");
        if let Some(pos) = remaining.iter().position(|d| *d == file).filter(|_| in_x64) {
            let mut data = Vec::new();
            entry.read_to_end(&mut data)?;
            write_if_changed(&system32.join(file), &data)?;
            remaining.swap_remove(pos);
        }
    }
    if !remaining.is_empty() {
        bail!("{} is missing {}", archive.display(), remaining.join(", "));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_replaced_dll_stays_intact_for_whoever_has_it_open() {
        let dir =
            std::env::temp_dir().join(format!("broadcast-linux-prefix-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let dll = dir.join("dxgi.dll");
        write_if_changed(&dll, b"old").unwrap();
        let mut running = File::open(&dll).unwrap();

        write_if_changed(&dll, b"newer").unwrap();
        let mut seen = String::new();
        running.read_to_string(&mut seen).unwrap();
        assert_eq!(seen, "old");
        assert_eq!(fs::read(&dll).unwrap(), b"newer");
        assert_eq!(fs::read_dir(&dir).unwrap().count(), 1, "no temporary file");
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn offers_an_update_only_for_a_complete_prefix_with_other_releases() {
        let dir =
            std::env::temp_dir().join(format!("broadcast-linux-outdated-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let system32 = dir.join("drive_c/windows/system32");
        fs::create_dir_all(&system32).unwrap();
        assert!(
            !outdated(&dir),
            "nothing installed: setup is needed instead"
        );

        fs::write(dir.join("system.reg"), "").unwrap();
        for dll in ["nvcuda.dll", "dxgi.dll", "d3d11.dll", "nvapi64.dll"] {
            fs::write(system32.join(dll), "").unwrap();
        }
        assert!(outdated(&dir), "installed before the marker existed");
        fs::write(dir.join(INSTALLED), "https://example.com/dxvk-1.tar.gz\n").unwrap();
        assert!(outdated(&dir));
        fs::write(dir.join(INSTALLED), releases()).unwrap();
        assert!(!outdated(&dir));
        fs::remove_dir_all(&dir).unwrap();
    }
}
