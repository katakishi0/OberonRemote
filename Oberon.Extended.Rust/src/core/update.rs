//! GitHub Releases updater. Assets are selected by platform, SHA-256 verified,
//! and only the expected executable is extracted to a staging file.

use std::io::Read;
use std::path::{Path, PathBuf};

use sha2::{Digest, Sha256};

pub const VERSION: &str = env!("CARGO_PKG_VERSION");
pub const PROJECT_URL: &str = "https://github.com/katakishi0/OberonRemote";
pub const RELEASES_URL: &str = "https://github.com/katakishi0/OberonRemote/releases";
const API_URL: &str = "https://api.github.com/repos/katakishi0/OberonRemote/releases?per_page=10";
const MAX_DOWNLOAD_BYTES: u64 = 100 * 1024 * 1024;
const MAX_EXECUTABLE_BYTES: u64 = 64 * 1024 * 1024;

#[derive(Clone, Debug)]
pub struct UpdateResult {
    pub status_pt: String,
    pub status_en: String,
    pub url: Option<String>,
    /// A verified staged executable ready for a restart helper.
    pub staged_executable: Option<PathBuf>,
}

pub fn check_async(lang_pt: bool, auto_install: bool) -> std::sync::mpsc::Receiver<UpdateResult> {
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let _ = tx.send(check(lang_pt, auto_install));
    });
    rx
}

fn check(pt: bool, auto_install: bool) -> UpdateResult {
    let pick = |p: String, e: String| if pt { p } else { e };
    let agent = ureq::Agent::config_builder()
        .timeout_global(Some(std::time::Duration::from_secs(25)))
        .user_agent(format!("OberonExtended-Rust/{VERSION}"))
        .build()
        .new_agent();
    let response = agent
        .get(API_URL)
        .header("Accept", "application/vnd.github+json")
        .call();
    let body = match response {
        Ok(mut response) => {
            let mut bytes = Vec::new();
            match response
                .body_mut()
                .as_reader()
                .take(2 * 1024 * 1024)
                .read_to_end(&mut bytes)
            {
                Ok(_) => match String::from_utf8(bytes) {
                    Ok(text) => text,
                    Err(error) => {
                        return result(
                            format!("Resposta inválida do GitHub: {error}"),
                            format!("Invalid GitHub response: {error}"),
                            None,
                            None,
                        )
                    }
                },
                Err(error) => {
                    return result(
                        format!("Falha ao ler resposta: {error}"),
                        format!("Failed to read response: {error}"),
                        None,
                        None,
                    )
                }
            }
        }
        Err(error) => {
            return result(
                format!("Não foi possível verificar atualizações: {error}"),
                format!("Could not check for updates: {error}"),
                None,
                None,
            )
        }
    };
    let releases: serde_json::Value = match serde_json::from_str(&body) {
        Ok(value) => value,
        Err(error) => {
            return result(
                format!("Resposta inválida do GitHub: {error}"),
                format!("Invalid GitHub response: {error}"),
                None,
                None,
            )
        }
    };
    let latest = releases.as_array().and_then(|items| {
        items
            .iter()
            .find(|release| is_stable_release(release))
            .cloned()
    });
    let Some(latest) = latest else {
        return result(
            "Nenhuma versão estável publicada ainda.".into(),
            "No stable release has been published yet.".into(),
            None,
            None,
        );
    };
    let tag = latest["tag_name"].as_str().unwrap_or("").to_string();
    let release_url = latest["html_url"]
        .as_str()
        .unwrap_or(RELEASES_URL)
        .to_string();
    let Some(remote) = parse_tag(&tag) else {
        return result(
            format!("Tag de versão inválida: {tag}"),
            format!("Invalid release tag: {tag}"),
            Some(release_url),
            None,
        );
    };
    let Some(local) = semver::Version::parse(VERSION).ok() else {
        return result(
            "A versão local não pode ser interpretada.".into(),
            "The installed version cannot be parsed.".into(),
            Some(release_url),
            None,
        );
    };
    if remote <= local {
        let status = if remote == local {
            pick(
                format!("Você está usando a versão estável mais recente: {tag}"),
                format!("You are on the latest stable version: {tag}"),
            )
        } else {
            pick(
                format!("Versão instalada mais recente que a release estável {tag}."),
                format!("Installed version is newer than stable release {tag}."),
            )
        };
        return result(status.clone(), status, Some(release_url), None);
    }
    if !auto_install {
        let (pt_text, en_text) = (
            format!("Nova versão estável disponível: {tag}"),
            format!("New stable version available: {tag}"),
        );
        return result(
            pick(pt_text, en_text.clone()),
            en_text,
            Some(release_url),
            None,
        );
    }

    match download_and_stage(&agent, &latest) {
        Ok(path) => {
            let (pt_text, en_text) = (
                format!("Versão {tag} verificada; preparando reinicialização para instalar."),
                format!("Version {tag} verified; preparing a restart to install it."),
            );
            result(
                pick(pt_text, en_text.clone()),
                en_text,
                Some(release_url),
                Some(path),
            )
        }
        Err(error) => {
            let (pt_text, en_text) = (
                format!("Nova versão {tag} disponível, mas não foi instalada: {error}"),
                format!("New version {tag} is available, but was not installed: {error}"),
            );
            result(
                pick(pt_text, en_text.clone()),
                en_text,
                Some(release_url),
                None,
            )
        }
    }
}

