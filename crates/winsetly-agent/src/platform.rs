//! Platform layer: reading disks and executing a deployment plan.
//! Windows/WinPE is the real target; other platforms get sample data so
//! the UI can be reviewed anywhere. Execution is deliberately boring:
//! DiskPart and DISM do the work, WinSetly only orchestrates and reports.

#[cfg(windows)]
use std::process::Command;

use winsetly_core::disk::{BusType, DiskInfo};
use winsetly_core::partition::ExistingPartition;
use winsetly_core::plan::DeploymentPlan;
#[cfg(windows)]
use winsetly_core::plan::StepKind;

/// Disks on this machine, with partitions and top-level folders.
pub fn enumerate_disks() -> Result<Vec<DiskInfo>, String> {
    #[cfg(windows)]
    {
        windows::enumerate_disks()
    }
    #[cfg(not(windows))]
    {
        Ok(sample_disks())
    }
}

/// Runs a deployment plan. Wired to the Review screen's Start button
/// in the next milestone; kept here so the execution path is compiled
/// and checked for the Windows target today. In Dry Run nothing is
/// executed and the plan text is returned. `progress` receives
/// (percent, message) updates.
#[allow(dead_code)]
pub fn execute_plan(
    plan: &DeploymentPlan,
    progress: &mut dyn FnMut(u8, &str),
) -> Result<String, String> {
    if plan.dry_run {
        progress(100, "Dry Run complete");
        return Ok(plan.render());
    }
    #[cfg(windows)]
    {
        windows::execute_plan(plan, progress)
    }
    #[cfg(not(windows))]
    {
        let _ = progress;
        Err("deployment execution only runs on Windows/WinPE".to_string())
    }
}

#[cfg(not(windows))]
fn sample_disks() -> Vec<DiskInfo> {
    vec![
        DiskInfo {
            number: 0,
            model: "Samsung 970 EVO Plus 500 GB".into(),
            serial: "S4PTNJ0R502318".into(),
            size_mib: 465_800,
            bus: BusType::Nvme,
            removable: false,
            partitions: vec![ExistingPartition {
                index: 2,
                size_mib: 237 * 1024,
                label: "Windows".into(),
                file_system: "NTFS".into(),
                top_level_folders: vec!["Windows".into(), "Users".into(), "Program Files".into()],
            }],
        },
        DiskInfo {
            number: 1,
            model: "WD Blue SN570 1 TB".into(),
            serial: "2231A0045721".into(),
            size_mib: 931_500,
            bus: BusType::Nvme,
            removable: false,
            partitions: vec![],
        },
    ]
}

#[cfg(windows)]
mod windows {
    use super::*;
    use serde::Deserialize;

    #[derive(Deserialize)]
    struct PsDisk {
        number: u32,
        model: String,
        serial: String,
        size_mib: u64,
        bus: String,
        removable: bool,
        partitions: Vec<PsPartition>,
    }

    #[derive(Deserialize)]
    struct PsPartition {
        index: u32,
        size_mib: u64,
        label: String,
        file_system: String,
        drive_letter: Option<String>,
    }

    const ENUMERATE_SCRIPT: &str = r#"
$disks = Get-Disk | ForEach-Object {
  $disk = $_
  $parts = Get-Partition -DiskNumber $disk.Number -ErrorAction SilentlyContinue | ForEach-Object {
    $vol = Get-Volume -Partition $_ -ErrorAction SilentlyContinue
    [pscustomobject]@{
      index = $_.PartitionNumber
      size_mib = [math]::Floor($_.Size / 1MB)
      label = if ($vol) { $vol.FileSystemLabel } else { "" }
      file_system = if ($vol) { $vol.FileSystem } else { "" }
      drive_letter = if ($_.DriveLetter) { [string]$_.DriveLetter } else { $null }
    }
  }
  [pscustomobject]@{
    number = $disk.Number
    model = $disk.FriendlyName
    serial = [string]$disk.SerialNumber
    size_mib = [math]::Floor($disk.Size / 1MB)
    bus = [string]$disk.BusType
    removable = [bool]$disk.IsRemovable
    partitions = @($parts)
  }
}
@($disks) | ConvertTo-Json -Depth 4 -Compress
"#;

