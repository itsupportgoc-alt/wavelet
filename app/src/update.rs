//! Updates: Wavelet asks GitHub for the newest release and installs it.
//!
//! On Windows the program replaces itself: it renames the running file, puts the new
//! one in its place and starts it, so one click updates the installed app.
//! On Android the phone must confirm every app install, so the app downloads the
//! APK and asks the device to install it (the user still confirms in the installer).
//!
//! The Android embedding side supplies `request_install` so the app can hand the
//! downloaded APK to the device's installer activity.

use std::path::PathBuf;
use crate::online::http_get;

/// Where Wavelet's releases live.
pub const REPO: &str = "itsupportgoc-alt/wavelet";

#[derive(Clone, Debug, Default)]
pub struct Release {
    pub version: String,
    pub page: String,
    pub exe: String,
    pub apk: String,
}

fn parts(v: &str) -> Vec<u32> {
    v.trim_start_matches(['v', 'V'])
        .split('.')
        .map(|p| p.chars().take_while(|c| c.is_ascii_digit()).collect::<String>().parse().unwrap_or(0))
        .collect()
}

/// True when `other` is a newer version than `current` ("0.11.2" is newer than "0.11.1").
pub fn is_newer(current: &str, other: &str) -> bool {
    let (a, b) = (parts(current), parts(other));
    for i in 0..a.len().max(b.len()) {
        let (x, y) = (a.get(i).copied().unwrap_or(0), b.get(i).copied().unwrap_or(0));
        if x != y {
            return y > x;
        }
    }
    false
}

/// Ask GitHub for the newest published release.
pub fn check() -> Result<Release, String> {
    let body = http_get(&format!("https://api.github.com/repos/{REPO}/releases/latest"))
        .map_err(|_| "Couldn't reach GitHub. Check your internet connection.".to_string())?;
    let v: serde_json::Value = serde_json::from_slice(&body)
        .map_err(|_| "Couldn't read the update information from GitHub.".to_string())?;
    let version = v
        .get("tag_name")
        .and_then(|t| t.as_str())
        .unwrap_or("")
        .trim_start_matches(['v', 'V'])
        .to_string();
    if version.is_empty() {
        return Err("No update has been published yet.".into());
    }
    let mut rel = Release {
        version,
        page: v.get("html_url").and_then(|t| t.as_str()).unwrap_or("").to_string(),
        ..Default::default()
    };
    if let Some(list) = v.get("assets").and_then(|a| a.as_array()) {
        for a in list {
            let name = a.get("name").and_then(|n| n.as_str()).unwrap_or("").to_ascii_lowercase();
            let url = a.get("browser_download_url").and_then(|u| u.as_str()).unwrap_or("").to_string();
            if rel.exe.is_empty() && name.ends_with(".exe") {
                rel.exe = url.clone();
            }
            if rel.apk.is_empty() && name.ends_with(".apk") {
                rel.apk = url;
            }
        }
    }
    Ok(rel)
}

/// The file this platform should download.
pub fn download_url(rel: &Release) -> String {
    #[cfg(not(target_os = "android"))]
    let pick = &rel.exe;
    #[cfg(target_os = "android")]
    let pick = &rel.apk;
    if pick.is_empty() {
        rel.page.clone()
    } else {
        pick.clone()
    }
}

/// The path to a freshly downloaded APK, if one is sitting in the app's data folder.
#[cfg(target_os = "android")]
pub fn pending_apk() -> Option<PathBuf> {
    let dir = crate::data_dir();
    let apk = dir.join("wavelet-update.apk");
    if apk.exists() {
        Some(apk)
    } else {
        None
    }
}

