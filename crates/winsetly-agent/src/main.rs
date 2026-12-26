//! WinSetly agent: the WinPE installer UI.
//!
//! Wizard shell with all steps (Windows, Disk, User, Apps, Review,
//! Progress), wired to domain types from `winsetly-core`. Real WinPE
//! disk enumeration and the execution engine land in the next milestone;
//! the data below is sample data behind the same shapes the platform
//! provider will fill.
//!
//! Build for WinPE (Windows target, software renderer, single binary):
//!   cargo build -p winsetly-agent --release --target x86_64-pc-windows-msvc

mod platform;

use slint::{ModelRc, VecModel};
use winsetly_core::apps;
use winsetly_core::partition::{default_plan, DiskLayout};
use winsetly_core::state::DeploymentState;

slint::include_modules!();

fn main() -> Result<(), slint::PlatformError> {
    // Sanity: the standard GPT layout the wizard will offer.
    let _plan = default_plan(DiskLayout::Gpt, 500 * 1024).expect("standard layout fits");
    let _state = DeploymentState::Idle;

    let ui = MainWindow::new()?;

    // Real enumeration on Windows/WinPE, sample data elsewhere.
    // USB/external disks are hidden from the target list.
    let disks = platform::enumerate_disks().unwrap_or_default();
    let targets = winsetly_core::disk::install_targets(&disks);
    ui.set_disks(ModelRc::new(VecModel::from(
        targets
            .iter()
            .enumerate()
            .map(|(i, disk)| DiskInfo {
                model: disk.model.clone().into(),
                detail: format!("{:?} · Disk {}", disk.bus, disk.number).into(),
                size: format!("{:.1} GB", disk.size_mib as f64 / 1024.0).into(),
                used: if disk.previous_windows_partition().is_some() {
                    "Previous Windows found".into()
                } else {
                    "No previous Windows".into()
                },
                selected: i == 0,
            })
            .collect::<Vec<_>>(),
    )));
    ui.set_folders(ModelRc::new(VecModel::from(vec![
        FolderInfo {
            name: "Windows".into(),
            kind: "File folder".into(),
        },
        FolderInfo {
            name: "Users".into(),
            kind: "File folder".into(),
        },
        FolderInfo {
            name: "Program Files".into(),
            kind: "File folder".into(),
        },
    ])));

    let weak = ui.as_weak();
    ui.on_toggle_theme(move || {
        if let Some(ui) = weak.upgrade() {
            ui.set_dark(!ui.get_dark());
        }
    });
    let weak = ui.as_weak();
    ui.on_toggle_language(move || {
        if let Some(ui) = weak.upgrade() {
            ui.set_persian(!ui.get_persian());
        }
    });
    ui.set_windows_options(ModelRc::new(VecModel::from(vec![
        OptionInfo {
            title: "Windows 11 Pro".into(),
            detail: "Edition Pro · English (en-US) · 6.4 GB".into(),
            selected: true,
        },
        OptionInfo {
            title: "Windows 10 Pro".into(),
            detail: "Edition Pro · English (en-US) · 5.8 GB".into(),
            selected: false,
        },
        OptionInfo {
            title: "Windows 7 Ultimate".into(),
            detail: "Edition Ultimate · English (en-US) · 4.2 GB".into(),
            selected: false,
        },
    ])));
    ui.set_apps(ModelRc::new(VecModel::from(
        apps::catalog()
            .iter()
            .map(|app| AppInfo {
                name: app.name.into(),
                detail: app.category.into(),
                checked: app.default_selected,
            })
            .collect::<Vec<_>>(),
    )));
    ui.set_checks(ModelRc::new(VecModel::from(vec![
        CheckInfo {
            label: "Network connection".into(),
            detail: "Server reachable".into(),
            ok: true,
        },
        CheckInfo {
            label: "Target disk".into(),
            detail: "Samsung 970 EVO Plus".into(),
            ok: true,
        },
        CheckInfo {
            label: "Image verified".into(),
            detail: "Checksum OK".into(),
            ok: true,
        },
        CheckInfo {
            label: "Drivers found".into(),
            detail: "Matched for this hardware".into(),
            ok: true,
        },
    ])));
    // WINSETLY_START_STEP lets support and screenshots open a given page.
    let start_step = std::env::var("WINSETLY_START_STEP")
        .ok()
        .and_then(|value| value.parse::<i32>().ok())
        .unwrap_or(0)
        .clamp(0, 5);
    ui.set_step(start_step);
    if start_step == 5 {
        ui.set_progress_percent(42);
        ui.set_progress_label("Applying Windows image".into());
    }

    ui.on_select_disk(|index| {
        // TODO(next milestone): re-read partitions/folders for this disk.
        println!("disk selected: {index}");
    });
    ui.on_select_windows(|index| println!("windows selected: {index}"));
    ui.on_toggle_app(|index| println!("app toggled: {index}"));
    let weak = ui.as_weak();
    ui.on_back(move || {
        if let Some(ui) = weak.upgrade() {
            ui.set_step((ui.get_step() - 1).max(0));
        }
    });
    let weak = ui.as_weak();
    ui.on_continue(move || {
        if let Some(ui) = weak.upgrade() {
            ui.set_step((ui.get_step() + 1).min(5));
        }
    });

    ui.run()
}