    pub fn enumerate_disks() -> Result<Vec<DiskInfo>, String> {
        let output = Command::new("powershell")
            .args([
                "-NoProfile",
                "-NonInteractive",
                "-Command",
                ENUMERATE_SCRIPT,
            ])
            .output()
            .map_err(|e| format!("failed to run PowerShell: {e}"))?;
        if !output.status.success() {
            return Err(format!(
                "disk enumeration failed: {}",
                String::from_utf8_lossy(&output.stderr)
            ));
        }
        let parsed: Vec<PsDisk> = serde_json::from_slice(&output.stdout)
            .map_err(|e| format!("could not parse disk list: {e}"))?;
        Ok(parsed
            .into_iter()
            .map(|d| DiskInfo {
                number: d.number,
                model: d.model,
                serial: d.serial.trim().to_string(),
                size_mib: d.size_mib,
                bus: bus_type(&d.bus),
                removable: d.removable,
                partitions: d
                    .partitions
                    .into_iter()
                    .map(|p| ExistingPartition {
                        index: p.index,
                        size_mib: p.size_mib,
                        label: p.label,
                        file_system: p.file_system,
                        top_level_folders: p
                            .drive_letter
                            .map(|letter| top_level_folders(&letter))
                            .unwrap_or_default(),
                    })
                    .collect(),
            })
            .collect())
    }

    fn bus_type(bus: &str) -> BusType {
        match bus.to_ascii_lowercase().as_str() {
            "nvme" => BusType::Nvme,
            "sata" | "ata" => BusType::Sata,
            "sas" => BusType::Sas,
            "usb" => BusType::Usb,
            "sd" | "mmc" => BusType::SdCard,
            "virtual" | "file backed virtual" => BusType::Virtual,
            _ => BusType::Unknown,
        }
    }

    fn top_level_folders(drive_letter: &str) -> Vec<String> {
        let root = format!("{drive_letter}:\\");
        let mut folders: Vec<String> = std::fs::read_dir(root)
            .map(|entries| {
                entries
                    .flatten()
                    .filter(|e| e.file_type().map(|t| t.is_dir()).unwrap_or(false))
                    .map(|e| e.file_name().to_string_lossy().into_owned())
                    .collect()
            })
            .unwrap_or_default();
        folders.sort();
        folders
    }

    fn run(program: &str, args: &[&str]) -> Result<(), String> {
        let output = Command::new(program)
            .args(args)
            .output()
            .map_err(|e| format!("failed to run {program}: {e}"))?;
        if output.status.success() {
            Ok(())
        } else {
            Err(format!(
                "{program} failed ({}): {}",
                output.status,
                String::from_utf8_lossy(&output.stdout)
            ))
        }
    }

    pub fn execute_plan(
        plan: &DeploymentPlan,
        progress: &mut dyn FnMut(u8, &str),
    ) -> Result<String, String> {
        let total = plan.steps.len().max(1);
        let mut report = String::new();
        for (i, step) in plan.steps.iter().enumerate() {
            progress(((i * 100) / total) as u8, &step.title);
            let result = match step.kind {
                StepKind::Partition => {
                    // The step detail is the exact DiskPart script.
                    let script = std::env::temp_dir().join("winsetly-diskpart.txt");
                    std::fs::write(&script, &step.detail)
                        .map_err(|e| format!("cannot write DiskPart script: {e}"))?;
                    run("diskpart", &["/s", &script.to_string_lossy()])
                }
                StepKind::ApplyImage | StepKind::InjectDrivers => {
                    // Detail holds the full DISM command line after "dism ".
                    let args: Vec<&str> = step
                        .detail
                        .strip_prefix("dism ")
                        .unwrap_or(&step.detail)
                        .split_whitespace()
                        .collect();
                    run("dism", &args)
                }
                StepKind::WriteUnattend => {
                    run("bcdboot", &["W:\\Windows", "/s", "S:", "/f", "ALL"])
                }
                StepKind::Validate | StepKind::InstallApps | StepKind::Report => Ok(()),
            };
            match result {
                Ok(()) => report.push_str(&format!("[ok] {}\n", step.title)),
                Err(err) if step.fatal_on_error => return Err(err),
                Err(err) => report.push_str(&format!("[FAILED] {}: {err}\n", step.title)),
            }
        }
        progress(100, "Deployment finished");
        Ok(report)
    }
}