fn result(
    status_pt: String,
    status_en: String,
    url: Option<String>,
    staged_executable: Option<PathBuf>,
) -> UpdateResult {
    UpdateResult {
        status_pt,
        status_en,
        url,
        staged_executable,
    }
}

fn is_stable_release(release: &serde_json::Value) -> bool {
    !release["draft"].as_bool().unwrap_or(false)
        && !release["prerelease"].as_bool().unwrap_or(false)
        && parse_tag(release["tag_name"].as_str().unwrap_or("")).is_some()
}

fn parse_tag(tag: &str) -> Option<semver::Version> {
    semver::Version::parse(tag.trim_start_matches(['v', 'V'])).ok()
}

fn download_and_stage(agent: &ureq::Agent, release: &serde_json::Value) -> Result<PathBuf, String> {
    let (asset_name, expected_entry) = expected_asset().ok_or_else(|| {
        "atualização automática disponível apenas para Windows e Linux x64".to_string()
    })?;
    let asset = release["assets"]
        .as_array()
        .and_then(|assets| {
            assets
                .iter()
                .find(|asset| asset["name"].as_str() == Some(asset_name))
        })
        .ok_or_else(|| format!("pacote portátil {asset_name} não encontrado"))?;
    let digest = asset["digest"]
        .as_str()
        .and_then(parse_sha256_digest)
        .ok_or_else(|| "a API do GitHub não forneceu um SHA-256 utilizável".to_string())?;
    let url = asset["browser_download_url"]
        .as_str()
        .ok_or_else(|| "URL do pacote ausente".to_string())?;
    let mut response = agent.get(url).call().map_err(|error| error.to_string())?;
    let mut archive_bytes = Vec::new();
    response
        .body_mut()
        .as_reader()
        .take(MAX_DOWNLOAD_BYTES + 1)
        .read_to_end(&mut archive_bytes)
        .map_err(|error| error.to_string())?;
    if archive_bytes.len() as u64 > MAX_DOWNLOAD_BYTES {
        return Err("o pacote excede o limite de 100 MB".into());
    }
    let actual = Sha256::digest(&archive_bytes);
    if actual.as_slice() != digest {
        return Err("o SHA-256 do pacote não corresponde ao digest publicado".into());
    }

    let mut archive = zip::ZipArchive::new(std::io::Cursor::new(archive_bytes))
        .map_err(|error| format!("ZIP inválido: {error}"))?;
    let entry = archive
        .by_name(expected_entry)
        .map_err(|_| format!("executável esperado {expected_entry} não está no pacote"))?;
    if entry.enclosed_name().is_none() || entry.size() > MAX_EXECUTABLE_BYTES {
        return Err("executável no ZIP inválido ou maior que 64 MB".into());
    }
    let mut executable = Vec::with_capacity(entry.size() as usize);
    entry
        .take(MAX_EXECUTABLE_BYTES + 1)
        .read_to_end(&mut executable)
        .map_err(|error| error.to_string())?;
    if executable.is_empty() || executable.len() as u64 > MAX_EXECUTABLE_BYTES {
        return Err("executável extraído vazio ou acima do limite de 64 MB".into());
    }

    let current = std::env::current_exe().map_err(|error| error.to_string())?;
    let parent = current
        .parent()
        .ok_or_else(|| "pasta do executável atual indisponível".to_string())?;
    let stage = staged_path(&current);
    let mut file = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&stage)
        .map_err(|error| {
            format!("pasta do aplicativo sem permissão para gravar atualização ({error})")
        })?;
    use std::io::Write;
    file.write_all(&executable)
        .map_err(|error| error.to_string())?;
    file.sync_all().map_err(|error| error.to_string())?;
    drop(file);
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&stage, std::fs::Permissions::from_mode(0o755))
            .map_err(|error| error.to_string())?;
    }
    let _ = parent;
    Ok(stage)
}

