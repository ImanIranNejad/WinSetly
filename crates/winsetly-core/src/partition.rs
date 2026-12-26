//! Partition plans. Two modes: a standard automatic layout that wipes the
//! target disk, and a manual mode where the operator installs onto an
//! existing partition while every other partition is preserved untouched.
//! The wizard shows each partition's top-level folders so the previous
//! Windows partition is obvious; no serial-number confirmation is needed.

use serde::{Deserialize, Serialize};

use crate::error::{invalid, Result};

/// Standard sizes (MiB), following current Microsoft guidance.
pub const EFI_SIZE_MIB: u64 = 300;
pub const MSR_SIZE_MIB: u64 = 16;
pub const RECOVERY_SIZE_MIB: u64 = 1024;
pub const MBR_SYSTEM_SIZE_MIB: u64 = 100;
pub const MIN_WINDOWS_SIZE_MIB: u64 = 20 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DiskLayout {
    Gpt,
    Mbr,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PartitionKind {
    Efi,
    Msr,
    SystemReserved,
    Windows,
    Recovery,
    Data,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlannedPartition {
    pub kind: PartitionKind,
    /// `None` means "take the remaining space" (the Windows partition).
    pub size_mib: Option<u64>,
    pub label: String,
    pub format: bool,
    /// Existing partition that must be left exactly as it is.
    pub preserve: bool,
    /// Index of the existing partition this entry refers to, if any.
    pub existing_index: Option<u32>,
}

impl PlannedPartition {
    fn new(kind: PartitionKind, size_mib: Option<u64>, label: &str) -> Self {
        PlannedPartition {
            kind,
            size_mib,
            label: label.to_string(),
            format: true,
            preserve: false,
            existing_index: None,
        }
    }
}

/// An existing partition as read from the disk, with its top-level folders
/// for display in the wizard.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExistingPartition {
    pub index: u32,
    pub size_mib: u64,
    pub label: String,
    pub file_system: String,
    pub top_level_folders: Vec<String>,
}

impl ExistingPartition {
    /// Heuristic the wizard uses to badge the previous Windows partition.
    pub fn looks_like_windows(&self) -> bool {
        let has = |name: &str| {
            self.top_level_folders
                .iter()
                .any(|f| f.eq_ignore_ascii_case(name))
        };
        has("Windows") && (has("Users") || has("Program Files"))
    }
}

/// The standard automatic layout for a disk of `disk_size_mib`.
pub fn default_plan(layout: DiskLayout, disk_size_mib: u64) -> Result<Vec<PlannedPartition>> {
    let fixed = match layout {
        DiskLayout::Gpt => EFI_SIZE_MIB + MSR_SIZE_MIB + RECOVERY_SIZE_MIB,
        DiskLayout::Mbr => MBR_SYSTEM_SIZE_MIB + RECOVERY_SIZE_MIB,
    };
    if disk_size_mib < fixed + MIN_WINDOWS_SIZE_MIB {
        return invalid(format!(
            "disk is too small: need at least {} MiB",
            fixed + MIN_WINDOWS_SIZE_MIB
        ));
    }
    let plan = match layout {
        DiskLayout::Gpt => vec![
            PlannedPartition::new(PartitionKind::Efi, Some(EFI_SIZE_MIB), "EFI"),
            PlannedPartition::new(PartitionKind::Msr, Some(MSR_SIZE_MIB), "MSR"),
            PlannedPartition::new(PartitionKind::Windows, None, "Windows"),
            PlannedPartition::new(PartitionKind::Recovery, Some(RECOVERY_SIZE_MIB), "Recovery"),
        ],
        DiskLayout::Mbr => vec![
            PlannedPartition::new(
                PartitionKind::SystemReserved,
                Some(MBR_SYSTEM_SIZE_MIB),
                "System Reserved",
            ),
            PlannedPartition::new(PartitionKind::Windows, None, "Windows"),
            PlannedPartition::new(PartitionKind::Recovery, Some(RECOVERY_SIZE_MIB), "Recovery"),
        ],
    };
    validate_plan(layout, disk_size_mib, &plan)?;
    Ok(plan)
}

/// Manual mode: install onto `target_index`, preserve everything else.
pub fn manual_plan(
    existing: &[ExistingPartition],
    target_index: u32,
) -> Result<Vec<PlannedPartition>> {
    let target = existing
        .iter()
        .find(|p| p.index == target_index)
        .ok_or_else(|| crate::Error::Validation(format!("partition {target_index} not found")))?;
    if target.size_mib < MIN_WINDOWS_SIZE_MIB {
        return invalid("target partition is smaller than 20 GiB");
    }
    Ok(existing
        .iter()
        .map(|p| {
            let is_target = p.index == target_index;
            PlannedPartition {
                kind: if is_target {
                    PartitionKind::Windows
                } else {
                    PartitionKind::Data
                },
                size_mib: Some(p.size_mib),
                label: if is_target {
                    "Windows".to_string()
                } else {
                    p.label.clone()
                },
                format: is_target,
                preserve: !is_target,
                existing_index: Some(p.index),
            }
        })
        .collect())
}

pub fn validate_plan(
    layout: DiskLayout,
    disk_size_mib: u64,
    plan: &[PlannedPartition],
) -> Result<()> {
    let windows: Vec<_> = plan
        .iter()
        .filter(|p| p.kind == PartitionKind::Windows)
        .collect();
    if windows.len() != 1 {
        return invalid("plan must contain exactly one Windows partition");
    }
    if windows[0].preserve {
        return invalid("the Windows target partition cannot be preserved");
    }
    if layout == DiskLayout::Gpt
        && !plan
            .iter()
            .any(|p| p.kind == PartitionKind::Efi && !p.preserve)
        && plan.iter().all(|p| p.existing_index.is_none())
    {
        return invalid("a GPT plan needs an EFI system partition");
    }
    let mut fixed_total: u64 = 0;
    let mut rest_count = 0;
    for part in plan {
        if part.preserve && part.format {
            return invalid(format!(
                "partition '{}' is marked both preserve and format",
                part.label
            ));
        }
        match part.size_mib {
            Some(size) => fixed_total = fixed_total.saturating_add(size),
            None => rest_count += 1,
        }
    }
    if rest_count > 1 {
        return invalid("only one partition may take the remaining space");
    }
    if fixed_total > disk_size_mib {
        return invalid("planned partitions exceed the disk size");
    }
    if let Some(size) = windows[0].size_mib {
        if size < MIN_WINDOWS_SIZE_MIB {
            return invalid("Windows partition is smaller than 20 GiB");
        }
    } else if disk_size_mib - fixed_total < MIN_WINDOWS_SIZE_MIB {
        return invalid("not enough space left for Windows");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn existing() -> Vec<ExistingPartition> {
        vec![
            ExistingPartition {
                index: 1,
                size_mib: 300,
                label: "EFI".into(),
                file_system: "FAT32".into(),
                top_level_folders: vec!["EFI".into()],
            },
            ExistingPartition {
                index: 2,
                size_mib: 120 * 1024,
                label: "Windows".into(),
                file_system: "NTFS".into(),
                top_level_folders: vec!["Windows".into(), "Users".into(), "Program Files".into()],
            },
            ExistingPartition {
                index: 3,
                size_mib: 200 * 1024,
                label: "Data".into(),
                file_system: "NTFS".into(),
                top_level_folders: vec!["Documents".into(), "Photos".into()],
            },
        ]
    }

    #[test]
    fn gpt_default_layout() {
        let plan = default_plan(DiskLayout::Gpt, 500 * 1024).unwrap();
        assert_eq!(plan[0].kind, PartitionKind::Efi);
        assert_eq!(plan[0].size_mib, Some(300));
        assert_eq!(plan[1].size_mib, Some(16));
        assert_eq!(plan[2].size_mib, None);
        assert_eq!(plan[3].size_mib, Some(1024));
    }

    #[test]
    fn mbr_default_layout() {
        let plan = default_plan(DiskLayout::Mbr, 256 * 1024).unwrap();
        assert_eq!(plan[0].kind, PartitionKind::SystemReserved);
        assert!(plan.iter().all(|p| p.kind != PartitionKind::Efi));
    }

    #[test]
    fn tiny_disk_is_rejected() {
        assert!(default_plan(DiskLayout::Gpt, 8 * 1024).is_err());
    }

    #[test]
    fn manual_plan_preserves_other_partitions() {
        let plan = manual_plan(&existing(), 2).unwrap();
        let data = plan.iter().find(|p| p.existing_index == Some(3)).unwrap();
        assert!(data.preserve && !data.format);
        let target = plan.iter().find(|p| p.existing_index == Some(2)).unwrap();
        assert_eq!(target.kind, PartitionKind::Windows);
        assert!(target.format && !target.preserve);
        validate_plan(DiskLayout::Gpt, 500 * 1024, &plan).unwrap();
    }

    #[test]
    fn manual_plan_rejects_small_or_missing_target() {
        assert!(manual_plan(&existing(), 1).is_err());
        assert!(manual_plan(&existing(), 9).is_err());
    }

    #[test]
    fn detects_previous_windows_partition() {
        let parts = existing();
        assert!(parts[1].looks_like_windows());
        assert!(!parts[2].looks_like_windows());
    }

    #[test]
    fn validate_rejects_preserve_and_format() {
        let mut plan = manual_plan(&existing(), 2).unwrap();
        plan[2].format = true;
        assert!(validate_plan(DiskLayout::Gpt, 500 * 1024, &plan).is_err());
    }
}
