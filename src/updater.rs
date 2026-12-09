// Archi-X - Auto-update
// Busca el alias estable "archi-x-latest.exe" en releases de GitHub

use anyhow::Result;
use std::fs;
use std::io::Write;
use std::path::PathBuf;

pub const REPO_OWNER: &str = "elalc";
pub const REPO_NAME: &str = "archi-x";
pub const STABLE_ASSET: &str = "archi-x-latest.exe";

/// Devuelve la URL de descarga del asset estable, o None si no hay.
pub fn latest_stable_url() -> Option<String> {
    let api_url = format!(
        "https://api.github.com/repos/{}/{}/releases/latest",
        REPO_OWNER, REPO_NAME
    );

    let Ok(output) = std::process::Command::new("curl")
        .arg("-s")
        .arg("-H")
        .arg("Accept: application/vnd.github+json")
        .arg(&api_url)
        .output()
    else {
        return None;
    };

    if !output.status.success() {
        return None;
    }

    let Ok(body) = String::from_utf8(output.stdout) else {
        return None;
    };

    // Extraer la URL del asset con nombre archi-x-latest.exe
    // Buscamos la línea que contenga el asset
    let url = body
        .lines()
        .find(|l| l.contains(STABLE_ASSET))
        .and_then(|l| {
            l.split("\"browser_download_url\":\"")
                .nth(1)
                .and_then(|s| s.split('"').next().map(|s| s.to_string()))
        })?;

    Some(url)
}

/// Descarga el asset de la URL dada a un destino.
pub fn download(url: &str, dest: &PathBuf) -> Result<()> {
    let Ok(output) = std::process::Command::new("curl")
        .arg("-L")
        .arg("-sS")
        .arg("-o")
        .arg(dest)
        .arg(url)
        .output()
    else {
        return Err(anyhow::anyhow!("curl failed"));
    };

    if !output.status.success() {
        return Err(anyhow::anyhow!("download failed"));
    }
    Ok(())
}
