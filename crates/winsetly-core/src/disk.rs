//! Disk and partition information as read from the target machine.
//! The agent fills these from the platform; the wizard and the plan
//! builder only ever see this model, which keeps them testable.

use serde::{Deserialize, Serialize};

use crate::partition::ExistingPartition;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BusType {
    Nvme,
    Sata,
    Sas,
    Usb,
    SdCard,
    Virtual,
    Unknown,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DiskInfo {
    /// OS disk number at enumeration time. Display only: numbers can
    /// change between boots, so identity is model + serial.
    pub number: u32,
    pub model: String,
    pub serial: String,
    pub size_mib: u64,
    pub bus: BusType,
    pub removable: bool,
    pub partitions: Vec<ExistingPartition>,
}

impl DiskInfo {
    /// USB and other removable disks are hidden from the target list by
    /// default, so the boot stick can never be picked by mistake.
    pub fn is_install_target(&self) -> bool {
        !self.removable && !matches!(self.bus, BusType::Usb | BusType::SdCard)
    }

    pub fn previous_windows_partition(&self) -> Option<&ExistingPartition> {
        self.partitions.iter().find(|p| p.looks_like_windows())
    }
}

/// Disks the operator may install onto, in enumeration order.
pub fn install_targets(disks: &[DiskInfo]) -> Vec<&DiskInfo> {
    disks.iter().filter(|d| d.is_install_target()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn disk(number: u32, bus: BusType, removable: bool) -> DiskInfo {
        DiskInfo {
            number,
            model: "Disk".into(),
            serial: format!("S{number}"),
            size_mib: 500 * 1024,
            bus,
            removable,
            partitions: vec![ExistingPartition {
                index: 1,
                size_mib: 500 * 1024,
                label: "Windows".into(),
                file_system: "NTFS".into(),
                top_level_folders: vec!["Windows".into(), "Users".into()],
            }],
        }
    }

    #[test]
    fn usb_and_removable_disks_are_hidden() {
        let disks = vec![
            disk(0, BusType::Nvme, false),
            disk(1, BusType::Usb, true),
            disk(2, BusType::Sata, true),
            disk(3, BusType::Sata, false),
        ];
        let targets: Vec<u32> = install_targets(&disks).iter().map(|d| d.number).collect();
        assert_eq!(targets, vec![0, 3]);
    }

    #[test]
    fn finds_previous_windows_partition() {
        let d = disk(0, BusType::Nvme, false);
        assert_eq!(d.previous_windows_partition().unwrap().index, 1);
    }
}