/// Fetch the Android APK into the app's data folder for a later install request.
#[cfg(target_os = "android")]
pub fn download_apk(rel: &Release) -> Result<PathBuf, String> {
    if rel.apk.is_empty() {
        return Err("This update has no Android download yet.".into());
    }
    let bytes = crate::online::http_get(&rel.apk)
        .map_err(|_| "The download didn't finish. Try again.".to_string())?;
    if bytes.len() < 1_000_000 {
        return Err("The download was incomplete. Try again.".into());
    }
    let dir = crate::data_dir();
    std::fs::create_dir_all(&dir).map_err(|e| format!("Couldn't prepare the update folder: {e}"))?;
    let apk = dir.join(format!("wavelet-update.apk"));
    std::fs::write(&apk, bytes).map_err(|e| format!("Couldn't save the update: {e}"))?;
    Ok(apk)
}

/// Download and install a newer release.
///
/// On Windows the program replaces itself: it renames the running file, puts the new
/// one in its place and starts it, so one click updates the installed app.
/// On Android the app downloads the APK into its own data folder and asks the device
/// to install it; the user still confirms in the installer.
pub fn install(rel: &Release) -> Result<(), String> {
    #[cfg(not(target_os = "android"))]
    {
        if rel.exe.is_empty() {
            return Err("This update has no Windows download yet.".into());
        }
        let me = std::env::current_exe().map_err(|e| format!("Couldn't find this program: {e}"))?;
        let fresh = std::env::temp_dir().join("wavelet-update.exe");
        let bytes = http_get(&rel.exe)?;
        if bytes.len() < 1_000_000 {
            return Err("The download was incomplete. Try again.".into());
        }
        std::fs::write(&fresh, &bytes).map_err(|e| format!("Couldn't save the update: {e}"))?;

        // Windows lets a running program be renamed, so step aside, drop the new file in,
        // and start it. If anything fails, put the old one back.
        let old = me.with_extension("old.exe");
        let _ = std::fs::remove_file(&old);
        std::fs::rename(&me, &old).map_err(|e| format!("Couldn't replace the program: {e}"))?;
        if let Err(e) = std::fs::copy(&fresh, &me) {
            let _ = std::fs::rename(&old, &me);
            return Err(format!("Couldn't replace the program: {e}"));
        }
        let _ = std::fs::remove_file(&fresh);
        let mut cmd = std::process::Command::new(&me);
        if let Some(dir) = me.parent() {
            cmd.current_dir(dir);
        }
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            cmd.creation_flags(0x0800_0000);
        }
        cmd.spawn().map_err(|e| format!("The update is in place, but it wouldn't start: {e}"))?;
        Ok(())
    }
    #[cfg(target_os = "android")]
    {
        download_apk(rel)?;
        // Hand the APK to the device installer. The app stays open; the installer
        // prompts the user. If there is no installer hook, fall back to the download
        // page so the update is still reachable.
        if let Err(_) = crate::android::request_install() {
            return Err(format!("{}", rel.page));
        }
        Ok(())
    }
}

/// Removes the previous program left next to this one by an update.
#[cfg(not(target_os = "android"))]
pub fn clean_leftover() {
    if let Ok(me) = std::env::current_exe() {
        let _ = std::fs::remove_file(me.with_extension("old.exe"));
    }
}

#[cfg(target_os = "android")]
pub fn clean_leftover() {}

#[cfg(test)]
mod tests {
    use super::*;

    /// Real network: the published release is readable and names both downloads.
    #[test]
    #[ignore]
    fn reads_the_published_release() {
        let rel = check().expect("release readable");
        println!("newest {} page {} exe {} apk {}", rel.version, rel.page, rel.exe, rel.apk);
        assert!(!rel.version.is_empty());
        assert!(rel.exe.ends_with(".exe"), "{}", rel.exe);
        assert!(rel.apk.ends_with(".apk"), "{}", rel.apk);
    }

    #[test]
    fn version_order() {
        assert!(is_newer("0.11.1", "0.11.2"));
        assert!(is_newer("0.9.9", "0.11.0"));
        assert!(!is_newer("0.11.1", "0.11.1"));
        assert!(!is_newer("0.11.1", "0.10.9"));
        assert!(is_newer("0.11.1", "v0.12"));
    }
}
