//! Install profiles: everything an operator can preset on the server or on
//! an offline USB export. Passwords are deliberately not part of a profile;
//! they are entered at install time and never stored.

use serde::{Deserialize, Serialize};

use crate::apps;
use crate::error::{invalid, Result};

pub const PROFILE_SCHEMA_VERSION: u32 = 1;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WindowsVersion {
    Windows7,
    Windows10,
    Windows11,
}

impl WindowsVersion {
    pub fn label(&self) -> &'static str {
        match self {
            WindowsVersion::Windows7 => "Windows 7",
            WindowsVersion::Windows10 => "Windows 10",
            WindowsVersion::Windows11 => "Windows 11",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum Firmware {
    /// Detect from the machine at boot (UEFI vs legacy BIOS).
    #[default]
    Auto,
    Uefi,
    Bios,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum PartitionMode {
    /// Wipe the target disk and apply the standard layout.
    #[default]
    Auto,
    /// Operator picks an existing partition; the others are preserved.
    ManualExisting,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WindowsChoice {
    pub version: WindowsVersion,
    /// Edition name as it appears in the image, e.g. "Pro" or "Ultimate".
    pub edition: String,
    /// Image language, e.g. "en-US".
    pub language: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Locale {
    pub time_zone: String,
    pub system_locale: String,
    pub ui_language: String,
    /// Windows input locale ids, first entry is the default keyboard.
    pub keyboards: Vec<String>,
}

impl Default for Locale {
    fn default() -> Self {
        Locale {
            time_zone: "Iran Standard Time".to_string(),
            system_locale: "en-US".to_string(),
            ui_language: "en-US".to_string(),
            // US keyboard first, Persian second.
            keyboards: vec!["0409:00000409".to_string(), "0429:00000429".to_string()],
        }
    }
}

/// The local account created during setup. No password field by design.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UserAccount {
    pub username: String,
    pub is_admin: bool,
}

impl Default for UserAccount {
    fn default() -> Self {
        UserAccount {
            username: "Admin".to_string(),
            is_admin: true,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum HostnameSource {
    #[default]
    Serial,
    Username,
    Fixed,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct HostnamePattern {
    /// Optional brand prefix, e.g. "LAB". Empty by default; each site sets
    /// its own. The generated name is `PREFIX-SERIAL` or just the serial.
    pub prefix: String,
    pub source: HostnameSource,
    pub fixed_name: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case", tag = "mode")]
pub enum NetworkConfig {
    #[default]
    Dhcp,
    Static {
        ip: String,
        prefix_len: u8,
        gateway: String,
        dns: Vec<String>,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Tweaks {
    pub disable_telemetry: bool,
    pub disable_onedrive_startup: bool,
    pub remove_bloat_apps: bool,
    pub windows_update_enabled: bool,
    /// BitLocker stays off unless a site explicitly turns it on.
    pub bitlocker_enabled: bool,
    /// Bypass Windows 11 TPM/CPU/RAM checks on older hardware.
    pub bypass_windows11_requirements: bool,
}

impl Default for Tweaks {
    fn default() -> Self {
        Tweaks {
            disable_telemetry: true,
            disable_onedrive_startup: true,
            remove_bloat_apps: true,
            windows_update_enabled: true,
            bitlocker_enabled: false,
            bypass_windows11_requirements: true,
        }
    }
}

/// How Windows is activated. WinSetly only points Windows at licensing the
/// operator already owns: their KMS host, a MAK key entered at install time
/// (never stored), or an existing digital license.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case", tag = "mode")]
pub enum Activation {
    #[default]
    None,
    DigitalLicense,
    MakKeyAtInstall,
    KmsHost {
        host: String,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Profile {
    pub schema_version: u32,
    /// Stable id, also used as the storage file name on the server.
    pub id: String,
    pub name: String,
    pub windows: WindowsChoice,
    pub firmware: Firmware,
    pub partition_mode: PartitionMode,
    pub locale: Locale,
    pub user: UserAccount,
    pub hostname: HostnamePattern,
    pub network: NetworkConfig,
    /// Selected app ids from the catalog (see `apps` module).
    pub apps: Vec<String>,
    pub tweaks: Tweaks,
    pub activation: Activation,
}

impl Profile {
    /// A sensible starting profile: Windows 11 Pro, standard layout,
    /// Tehran time zone, US + Persian keyboards, default app set.
    pub fn new_default(id: impl Into<String>, name: impl Into<String>) -> Self {
        Profile {
            schema_version: PROFILE_SCHEMA_VERSION,
            id: id.into(),
            name: name.into(),
            windows: WindowsChoice {
                version: WindowsVersion::Windows11,
                edition: "Pro".to_string(),
                language: "en-US".to_string(),
            },
            firmware: Firmware::Auto,
            partition_mode: PartitionMode::Auto,
            locale: Locale::default(),
            user: UserAccount::default(),
            hostname: HostnamePattern::default(),
            network: NetworkConfig::default(),
            apps: apps::default_app_ids(),
            tweaks: Tweaks::default(),
            activation: Activation::default(),
        }
    }

    pub fn validate(&self) -> Result<()> {
        if self.schema_version != PROFILE_SCHEMA_VERSION {
            return invalid(format!(
                "unsupported profile schema version {}",
                self.schema_version
            ));
        }
        if !is_valid_id(&self.id) {
            return invalid("profile id must be lowercase letters, digits, '-' or '_'");
        }
        if self.name.trim().is_empty() {
            return invalid("profile name must not be empty");
        }
        if self.windows.edition.trim().is_empty() {
            return invalid("windows edition must not be empty");
        }
        if !is_valid_username(&self.user.username) {
            return invalid(format!("invalid username '{}'", self.user.username));
        }
        if self.locale.keyboards.is_empty() {
            return invalid("at least one keyboard layout is required");
        }
        if self.hostname.source == HostnameSource::Fixed
            && crate::hostname::validate(&self.hostname.fixed_name).is_err()
        {
            return invalid("fixed hostname is not a valid computer name");
        }
        if let NetworkConfig::Static {
            ip,
            prefix_len,
            gateway,
            ..
        } = &self.network
        {
            if ip.parse::<std::net::Ipv4Addr>().is_err() {
                return invalid(format!("invalid static IP '{ip}'"));
            }
            if *prefix_len > 32 {
                return invalid("static prefix length must be 0-32");
            }
            if gateway.parse::<std::net::Ipv4Addr>().is_err() {
                return invalid(format!("invalid gateway '{gateway}'"));
            }
        }
        if let Activation::KmsHost { host } = &self.activation {
            if host.trim().is_empty() {
                return invalid("KMS host must not be empty");
            }
        }
        for app in &self.apps {
            if apps::find(app).is_none() {
                return invalid(format!("unknown app id '{app}'"));
            }
        }
        Ok(())
    }
}

pub fn is_valid_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 64
        && id
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-' || c == '_')
}

fn is_valid_username(name: &str) -> bool {
    let name = name.trim();
    !name.is_empty()
        && name.len() <= 20
        && !name.chars().any(|c| "\"/\\[]:;|=,+*?<>@".contains(c))
        && !name.eq_ignore_ascii_case("administrator")
        && !name.eq_ignore_ascii_case("guest")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_profile_is_valid() {
        Profile::new_default("office", "Office").validate().unwrap();
    }

    #[test]
    fn profile_json_has_no_password() {
        let json = serde_json::to_string(&Profile::new_default("a", "A")).unwrap();
        assert!(!json.to_lowercase().contains("password"));
    }

    #[test]
    fn rejects_bad_id_and_username() {
        let mut p = Profile::new_default("Bad Id!", "X");
        assert!(p.validate().is_err());
        p.id = "ok".into();
        p.user.username = "Administrator".into();
        assert!(p.validate().is_err());
    }

    #[test]
    fn rejects_unknown_app_and_empty_kms() {
        let mut p = Profile::new_default("ok", "X");
        p.apps.push("nope".into());
        assert!(p.validate().is_err());
        p.apps.clear();
        p.activation = Activation::KmsHost { host: " ".into() };
        assert!(p.validate().is_err());
    }

    #[test]
    fn rejects_bad_static_network() {
        let mut p = Profile::new_default("ok", "X");
        p.network = NetworkConfig::Static {
            ip: "999.1.1.1".into(),
            prefix_len: 24,
            gateway: "192.168.1.1".into(),
            dns: vec![],
        };
        assert!(p.validate().is_err());
    }
}
