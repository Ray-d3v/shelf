use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};

use serde::Deserialize;

pub const REPO: &str = "Ray-d3v/shelf";
pub const CURRENT_VERSION: &str = env!("CARGO_PKG_VERSION");
const PREFERRED_ASSET: &str = "shelf-portable-win64.exe";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReleaseInfo {
    pub version: String,
    pub download_url: String,
    pub html_url: String,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub enum UpdateStatus {
    #[default]
    Idle,
    Checking,
    UpToDate,
    Available(ReleaseInfo),
    Downloading {
        info: ReleaseInfo,
        progress: Option<f32>,
    },
    Applying(ReleaseInfo),
    Failed,
}

impl UpdateStatus {
    pub fn available_release(&self) -> Option<&ReleaseInfo> {
        match self {
            Self::Available(info)
            | Self::Downloading { info, .. }
            | Self::Applying(info) => Some(info),
            _ => None,
        }
    }

    pub fn is_busy(&self) -> bool {
        matches!(
            self,
            Self::Checking | Self::Downloading { .. } | Self::Applying(_)
        )
    }

    pub fn is_downloading(&self) -> bool {
        matches!(self, Self::Downloading { .. } | Self::Applying(_))
    }

    pub fn is_banner_visible(&self) -> bool {
        matches!(
            self,
            Self::Checking
                | Self::UpToDate
                | Self::Downloading { .. }
                | Self::Applying(_)
                | Self::Failed
        )
    }
}

#[derive(Deserialize)]
struct GitHubRelease {
    tag_name: String,
    html_url: String,
    #[serde(default)]
    draft: bool,
    #[serde(default)]
    prerelease: bool,
    #[serde(default)]
    assets: Vec<GitHubAsset>,
}

#[derive(Deserialize)]
struct GitHubAsset {
    name: String,
    browser_download_url: String,
}

pub fn parse_semver(raw: &str) -> Option<(u64, u64, u64)> {
    let trimmed = raw.trim().trim_start_matches(['v', 'V']);
    let core = trimmed.split(['-', '+']).next()?;
    let mut parts = core.split('.');
    let major = parts.next()?.parse().ok()?;
    let minor = parts.next().unwrap_or("0").parse().ok()?;
    let patch = parts.next().unwrap_or("0").parse().ok()?;
    Some((major, minor, patch))
}

pub fn is_newer(remote_tag: &str, current: &str) -> bool {
    match (parse_semver(remote_tag), parse_semver(current)) {
        (Some(remote), Some(curr)) => remote > curr,
        _ => false,
    }
}

fn select_release(release: GitHubRelease, current_version: &str) -> Option<ReleaseInfo> {
    if release.draft || release.prerelease {
        return None;
    }
    if !is_newer(&release.tag_name, current_version) {
        return None;
    }
    let asset = release
        .assets
        .iter()
        .find(|a| a.name.eq_ignore_ascii_case(PREFERRED_ASSET))
        .or_else(|| {
            release
                .assets
                .iter()
                .find(|a| a.name.to_ascii_lowercase().ends_with(".exe"))
        })?;
    Some(ReleaseInfo {
        version: release.tag_name,
        download_url: asset.browser_download_url.clone(),
        html_url: release.html_url,
    })
}

fn agent(timeout: Duration) -> ureq::Agent {
    ureq::AgentBuilder::new()
        .timeout(timeout)
        .user_agent(&format!("shelf/{CURRENT_VERSION}"))
        .build()
}

pub fn check_latest() -> Result<Option<ReleaseInfo>, String> {
    let url = format!("https://api.github.com/repos/{REPO}/releases/latest");
    let resp = agent(Duration::from_secs(10))
        .get(&url)
        .set("Accept", "application/vnd.github+json")
        .call()
        .map_err(|e| e.to_string())?;
    let release: GitHubRelease = resp.into_json().map_err(|e| e.to_string())?;
    Ok(select_release(release, CURRENT_VERSION))
}

fn sibling_with_suffix(exe: &Path, suffix: &str) -> PathBuf {
    let mut os = exe.as_os_str().to_os_string();
    os.push(suffix);
    PathBuf::from(os)
}

/// Best-effort cleanup of leftover `.old` / `.new` binaries from a prior self-update.
pub fn cleanup_old_binary() {
    let Ok(exe) = std::env::current_exe() else {
        return;
    };
    let _ = fs::remove_file(sibling_with_suffix(&exe, ".old"));
    let _ = fs::remove_file(sibling_with_suffix(&exe, ".new"));
}

fn verify_downloaded_binary(path: &Path) -> Result<(), String> {
    let mut file = File::open(path).map_err(|e| e.to_string())?;
    let meta = file.metadata().map_err(|e| e.to_string())?;
    if meta.len() < 1024 * 64 {
        return Err("downloaded file is unexpectedly small".into());
    }
    #[cfg(target_os = "windows")]
    {
        let mut magic = [0u8; 2];
        file.read_exact(&mut magic).map_err(|e| e.to_string())?;
        if &magic != b"MZ" {
            return Err("downloaded file is not a valid Windows executable".into());
        }
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = &mut file;
    }
    Ok(())
}

/// Downloads the release binary with live progress callbacks, atomically replaces the running
/// executable, and spawns the new version.
pub fn download_and_apply(
    info: &ReleaseInfo,
    mut on_progress: impl FnMut(Option<f32>),
    mut on_applying: impl FnMut(),
) -> Result<(), String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let staging = sibling_with_suffix(&exe, ".new");
    let backup = sibling_with_suffix(&exe, ".old");

    let resp = agent(Duration::from_secs(120))
        .get(&info.download_url)
        .call()
        .map_err(|e| e.to_string())?;

    let total: Option<u64> = resp
        .header("Content-Length")
        .and_then(|v| v.parse::<u64>().ok())
        .filter(|&n| n > 0);

    let mut out = File::create(&staging).map_err(|e| e.to_string())?;
    let mut reader = resp.into_reader();
    let mut buf = [0u8; 64 * 1024];
    let mut downloaded: u64 = 0;
    let mut last_report = Instant::now();
    on_progress(total.map(|_| 0.0));

    loop {
        let n = match reader.read(&mut buf) {
            Ok(0) => break,
            Ok(n) => n,
            Err(err) => {
                let _ = fs::remove_file(&staging);
                return Err(err.to_string());
            }
        };
        if let Err(err) = out.write_all(&buf[..n]) {
            let _ = fs::remove_file(&staging);
            return Err(err.to_string());
        }
        downloaded += n as u64;
        if last_report.elapsed() >= Duration::from_millis(80) {
            last_report = Instant::now();
            on_progress(total.map(|t| (downloaded as f32 / t as f32).clamp(0.0, 1.0)));
        }
    }
    drop(out);
    on_progress(Some(1.0));
    on_applying();

    if let Err(err) = verify_downloaded_binary(&staging) {
        let _ = fs::remove_file(&staging);
        return Err(err);
    }

    let _ = fs::remove_file(&backup);
    if let Err(err) = fs::rename(&exe, &backup) {
        let _ = fs::remove_file(&staging);
        return Err(err.to_string());
    }

    if let Err(err) = fs::rename(&staging, &exe) {
        let _ = fs::rename(&backup, &exe);
        let _ = fs::remove_file(&staging);
        return Err(err.to_string());
    }

    Command::new(&exe).spawn().map_err(|e| e.to_string())?;
    Ok(())
}

