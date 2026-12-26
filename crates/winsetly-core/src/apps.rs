//! The post-install app catalog. Operators tick apps in the wizard (the
//! selection model, not the look, follows tools like WinUtil); installers
//! come from the server or the offline USB and run silently after setup.
//! A failed app never stops the deployment: it is reported at the end.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AppDef {
    pub id: &'static str,
    pub name: &'static str,
    pub category: &'static str,
    pub default_selected: bool,
    /// Silent-install arguments for the common installer type, when known.
    pub silent_args: &'static str,
}

const CATALOG: &[AppDef] = &[
    AppDef {
        id: "chrome",
        name: "Google Chrome",
        category: "Browsers",
        default_selected: true,
        silent_args: "/silent /install",
    },
    AppDef {
        id: "firefox-esr",
        name: "Firefox ESR",
        category: "Browsers",
        default_selected: true,
        silent_args: "-ms",
    },
    AppDef {
        id: "vlc",
        name: "VLC media player",
        category: "Media",
        default_selected: true,
        silent_args: "/S",
    },
    AppDef {
        id: "mpc-hc",
        name: "MPC-HC",
        category: "Media",
        default_selected: true,
        silent_args: "/VERYSILENT /NORESTART",
    },
    AppDef {
        id: "office-2024",
        name: "Microsoft Office 2024",
        category: "Office",
        default_selected: true,
        silent_args: "",
    },
    AppDef {
        id: "winrar",
        name: "WinRAR",
        category: "Utilities",
        default_selected: true,
        silent_args: "/S",
    },
    AppDef {
        id: "vc-redist",
        name: "Visual C++ Redistributables",
        category: "Runtimes",
        default_selected: true,
        silent_args: "/install /quiet /norestart",
    },
    AppDef {
        id: "directx",
        name: "DirectX End-User Runtime",
        category: "Runtimes",
        default_selected: true,
        silent_args: "/silent",
    },
];

pub fn catalog() -> &'static [AppDef] {
    CATALOG
}

pub fn find(id: &str) -> Option<&'static AppDef> {
    CATALOG.iter().find(|app| app.id == id)
}

pub fn default_app_ids() -> Vec<String> {
    CATALOG
        .iter()
        .filter(|app| app.default_selected)
        .map(|app| app.id.to_string())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalog_ids_are_unique() {
        let mut ids: Vec<_> = catalog().iter().map(|a| a.id).collect();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), catalog().len());
    }

    #[test]
    fn defaults_cover_the_standard_set() {
        let defaults = default_app_ids();
        for id in [
            "chrome",
            "firefox-esr",
            "vlc",
            "mpc-hc",
            "office-2024",
            "winrar",
            "vc-redist",
            "directx",
        ] {
            assert!(defaults.iter().any(|d| d == id), "missing {id}");
        }
    }
}