#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
fn expected_asset() -> Option<(&'static str, &'static str)> {
    Some((
        "Oberon_Extended_Rust_Portable_Linux_x64.zip",
        "OberonExtended-Linux/oberon-extended",
    ))
}

#[cfg(all(target_os = "windows", target_arch = "x86_64"))]
fn expected_asset() -> Option<(&'static str, &'static str)> {
    Some((
        "Oberon_Extended_Rust_Portable_Windows_x64.zip",
        "Oberon.Extended.exe",
    ))
}

#[cfg(not(any(
    all(target_os = "linux", target_arch = "x86_64"),
    all(target_os = "windows", target_arch = "x86_64")
)))]
fn expected_asset() -> Option<(&'static str, &'static str)> {
    None
}

fn parse_sha256_digest(digest: &str) -> Option<[u8; 32]> {
    let hex = digest.strip_prefix("sha256:")?;
    if hex.len() != 64 {
        return None;
    }
    let mut bytes = [0u8; 32];
    for (index, pair) in hex.as_bytes().chunks_exact(2).enumerate() {
        let value = std::str::from_utf8(pair).ok()?;
        bytes[index] = u8::from_str_radix(value, 16).ok()?;
    }
    Some(bytes)
}

fn staged_path(current: &Path) -> PathBuf {
    let suffix = if cfg!(windows) {
        "update.exe"
    } else {
        "update"
    };
    current.with_extension(suffix)
}

/// Launch a tiny platform helper, then let the app close. The helper waits for
/// this process to exit before replacing the executable and relaunching it.
pub fn launch_staged_update(staged: &Path) -> Result<(), String> {
    let current = std::env::current_exe().map_err(|error| error.to_string())?;
    let pid = std::process::id().to_string();
    #[cfg(target_os = "linux")]
    {
        let script = "while kill -0 \"$1\" 2>/dev/null; do sleep 0.25; done; mv -f -- \"$2\" \"$3\" && chmod 755 \"$3\" && \"$3\"";
        std::process::Command::new("sh")
            .args(["-c", script, "oberon-update", &pid])
            .arg(staged)
            .arg(&current)
            .current_dir(current.parent().unwrap_or(Path::new(".")))
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn()
            .map_err(|error| format!("não foi possível iniciar o instalador auxiliar: {error}"))?;
        Ok(())
    }
    #[cfg(target_os = "windows")]
    {
        fn ps_quote(path: &Path) -> String {
            path.to_string_lossy().replace('\'', "''")
        }
        let script = format!(
            "$pidToWait = {pid}; while (Get-Process -Id $pidToWait -ErrorAction SilentlyContinue) {{ Start-Sleep -Milliseconds 250 }}; Move-Item -LiteralPath '{}' -Destination '{}' -Force; if ($?) {{ Start-Process -FilePath '{}' }}",
            ps_quote(staged), ps_quote(&current), ps_quote(&current)
        );
        std::process::Command::new("powershell.exe")
            .args([
                "-NoProfile",
                "-NonInteractive",
                "-WindowStyle",
                "Hidden",
                "-Command",
                &script,
            ])
            .current_dir(current.parent().unwrap_or(Path::new(".")))
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn()
            .map_err(|error| format!("não foi possível iniciar o instalador auxiliar: {error}"))?;
        Ok(())
    }
    #[cfg(not(any(target_os = "linux", target_os = "windows")))]
    {
        let _ = (staged, current, pid);
        Err("instalação automática indisponível neste sistema".into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_semver_tags_and_prereleases() {
        assert!(parse_tag("v1.2.0").unwrap() > parse_tag("1.1.9").unwrap());
        assert!(parse_tag("v1.2.0-rc.1").unwrap() < parse_tag("v1.2.0").unwrap());
        assert!(parse_tag("not-a-version").is_none());
    }

    #[test]
    fn rejects_pre_releases_and_drafts() {
        assert!(!is_stable_release(&serde_json::json!({
            "draft": false, "prerelease": true, "tag_name": "v2.0.0-rc.1"
        })));
        assert!(!is_stable_release(&serde_json::json!({
            "draft": true, "prerelease": false, "tag_name": "v2.0.0"
        })));
        assert!(is_stable_release(&serde_json::json!({
            "draft": false, "prerelease": false, "tag_name": "v2.0.0"
        })));
    }

    #[test]
    fn digest_requires_sha256_prefix_and_64_hex_chars() {
        assert!(parse_sha256_digest(&format!("sha256:{}", "a".repeat(64))).is_some());
        assert!(parse_sha256_digest("sha256:abcd").is_none());
        assert!(parse_sha256_digest(&format!("sha1:{}", "a".repeat(64))).is_none());
    }
}
