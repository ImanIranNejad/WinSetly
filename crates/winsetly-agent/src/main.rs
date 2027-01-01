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
use std::cell::Cell;
use std::rc::Rc;
use winsetly_core::apps;
use winsetly_core::partition::{default_plan, DiskLayout};
use winsetly_core::state::DeploymentState;
use winsetly_core::theme::{theme_by_id, THEMES};

/// Operator appearance choices. Persisted next to the binary (on the
/// server share / USB export), never with any password.
#[derive(Clone)]
struct Appearance {
    theme_id: String,
    dark: bool,
    persian: bool,
}

impl Default for Appearance {
    fn default() -> Self {
        Appearance {
            theme_id: THEMES[0].id.to_string(),
            dark: true,
            persian: false,
        }
    }
}

fn settings_path() -> std::path::PathBuf {
    if let Ok(path) = std::env::var("WINSETLY_SETTINGS") {
        return path.into();
    }
    std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(|dir| dir.join("winsetly-settings.txt")))
        .unwrap_or_else(|| "winsetly-settings.txt".into())
}

fn load_appearance() -> Appearance {
    let mut appearance = Appearance::default();
    if let Ok(text) = std::fs::read_to_string(settings_path()) {
        for line in text.lines() {
            if let Some((key, value)) = line.split_once('=') {
                match key.trim() {
                    "theme" => appearance.theme_id = value.trim().to_string(),
                    "dark" => appearance.dark = value.trim() != "false",
                    "persian" => appearance.persian = value.trim() == "true",
                    _ => {}
                }
            }
        }
    }
    // Environment overrides (support / screenshots).
    if let Ok(theme) = std::env::var("WINSETLY_THEME") {
        appearance.theme_id = theme;
    }
    if let Ok(dark) = std::env::var("WINSETLY_DARK") {
        appearance.dark = dark != "0" && dark != "false";
    }
    appearance
}

fn save_appearance(appearance: &Appearance) {
    let text = format!(
        "theme={}\ndark={}\npersian={}\n",
        appearance.theme_id, appearance.dark, appearance.persian
    );
    let _ = std::fs::write(settings_path(), text);
}

fn color(rgb: u32) -> slint::Color {
    slint::Color::from_rgb_u8((rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8)
}

/// Push the chosen palette into the Slint Theme global and refresh the
/// theme cards (previews always show each theme in the current mode).
fn apply_appearance(ui: &MainWindow, appearance: &Appearance) {
    let palette = theme_by_id(&appearance.theme_id).palette(appearance.dark);
    let theme = ui.global::<Theme>();
    theme.set_bg(color(palette.bg));
    theme.set_panel(color(palette.panel));
    theme.set_panel_2(color(palette.panel_2));
    theme.set_border_color(color(palette.border));
    theme.set_text_color(color(palette.text));
    theme.set_muted(color(palette.muted));
    theme.set_accent(color(palette.accent));
    theme.set_on_accent(color(palette.on_accent));
    theme.set_success(color(palette.success));
    theme.set_warning(color(palette.warning));
    theme.set_error(color(palette.error));
    ui.set_dark(appearance.dark);
    ui.set_persian(appearance.persian);
    ui.set_themes(ModelRc::new(VecModel::from(
        THEMES
            .iter()
            .map(|t| {
                let p = t.palette(appearance.dark);
                ThemeInfo {
                    name: if appearance.persian {
                        t.name_fa
                    } else {
                        t.name_en
                    }
                    .into(),
                    bg: color(p.bg),
                    panel: color(p.panel_2),
                    accent: color(p.accent),
                    text_color: color(p.text),
                    selected: t.id == appearance.theme_id,
                }
            })
            .collect::<Vec<_>>(),
    )));
}

slint::include_modules!();

fn main() -> Result<(), slint::PlatformError> {
    // Sanity: the standard GPT layout the wizard will offer.
    let _plan = default_plan(DiskLayout::Gpt, 500 * 1024).expect("standard layout fits");
    let _state = DeploymentState::Idle;

    let ui = MainWindow::new()?;
    let appearance = Rc::new(std::cell::RefCell::new(load_appearance()));
    apply_appearance(&ui, &appearance.borrow());
    let return_step = Rc::new(Cell::new(0));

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
    let state = appearance.clone();
    ui.on_toggle_theme(move || {
        if let Some(ui) = weak.upgrade() {
            let mut appearance = state.borrow_mut();
            appearance.dark = !appearance.dark;
            apply_appearance(&ui, &appearance);
            save_appearance(&appearance);
        }
    });
    let weak = ui.as_weak();
    let state = appearance.clone();
    ui.on_toggle_language(move || {
        if let Some(ui) = weak.upgrade() {
            let mut appearance = state.borrow_mut();
            appearance.persian = !appearance.persian;
            apply_appearance(&ui, &appearance);
            save_appearance(&appearance);
        }
    });
    let weak = ui.as_weak();
    let state = appearance.clone();
    ui.on_select_theme(move |index| {
        if let (Some(ui), Some(theme)) = (weak.upgrade(), THEMES.get(index as usize)) {
            let mut appearance = state.borrow_mut();
            appearance.theme_id = theme.id.to_string();
            apply_appearance(&ui, &appearance);
            save_appearance(&appearance);
        }
    });
    let weak = ui.as_weak();
    let back_to = return_step.clone();
    ui.on_open_appearance(move || {
        if let Some(ui) = weak.upgrade() {
            if ui.get_step() != 6 {
                back_to.set(ui.get_step());
            }
            ui.set_step(6);
        }
    });
    let weak = ui.as_weak();
    let back_to = return_step.clone();
    ui.on_close_appearance(move || {
        if let Some(ui) = weak.upgrade() {
            ui.set_step(back_to.get());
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
        .clamp(0, 6);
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
