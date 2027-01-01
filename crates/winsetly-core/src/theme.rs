//! Shared design tokens for every WinSetly surface.
//!
//! Four themes, each with a dark and a light palette. The installer UI
//! (Slint) and the server Web UI (CSS variables) both read these values,
//! so a theme looks the same everywhere. Default: Graphite Amber, dark.

/// One palette: every surface role a screen may use.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Palette {
    pub bg: u32,
    pub panel: u32,
    pub panel_2: u32,
    pub border: u32,
    pub text: u32,
    pub muted: u32,
    pub accent: u32,
    pub on_accent: u32,
    pub success: u32,
    pub warning: u32,
    pub error: u32,
}

/// A named theme with both modes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Theme {
    pub id: &'static str,
    pub name_en: &'static str,
    pub name_fa: &'static str,
    pub dark: Palette,
    pub light: Palette,
}

impl Theme {
    pub fn palette(&self, dark: bool) -> Palette {
        if dark {
            self.dark
        } else {
            self.light
        }
    }
}

/// All themes, default first.
pub const THEMES: [Theme; 4] = [
    Theme {
        id: "graphite-amber",
        name_en: "Graphite Amber",
        name_fa: "گرافیت و کهربایی",
        dark: Palette {
            bg: 0x191a1e,
            panel: 0x202226,
            panel_2: 0x26282e,
            border: 0x33353d,
            text: 0xf2f0ea,
            muted: 0xa7a49b,
            accent: 0xe8a33d,
            on_accent: 0x221806,
            success: 0x4caf7d,
            warning: 0xe8a33d,
            error: 0xe06c60,
        },
        light: Palette {
            bg: 0xf4f2ec,
            panel: 0xffffff,
            panel_2: 0xf7f5ef,
            border: 0xddd8cc,
            text: 0x23211c,
            muted: 0x6d695e,
            accent: 0x9a6206,
            on_accent: 0xffffff,
            success: 0x1e7a4c,
            warning: 0x9a6206,
            error: 0xb3261e,
        },
    },
    Theme {
        id: "midnight-blue",
        name_en: "Midnight Blue",
        name_fa: "آبی نیمه‌شب",
        dark: Palette {
            bg: 0x0d1420,
            panel: 0x131e30,
            panel_2: 0x1a2942,
            border: 0x26395a,
            text: 0xe8eef7,
            muted: 0x9db0c9,
            accent: 0x4f9cf9,
            on_accent: 0x06182e,
            success: 0x4caf7d,
            warning: 0xe8a33d,
            error: 0xe06c60,
        },
        light: Palette {
            bg: 0xeef3fa,
            panel: 0xffffff,
            panel_2: 0xe3ecf7,
            border: 0xc3d3e8,
            text: 0x16263d,
            muted: 0x4d637f,
            accent: 0x1663c7,
            on_accent: 0xffffff,
            success: 0x1e7a4c,
            warning: 0x9a6206,
            error: 0xb3261e,
        },
    },
    Theme {
        id: "forest",
        name_en: "Forest",
        name_fa: "جنگلی",
        dark: Palette {
            bg: 0x101713,
            panel: 0x17211b,
            panel_2: 0x1f2d24,
            border: 0x2d4236,
            text: 0xe9f2ec,
            muted: 0xa3b8ab,
            accent: 0x4cc38a,
            on_accent: 0x0a2417,
            success: 0x4cc38a,
            warning: 0xe8a33d,
            error: 0xe06c60,
        },
        light: Palette {
            bg: 0xf0f5f1,
            panel: 0xffffff,
            panel_2: 0xe4efe7,
            border: 0xc9dccd,
            text: 0x1c2b21,
            muted: 0x52665a,
            accent: 0x177245,
            on_accent: 0xffffff,
            success: 0x177245,
            warning: 0x9a6206,
            error: 0xb3261e,
        },
    },
    Theme {
        id: "copper-plum",
        name_en: "Copper Plum",
        name_fa: "مسی و آلویی",
        dark: Palette {
            bg: 0x1c1418,
            panel: 0x261b21,
            panel_2: 0x31232b,
            border: 0x46333f,
            text: 0xf5ecef,
            muted: 0xbfa7b2,
            accent: 0xd97b4f,
            on_accent: 0x2a1408,
            success: 0x4caf7d,
            warning: 0xe8a33d,
            error: 0xe06c60,
        },
        light: Palette {
            bg: 0xfaf3f0,
            panel: 0xffffff,
            panel_2: 0xf6e8e2,
            border: 0xe6d2c9,
            text: 0x2e1d18,
            muted: 0x73584e,
            accent: 0xa34d1f,
            on_accent: 0xffffff,
            success: 0x1e7a4c,
            warning: 0x9a6206,
            error: 0xb3261e,
        },
    },
];

/// Look a theme up by id; unknown ids fall back to the default theme.
pub fn theme_by_id(id: &str) -> &'static Theme {
    THEMES.iter().find(|t| t.id == id).unwrap_or(&THEMES[0])
}

/// WCAG contrast ratio between two 0xRRGGBB colors.
pub fn contrast_ratio(a: u32, b: u32) -> f64 {
    fn luminance(rgb: u32) -> f64 {
        let channel = |shift: u32| {
            let c = ((rgb >> shift) & 0xff) as f64 / 255.0;
            if c <= 0.03928 {
                c / 12.92
            } else {
                ((c + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * channel(16) + 0.7152 * channel(8) + 0.0722 * channel(0)
    }
    let (hi, lo) = {
        let (x, y) = (luminance(a), luminance(b));
        if x >= y {
            (x, y)
        } else {
            (y, x)
        }
    };
    (hi + 0.05) / (lo + 0.05)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_theme_is_graphite_amber() {
        assert_eq!(THEMES[0].id, "graphite-amber");
        assert_eq!(theme_by_id("nope").id, "graphite-amber");
        assert_eq!(theme_by_id("forest").id, "forest");
    }

    #[test]
    fn every_palette_is_readable() {
        for theme in THEMES {
            for dark in [true, false] {
                let p = theme.palette(dark);
                // Body text on every surface: WCAG AA for normal text.
                for surface in [p.bg, p.panel, p.panel_2] {
                    assert!(
                        contrast_ratio(p.text, surface) >= 4.5,
                        "{} dark={dark} text contrast",
                        theme.id
                    );
                    assert!(
                        contrast_ratio(p.muted, surface) >= 3.0,
                        "{} dark={dark} muted contrast",
                        theme.id
                    );
                }
                // Accent carries labels and selection: readable both ways.
                assert!(
                    contrast_ratio(p.on_accent, p.accent) >= 3.0,
                    "{} dark={dark} on-accent contrast",
                    theme.id
                );
                assert!(
                    contrast_ratio(p.accent, p.panel) >= 3.0,
                    "{} dark={dark} accent contrast",
                    theme.id
                );
            }
        }
    }
}
