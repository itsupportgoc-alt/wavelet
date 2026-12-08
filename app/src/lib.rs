//! Wavelet: an ad-free music player. Shared by the desktop program and the Android app.

pub mod accounts;
pub mod app;
pub mod library;
pub mod lyrics;
pub mod spotify;
pub mod m4a;
pub mod online;
pub mod player;
pub mod safe;
pub mod synth;
pub mod theme;
pub mod update;

pub use app::{set_data_dir, set_keyboard_hook, CrashReport, WaveletApp};

/// Where the app keeps its data folder (profiles, cache, and, on Android, a downloaded APK).
pub fn data_dir() -> std::path::PathBuf {
    crate::app::data_dir()
}

#[cfg(target_os = "android")]
pub mod android {
    use std::path::PathBuf;

    static INSTALL_HOOK: std::sync::Mutex<Option<Box<dyn Fn(PathBuf) + Send>>> = std::sync::Mutex::new(None);

    /// The Android embedding calls this once from `android_main` with a closure that
    /// starts the device's installer activity for the given APK path.
    pub fn set_install_hook(f: Box<dyn Fn(PathBuf) + Send>) {
        let mut slot = INSTALL_HOOK.lock().unwrap();
        *slot = Some(f);
    }

    /// Ask the device to install a freshly downloaded APK. Returns Ok when an installer
    /// hook is registered; the app keeps running and the user confirms in the installer.
    pub fn request_install() -> Result<(), String> {
        let apk = match crate::update::pending_apk() {
            Some(p) => p,
            None => return Err("No pending APK".into()),
        };
        let mut slot = INSTALL_HOOK.lock().unwrap();
        let hook = slot.take().ok_or("No install hook registered".to_string())?;
        hook(apk);
        *slot = Some(hook);
        Ok(())
    }
}

/// Shown in the app's profile page, so it is obvious which build is installed.
pub const VERSION: &str = "0.11.7";
