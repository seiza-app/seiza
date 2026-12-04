// Tells browsers how to start the bridge: a small "host manifest" naming Seiza's executable and
// the extension allowed to use it. On macOS and Linux it goes in each installed browser's
// NativeMessagingHosts folder. Windows browsers look in the registry instead, so there the
// manifests go in Seiza's own data folder, and a registry value under HKEY_CURRENT_USER points
// each installed browser at them. They're written on every launch, so they always point at the
// app wherever it's installed.

use std::path::{Path, PathBuf};

use serde_json::{Value, json};

/// The name the extension connects to. Only letters, digits, dots and underscores are allowed.
pub const HOST_NAME: &str = "io.github.lock_in_focus_app.lock_in";

/// The Chrome-family extension: the id unpacked builds get from the public `key` in the
/// extension's manifest, and the id the Chrome Web Store gave it (its build has no key).
const CHROME_EXTENSION_IDS: &[&str] = &["nfaamgjiehkppopelaampopbofjoepca", "nencjadggelocffidegejpekamaeopjc"];

/// The Firefox-family extension, from `browser_specific_settings` in its manifest.
pub const FIREFOX_EXTENSION_ID: &str = "lock-in@lock-in-focus-app.github.io";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Family {
    Chrome,
    Firefox,
}

/// A browser that may be installed, and where its host manifest goes.
struct Browser {
    /// The browser's own data folder: it's installed if this is there.
    dir: PathBuf,
    /// The host manifest's file.
    manifest: PathBuf,
    family: Family,
    /// On Windows, the registry keys under HKEY_CURRENT_USER\Software whose NativeMessagingHosts
    /// the browser reads. Empty elsewhere.
    keys: &'static [&'static str],
}

impl Browser {
    /// A browser that reads host manifests from a folder inside its own data folder.
    #[cfg(any(unix, test))]
    fn in_folder(dir: PathBuf, hosts: &str, family: Family) -> Self {
        let manifest = dir.join(hosts).join(format!("{HOST_NAME}.json"));
        Browser {
            dir,
            manifest,
            family,
            keys: &[],
        }
    }
}

/// The browsers Seiza knows how to link to on this computer.
fn browsers() -> Vec<Browser> {
    let mut list = Vec::new();
    #[cfg(target_os = "macos")]
    if let Some(support) = dirs::data_dir() {
        let chrome = [
            "Google/Chrome",
            "Google/Chrome Beta",
            "Google/Chrome for Testing",
            "Chromium",
            "BraveSoftware/Brave-Browser",
            "Microsoft Edge",
            "Vivaldi",
            "Arc/User Data",
        ];
        for dir in chrome {
            list.push(Browser::in_folder(
                support.join(dir),
                "NativeMessagingHosts",
                Family::Chrome,
            ));
        }
        for dir in ["Mozilla", "zen"] {
            list.push(Browser::in_folder(
                support.join(dir),
                "NativeMessagingHosts",
                Family::Firefox,
            ));
        }
    }
    #[cfg(target_os = "linux")]
    {
        if let Some(config) = dirs::config_dir() {
            let chrome = [
                "google-chrome",
                "google-chrome-beta",
                "chromium",
                "BraveSoftware/Brave-Browser",
                "microsoft-edge",
                "vivaldi",
            ];
            for dir in chrome {
                list.push(Browser::in_folder(
                    config.join(dir),
                    "NativeMessagingHosts",
                    Family::Chrome,
                ));
            }
        }
        if let Some(home) = dirs::home_dir() {
            for dir in [".mozilla", ".zen"] {
                list.push(Browser::in_folder(
                    home.join(dir),
                    "native-messaging-hosts",
                    Family::Firefox,
                ));
            }
        }
    }
    #[cfg(windows)]
    if let (Some(local), Some(roaming), Some(seiza)) =
        (dirs::data_local_dir(), dirs::data_dir(), crate::link::data_dir())
    {
        // Every Chrome-family browser shares one manifest, and every Firefox-family one another.
        let hosts = seiza.join("NativeMessagingHosts");
        let chrome_manifest = hosts.join("chrome").join(format!("{HOST_NAME}.json"));
        let firefox_manifest = hosts.join("firefox").join(format!("{HOST_NAME}.json"));
        // Each reads the key named after it. Edge reads Chrome's too, and Vivaldi has used
        // either, so it gets both.
        let chrome: [(&str, &'static [&'static str]); 6] = [
            ("Google/Chrome/User Data", &["Google\\Chrome"]),
            ("Google/Chrome Beta/User Data", &["Google\\Chrome"]),
            ("Google/Chrome for Testing/User Data", &["Google\\Chrome for Testing"]),
            ("Chromium/User Data", &["Chromium"]),
            (
                "BraveSoftware/Brave-Browser/User Data",
                &["BraveSoftware\\Brave-Browser"],
            ),
            ("Vivaldi/User Data", &["Vivaldi", "Google\\Chrome"]),
        ];
        for (dir, keys) in chrome {
            list.push(Browser {
                dir: local.join(dir),
                manifest: chrome_manifest.clone(),
                family: Family::Chrome,
                keys,
            });
        }
        list.push(Browser {
            dir: local.join("Microsoft/Edge/User Data"),
            manifest: chrome_manifest,
            family: Family::Chrome,
            keys: &["Microsoft\\Edge"],
        });
        // Zen is built from Firefox, and reads Firefox's key.
        for dir in ["Mozilla/Firefox", "zen"] {
            list.push(Browser {
                dir: roaming.join(dir),
                manifest: firefox_manifest.clone(),
                family: Family::Firefox,
                keys: &["Mozilla"],
            });
        }
    }
    list
}