pub fn spawn_download_and_apply(handle: rune::AppHandle<crate::model::State>, info: ReleaseInfo) {
    let initial = info.clone();
    handle.update(move |s, _| {
        s.update = UpdateStatus::Downloading {
            info: initial,
            progress: Some(0.0),
        };
    });
    std::thread::spawn(move || {
        let progress_handle = handle.clone();
        let progress_info = info.clone();
        let applying_handle = handle.clone();
        let applying_info = info.clone();

        let result = download_and_apply(
            &info,
            move |pct| {
                let info = progress_info.clone();
                progress_handle.update(move |s, _| {
                    s.update = UpdateStatus::Downloading {
                        info,
                        progress: pct,
                    };
                });
            },
            move || {
                let info = applying_info.clone();
                applying_handle.update(move |s, _| {
                    s.update = UpdateStatus::Applying(info);
                });
            },
        );

        match result {
            Ok(()) => handle.quit(),
            Err(_) => {
                let fallback_url = info.html_url.clone();
                handle.update(move |s, _| {
                    s.update = UpdateStatus::Available(info);
                });
                open_release_page(&fallback_url);
            }
        }
    });
}

pub fn open_release_page(url: &str) {
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        let _ = Command::new("cmd")
            .args(["/C", "start", "", url])
            .creation_flags(CREATE_NO_WINDOW)
            .spawn();
    }
    #[cfg(target_os = "macos")]
    {
        let _ = Command::new("open").arg(url).spawn();
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        let _ = Command::new("xdg-open").arg(url).spawn();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn semver_comparison_handles_v_prefix_and_prerelease() {
        assert_eq!(parse_semver("v1.2.3"), Some((1, 2, 3)));
        assert_eq!(parse_semver("1.0.0-rc.1"), Some((1, 0, 0)));
        assert!(is_newer("v1.2.0", "1.1.0"));
        assert!(is_newer("v2.0.0", "1.9.9"));
        assert!(!is_newer("v1.1.0", "1.1.0"));
        assert!(!is_newer("v1.0.0", "1.1.0"));
    }

    #[test]
    fn select_release_picks_portable_windows_asset() {
        let json = r#"{
            "tag_name": "v1.2.0",
            "html_url": "https://github.com/Ray-d3v/shelf/releases/tag/v1.2.0",
            "draft": false,
            "prerelease": false,
            "assets": [
                { "name": "checksums.txt", "browser_download_url": "https://example.com/checksums.txt" },
                { "name": "shelf-portable-win64.exe", "browser_download_url": "https://example.com/shelf-portable-win64.exe" }
            ]
        }"#;
        let rel: GitHubRelease = serde_json::from_str(json).expect("valid release json");
        let picked = select_release(rel, "1.1.0").expect("should pick newer release");
        assert_eq!(picked.version, "v1.2.0");
        assert_eq!(picked.download_url, "https://example.com/shelf-portable-win64.exe");
    }

    #[test]
    fn select_release_skips_same_or_draft_release() {
        let json = r#"{
            "tag_name": "v1.1.0",
            "html_url": "https://github.com/Ray-d3v/shelf/releases/tag/v1.1.0",
            "draft": false,
            "prerelease": false,
            "assets": [
                { "name": "shelf-portable-win64.exe", "browser_download_url": "https://example.com/shelf-portable-win64.exe" }
            ]
        }"#;
        let rel: GitHubRelease = serde_json::from_str(json).expect("valid release json");
        assert!(select_release(rel, "1.1.0").is_none());
    }
}
