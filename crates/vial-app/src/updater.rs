
use std::io::{Read, Write};
use std::path::PathBuf;

const REPO: &str = "ImaEternal/vial-rust";
pub const REPO_URL: &str = "https://github.com/ImaEternal/vial-rust";
pub const RELEASES_URL: &str = "https://github.com/ImaEternal/vial-rust/releases";
pub const CURRENT: &str = env!("CARGO_PKG_VERSION");

#[cfg(windows)]
const ASSET: &str = "Vial-Installer.exe";
#[cfg(target_os = "macos")]
const ASSET: &str = "Vial-macOS.dmg";
#[cfg(all(not(windows), not(target_os = "macos")))]
const ASSET: &str = "vial-linux-x86_64.tar.gz";

#[derive(Clone, Debug, PartialEq)]
pub struct Release {
    pub version: String,
    pub url: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ChangelogEntry {
    pub tag: String,
    pub title: String,
    pub date: String,
    pub body: String,
}

pub fn open_url(url: &str) {
    #[cfg(windows)]
    let _ = std::process::Command::new("cmd").args(["/C", "start", "", url]).spawn();
    #[cfg(target_os = "macos")]
    let _ = std::process::Command::new("open").arg(url).spawn();
    #[cfg(all(not(windows), not(target_os = "macos")))]
    let _ = std::process::Command::new("xdg-open").arg(url).spawn();
}

pub fn fetch_releases(limit: usize) -> Result<Vec<ChangelogEntry>, String> {
    let body = ureq::get(&format!("https://api.github.com/repos/{REPO}/releases?per_page={}", limit.clamp(1, 15)))
        .set("User-Agent", "vial-updater")
        .set("Accept", "application/vnd.github+json")
        .call()
        .map_err(|e| format!("Could not load releases from GitHub: {e}"))?
        .into_string()
        .map_err(|e| e.to_string())?;
    let list: serde_json::Value = serde_json::from_str(&body).map_err(|e| e.to_string())?;
    let arr = list.as_array().ok_or("Unexpected GitHub response.")?;
    let mut out = Vec::new();
    for item in arr {
        if item["draft"].as_bool().unwrap_or(false) {
            continue;
        }
        let tag = item["tag_name"].as_str().unwrap_or("").to_owned();
        if tag.is_empty() {
            continue;
        }
        let title = item["name"].as_str().filter(|s| !s.trim().is_empty()).unwrap_or(&tag).to_owned();
        let date = item["published_at"].as_str().unwrap_or("").split('T').next().unwrap_or("").to_owned();
        let body = item["body"].as_str().unwrap_or("").trim().to_owned();
        out.push(ChangelogEntry { tag, title, date, body });
    }
    Ok(out)
}

fn parts(v: &str) -> Vec<u32> {
    v.trim_start_matches('v').split('.').map(|p| p.split(|c: char| !c.is_ascii_digit()).next().and_then(|n| n.parse().ok()).unwrap_or(0)).collect()
}

pub fn is_newer(latest: &str, current: &str) -> bool {
    parts(latest) > parts(current)
}

pub fn check() -> Result<Option<Release>, String> {
    let body = ureq::get(&format!("https://api.github.com/repos/{REPO}/releases/latest"))
        .set("User-Agent", "vial-updater")
        .set("Accept", "application/vnd.github+json")
        .call()
        .map_err(|e| format!("Could not reach GitHub: {e}"))?
        .into_string()
        .map_err(|e| e.to_string())?;
    let v: serde_json::Value = serde_json::from_str(&body).map_err(|e| e.to_string())?;
    let tag = v["tag_name"].as_str().ok_or("GitHub sent no version.")?;
    if !is_newer(tag, CURRENT) {
        return Ok(None);
    }
    let url = v["assets"].as_array().and_then(|a| a.iter().find(|x| x["name"] == ASSET)).and_then(|x| x["browser_download_url"].as_str()).ok_or_else(|| format!("Release {tag} has no {ASSET} yet."))?;
    Ok(Some(Release { version: tag.trim_start_matches('v').to_owned(), url: url.to_owned() }))
}

pub fn download(rel: &Release) -> Result<PathBuf, String> {
    let dir = std::env::temp_dir().join("vial-update");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let path = dir.join(ASSET);
    let mut data = Vec::new();
    ureq::get(&rel.url).set("User-Agent", "vial-updater").call().map_err(|e| format!("Download failed: {e}"))?.into_reader().read_to_end(&mut data).map_err(|e| e.to_string())?;
    if data.len() < 100_000 {
        return Err("The download looks incomplete.".into());
    }
    std::fs::File::create(&path).and_then(|mut f| f.write_all(&data)).map_err(|e| e.to_string())?;
    Ok(path)
}

pub fn launch(path: &std::path::Path) -> Result<(), String> {
    #[cfg(windows)]
    let r = std::process::Command::new(path).arg("--update").spawn();
    #[cfg(target_os = "macos")]
    let r = {
        let mnt = "/Volumes/Vial";
        let ok = std::process::Command::new("hdiutil").args(["attach", "-nobrowse", "-readonly"]).arg(path).status().map_err(|e| e.to_string())?.success();
        if !ok {
            return Err("Could not mount the update disk image.".into());
        }
        let app_src = std::path::Path::new(mnt).join("Vial.app");
        let app_dst = std::path::Path::new("/Applications/Vial.app");
        let _ = std::fs::remove_dir_all(app_dst);
        let cp_ok = std::process::Command::new("cp").arg("-R").arg(&app_src).arg(app_dst).status().map_err(|e| e.to_string())?.success();
        let _ = std::process::Command::new("hdiutil").args(["detach", mnt, "-quiet"]).status();
        if !cp_ok {
            return Err("Could not copy Vial.app into /Applications.".into());
        }
        let _ = std::process::Command::new("xattr").args(["-cr", "/Applications/Vial.app"]).status();
        std::process::Command::new("sh").args(["-c", "sleep 1 && open -n /Applications/Vial.app"]).spawn()
    };
    #[cfg(all(not(windows), not(target_os = "macos")))]
    let r = {
        let dir = path.parent().ok_or("bad path")?;
        let ok = std::process::Command::new("tar").arg("-xzf").arg(path).arg("-C").arg(dir).status().map_err(|e| e.to_string())?.success();
        if !ok {
            return Err("Could not unpack the update.".into());
        }
        std::process::Command::new("sh").arg(dir.join("vial-linux-x86_64").join("install.sh")).arg("--update").spawn()
    };
    r.map(|_| ()).map_err(|e| format!("Could not start the installer: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versions_compare_numerically() {
        assert!(is_newer("v0.10.0", "0.9.9"));
        assert!(is_newer("1.0.0", "0.9.9"));
        assert!(!is_newer("v0.2.0", "0.2.0"));
        assert!(!is_newer("0.1.9", "0.2.0"));
    }
}