fn manifest(family: Family, executable: &Path) -> Value {
    let mut manifest = json!({
        "name": HOST_NAME,
        "description": "Links the Seiza browser extension to the Seiza app",
        "path": executable,
        "type": "stdio",
    });
    match family {
        Family::Chrome => {
            let origins: Vec<_> = CHROME_EXTENSION_IDS
                .iter()
                .map(|id| format!("chrome-extension://{id}/"))
                .collect();
            manifest["allowed_origins"] = json!(origins);
        }
        Family::Firefox => manifest["allowed_extensions"] = json!([FIREFOX_EXTENSION_ID]),
    }
    manifest
}

/// Writes the host manifest for every installed browser, and on Windows points the browser at
/// it. Returns the files it wrote or left as they were, and skips browsers that aren't installed.
pub fn install(executable: &Path) -> Vec<std::io::Result<PathBuf>> {
    install_into(&browsers(), executable)
}

fn install_into(browsers: &[Browser], executable: &Path) -> Vec<std::io::Result<PathBuf>> {
    browsers
        .iter()
        .filter(|browser| browser.dir.is_dir())
        .map(|browser| {
            let file = &browser.manifest;
            let contents = serde_json::to_string_pretty(&manifest(browser.family, executable))?;
            if std::fs::read_to_string(file).ok().as_deref() != Some(contents.as_str()) {
                if let Some(dir) = file.parent() {
                    std::fs::create_dir_all(dir)?;
                }
                std::fs::write(file, contents)?;
            }
            for key in browser.keys {
                register(key, file)?;
            }
            Ok(file.clone())
        })
        .collect()
}

/// Points a browser that reads `HKEY_CURRENT_USER\Software\<key>\NativeMessagingHosts` at the
/// host manifest. Left as it is if it already points there.
#[cfg(windows)]
fn register(key: &str, manifest: &Path) -> std::io::Result<()> {
    let manifest = manifest
        .to_str()
        .ok_or_else(|| std::io::Error::other("the manifest's path isn't valid Unicode"))?;
    let key = windows_registry::CURRENT_USER
        .create(format!("Software\\{key}\\NativeMessagingHosts\\{HOST_NAME}"))
        .map_err(std::io::Error::other)?;
    // The key's default value, which has no name.
    if key.get_string("").ok().as_deref() != Some(manifest) {
        key.set_string("", manifest).map_err(std::io::Error::other)?;
    }
    Ok(())
}

/// Only Windows browsers look in the registry, and only they have keys to register.
#[cfg(not(windows))]
fn register(_key: &str, _manifest: &Path) -> std::io::Result<()> {
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn allows_only_lock_in() {
        let chrome = manifest(Family::Chrome, Path::new("/Apps/Seiza"));
        assert_eq!(chrome["name"], HOST_NAME);
        assert_eq!(chrome["path"], "/Apps/Seiza");
        assert_eq!(
            chrome["allowed_origins"],
            json!([
                "chrome-extension://nfaamgjiehkppopelaampopbofjoepca/",
                "chrome-extension://nencjadggelocffidegejpekamaeopjc/",
            ])
        );
        assert_eq!(chrome.get("allowed_extensions"), None);

        let firefox = manifest(Family::Firefox, Path::new("/Apps/Seiza"));
        assert_eq!(firefox["allowed_extensions"], json!([FIREFOX_EXTENSION_ID]));
        assert_eq!(firefox.get("allowed_origins"), None);
    }

    #[test]
    fn installs_only_for_browsers_that_are_there() {
        let root = std::env::temp_dir().join(format!("lock-in-hosts-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(root.join("Chrome")).unwrap();
        let browsers = [
            Browser::in_folder(root.join("Chrome"), "NativeMessagingHosts", Family::Chrome),
            Browser::in_folder(root.join("Missing"), "NativeMessagingHosts", Family::Firefox),
        ];

        let written: Vec<_> = install_into(&browsers, Path::new("/bin/lock-in"))
            .into_iter()
            .map(Result::unwrap)
            .collect();
        let expected = root
            .join("Chrome/NativeMessagingHosts")
            .join(format!("{HOST_NAME}.json"));
        assert_eq!(written, vec![expected.clone()]);
        let saved: Value = serde_json::from_str(&std::fs::read_to_string(&expected).unwrap()).unwrap();
        assert_eq!(saved["path"], "/bin/lock-in");
        assert!(!root.join("Missing").exists());

        // Running again leaves the file alone.
        assert!(install_into(&browsers, Path::new("/bin/lock-in"))[0].is_ok());
        std::fs::remove_dir_all(root).unwrap();
    }
}
