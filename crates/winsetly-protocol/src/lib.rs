//! Wire types shared by the WinPE agent and the server. JSON over HTTP on
//! the LAN; timestamps are Unix seconds so neither side needs a date crate.

use serde::{Deserialize, Serialize};
use winsetly_core::profile::WindowsVersion;
use winsetly_core::state::DeploymentState;

/// A machine that booted WinSetly and registered with the server.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MachineInfo {
    /// Stable id chosen by the agent, typically the MAC address.
    pub id: String,
    pub hostname: String,
    pub mac: String,
    pub ip: String,
    pub model: String,
    pub serial: String,
    /// "UEFI" or "BIOS".
    pub firmware: String,
}

/// One progress report from an installing machine.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProgressEvent {
    pub machine_id: String,
    pub state: DeploymentState,
    /// Overall percent 0-100; the server clamps and never moves it back.
    pub percent: u8,
    pub message: String,
    pub profile_id: Option<String>,
    pub timestamp_unix: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LogLevel {
    Info,
    Warning,
    Error,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LogCategory {
    System,
    Network,
    Disk,
    Image,
    Driver,
    App,
    Profile,
    Server,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LogEntry {
    pub timestamp_unix: i64,
    pub level: LogLevel,
    pub category: LogCategory,
    pub machine_id: Option<String>,
    pub message: String,
}

/// Compact profile row for lists; the full profile stays in core types.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProfileSummary {
    pub id: String,
    pub name: String,
    pub windows: WindowsVersion,
    pub edition: String,
    pub app_count: usize,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn progress_event_round_trips() {
        let event = ProgressEvent {
            machine_id: "aa:bb:cc:dd:ee:ff".into(),
            state: DeploymentState::ApplyingImage,
            percent: 42,
            message: "Applying image".into(),
            profile_id: Some("office".into()),
            timestamp_unix: 1_700_000_000,
        };
        let json = serde_json::to_string(&event).unwrap();
        assert!(json.contains("\"applying_image\""));
        let back: ProgressEvent = serde_json::from_str(&json).unwrap();
        assert_eq!(back, event);
    }

    #[test]
    fn log_entry_round_trips() {
        let entry = LogEntry {
            timestamp_unix: 1,
            level: LogLevel::Warning,
            category: LogCategory::Driver,
            machine_id: None,
            message: "fallback driver used".into(),
        };
        let back: LogEntry = serde_json::from_str(&serde_json::to_string(&entry).unwrap()).unwrap();
        assert_eq!(back, entry);
    }
}
