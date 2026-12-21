//! GitHub Releases update check (async, result delivered through a channel).

pub const VERSION: &str = env!("CARGO_PKG_VERSION");
pub const PROJECT_URL: &str = "https://github.com/katakishi0/OberonRemote";
pub const RELEASES_URL: &str = concat!("https://github.com/katakishi0/OberonRemote", "/releases");
const API_URL: &str = "https://api.github.com/repos/katakishi0/OberonRemote/releases?per_page=10";

#[derive(Clone, Debug)]
pub struct UpdateResult {
    pub status_pt: String,
    pub status_en: String,
    pub url: Option<String>,
}

pub fn check_async(lang_pt: bool) -> std::sync::mpsc::Receiver<UpdateResult> {
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let _ = tx.send(check(lang_pt));
    });
    rx
}

fn check(pt: bool) -> UpdateResult {
    let pick = |p: String, e: String| if pt { p } else { e };
    let agent = ureq::Agent::config_builder()
        .timeout_global(Some(std::time::Duration::from_secs(8)))
        .user_agent(format!("OberonExtended-Rust/{VERSION}"))
        .build()
        .new_agent();
    let response = agent
        .get(API_URL)
        .header("Accept", "application/vnd.github+json")
        .call();
    let body = match response {
        Ok(mut r) => match r.body_mut().read_to_string() {
            Ok(b) => b,
            Err(e) => {
                return UpdateResult {
                    status_pt: format!("Falha ao ler a resposta: {e}"),
                    status_en: format!("Failed to read response: {e}"),
                    url: None,
                }
            }
        },
        Err(e) => {
            return UpdateResult {
                status_pt: format!("Não foi possível verificar atualizações: {e}"),
                status_en: format!("Could not check for updates: {e}"),
                url: None,
            }
        }
    };
    let releases: serde_json::Value = match serde_json::from_str(&body) {
        Ok(v) => v,
        Err(e) => {
            return UpdateResult {
                status_pt: format!("Resposta inválida do GitHub: {e}"),
                status_en: format!("Invalid GitHub response: {e}"),
                url: None,
            }
        }
    };
    let latest = releases
        .as_array()
        .and_then(|a| a.iter().find(|r| !r["draft"].as_bool().unwrap_or(false)))
        .cloned();
    let Some(latest) = latest else {
        return UpdateResult {
            status_pt: "Nenhuma versão publicada ainda.".into(),
            status_en: "No published release yet.".into(),
            url: None,
        };
    };
    let tag = latest["tag_name"].as_str().unwrap_or("").to_string();
    let url = latest["html_url"]
        .as_str()
        .unwrap_or(RELEASES_URL)
        .to_string();
    let remote = tag.trim_start_matches(['v', 'V']).to_string();
    let (remote_num, local_num) = (plain(&remote), plain(VERSION));
    let status = if remote.eq_ignore_ascii_case(VERSION) {
        pick(
            format!("Você está usando a versão publicada: {tag}"),
            format!("You are on the published version: {tag}"),
        )
    } else if remote_num > local_num {
        pick(
            format!("Nova versão disponível: {tag}"),
            format!("New version available: {tag}"),
        )
    } else {
        pick(
            format!("Versão publicada: {tag}"),
            format!("Published version: {tag}"),
        )
    };
    UpdateResult {
        status_pt: status.clone(),
        status_en: status,
        url: Some(url),
    }
}

fn plain(v: &str) -> Vec<u64> {
    v.split('-')
        .next()
        .unwrap_or("")
        .split('.')
        .map(|p| p.parse().unwrap_or(0))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn version_compare() {
        assert!(plain("1.2.0") > plain("1.1.9"));
        assert_eq!(plain("1.0.0-preview.7"), vec![1, 0, 0]);
    }
}
