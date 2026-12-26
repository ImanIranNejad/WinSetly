//! DiskPart script generation. Pure string building from a validated
//! plan, so the exact commands that would run on the target disk are
//! unit-tested and can be shown in Dry Run before anything is erased.

use crate::error::Result;
use crate::partition::{validate_plan, DiskLayout, PartitionKind, PlannedPartition};

/// Script for the automatic layout: wipes `disk_number` and creates the
/// planned partitions. Letters: S: EFI/system, W: Windows, R: recovery.
pub fn auto_layout_script(
    disk_number: u32,
    layout: DiskLayout,
    disk_size_mib: u64,
    plan: &[PlannedPartition],
) -> Result<String> {
    validate_plan(layout, disk_size_mib, plan)?;
    let mut out = format!("select disk {disk_number}\nclean\n");
    out.push_str(match layout {
        DiskLayout::Gpt => "convert gpt\n",
        DiskLayout::Mbr => "convert mbr\n",
    });
    // Recovery is created last from the space the Windows partition
    // leaves behind, so it is handled after the others.
    let recovery_mib = plan
        .iter()
        .find(|p| p.kind == PartitionKind::Recovery)
        .and_then(|p| p.size_mib);
    for part in plan {
        if part.kind == PartitionKind::Recovery {
            continue;
        }
        out.push_str(&create_line(part, recovery_mib));
        out.push_str(&format_line(part));
    }
    if let Some(size) = recovery_mib {
        out.push_str(&format!("create partition primary size={size}\n"));
        out.push_str("format quick fs=ntfs label=\"Recovery\"\n");
        out.push_str("assign letter=R\n");
        if layout == DiskLayout::Gpt {
            // Windows RE tools partition type GUID.
            out.push_str("set id=de94bba4-06d1-4d40-a16a-bfd50179d6ac\n");
            out.push_str("gpt attributes=0x8000000000000001\n");
        }
    }
    Ok(out)
}

fn create_line(part: &PlannedPartition, recovery_mib: Option<u64>) -> String {
    match part.kind {
        PartitionKind::Efi => format!(
            "create partition efi size={}\n",
            part.size_mib.unwrap_or(300)
        ),
        PartitionKind::Msr => format!(
            "create partition msr size={}\n",
            part.size_mib.unwrap_or(16)
        ),
        PartitionKind::Windows => match (part.size_mib, recovery_mib) {
            (Some(size), _) => format!("create partition primary size={size}\n"),
            // Leave room for the recovery partition created afterwards.
            (None, Some(recovery)) => {
                format!("create partition primary\nshrink desired={recovery}\n")
            }
            (None, None) => "create partition primary\n".to_string(),
        },
        _ => match part.size_mib {
            Some(size) => format!("create partition primary size={size}\n"),
            None => "create partition primary\n".to_string(),
        },
    }
}

fn format_line(part: &PlannedPartition) -> String {
    match part.kind {
        PartitionKind::Efi => {
            "format quick fs=fat32 label=\"System\"\nassign letter=S\n".to_string()
        }
        PartitionKind::Msr => String::new(),
        PartitionKind::SystemReserved => {
            "format quick fs=ntfs label=\"System Reserved\"\nassign letter=S\nactive\n".to_string()
        }
        PartitionKind::Windows => {
            "format quick fs=ntfs label=\"Windows\"\nassign letter=W\n".to_string()
        }
        _ => format!(
            "format quick fs=ntfs label=\"{}\"\n",
            part.label.replace('"', "")
        ),
    }
}

/// Script for manual mode: formats only the chosen existing partition
/// and assigns W:. Every other partition is left exactly as it is.
pub fn manual_target_script(
    disk_number: u32,
    layout: DiskLayout,
    disk_size_mib: u64,
    plan: &[PlannedPartition],
) -> Result<String> {
    validate_plan(layout, disk_size_mib, plan)?;
    let target = plan
        .iter()
        .find(|p| p.kind == PartitionKind::Windows)
        .expect("validate_plan guarantees one Windows partition");
    let index = target.existing_index.ok_or_else(|| {
        crate::Error::Validation("manual plan target has no existing partition index".into())
    })?;
    Ok(format!(
        "select disk {disk_number}\nselect partition {index}\nformat quick fs=ntfs label=\"Windows\"\nassign letter=W\n"
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::partition::{default_plan, manual_plan, ExistingPartition};

    #[test]
    fn gpt_script_wipes_and_creates_standard_layout() {
        let plan = default_plan(DiskLayout::Gpt, 500 * 1024).unwrap();
        let script = auto_layout_script(0, DiskLayout::Gpt, 500 * 1024, &plan).unwrap();
        assert!(script.starts_with("select disk 0\nclean\nconvert gpt\n"));
        assert!(script.contains("create partition efi size=300"));
        assert!(script.contains("create partition msr size=16"));
        assert!(script.contains("shrink desired=1024"));
        assert!(script.contains("assign letter=W"));
        assert!(script.contains("de94bba4-06d1-4d40-a16a-bfd50179d6ac"));
    }

    #[test]
    fn mbr_script_marks_system_active() {
        let plan = default_plan(DiskLayout::Mbr, 256 * 1024).unwrap();
        let script = auto_layout_script(1, DiskLayout::Mbr, 256 * 1024, &plan).unwrap();
        assert!(script.contains("convert mbr"));
        assert!(script.contains("active"));
        assert!(!script.contains("create partition efi"));
    }

    #[test]
    fn manual_script_touches_only_the_target() {
        let existing = vec![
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
                top_level_folders: vec!["Windows".into(), "Users".into()],
            },
            ExistingPartition {
                index: 3,
                size_mib: 200 * 1024,
                label: "Data".into(),
                file_system: "NTFS".into(),
                top_level_folders: vec!["Documents".into()],
            },
        ];
        let plan = manual_plan(&existing, 2).unwrap();
        let script = manual_target_script(0, DiskLayout::Gpt, 500 * 1024, &plan).unwrap();
        assert_eq!(
            script,
            "select disk 0\nselect partition 2\nformat quick fs=ntfs label=\"Windows\"\nassign letter=W\n"
        );
        assert!(!script.contains("clean"));
    }

    #[test]
    fn invalid_plan_produces_no_script() {
        let plan = default_plan(DiskLayout::Gpt, 500 * 1024).unwrap();
        // Disk far smaller than the plan: must refuse.
        assert!(auto_layout_script(0, DiskLayout::Gpt, 1024, &plan).is_err());
    }
}
