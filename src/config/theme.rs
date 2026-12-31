//! Nyverune TrueColor palette and `[appearance]` configuration.

use nyrui::prelude::{SemanticPalette, Theme};
use nyrui::ratatui::style::Color;
use serde::{Deserialize, Deserializer, Serialize, Serializer};

fn deserialize_hex_color<'de, D>(deserializer: D) -> Result<Color, D::Error>
where
    D: Deserializer<'de>,
{
    let s = String::deserialize(deserializer)?;
    nyrui::core::theme::parse_color(&s).map_err(serde::de::Error::custom)
}

fn serialize_hex_color<S>(color: &Color, serializer: S) -> Result<S::Ok, S::Error>
where
    S: Serializer,
{
    serializer.serialize_str(&nyrui::core::theme::format_color(*color))
}

const fn default_bg() -> Color {
    Color::Rgb(16, 13, 22) // #100D16
}
const fn default_fg() -> Color {
    Color::Rgb(246, 240, 252) // #F6F0FC
}
const fn default_accent() -> Color {
    Color::Rgb(168, 85, 247) // #A855F7
}
const fn default_secondary() -> Color {
    Color::Rgb(255, 92, 184) // #FF5CB8
}
const fn default_muted() -> Color {
    Color::Rgb(139, 130, 151) // #8B8297
}
const fn default_selection() -> Color {
    Color::Rgb(76, 50, 104) // #4C3268
}
const fn default_error() -> Color {
    Color::Rgb(255, 92, 114) // #FF5C72
}
const fn default_warning() -> Color {
    Color::Rgb(255, 195, 107) // #FFC36B
}
const fn default_success() -> Color {
    Color::Rgb(117, 214, 163) // #75D6A3
}
const fn default_info() -> Color {
    Color::Rgb(114, 183, 255) // #72B7FF
}

/// Customizable Nyverune TrueColor palette stored under `[theme]`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ThemePalette {
    /// Canvas background color (`#100D16`).
    #[serde(
        default = "default_bg",
        deserialize_with = "deserialize_hex_color",
        serialize_with = "serialize_hex_color"
    )]
    pub bg: Color,
    /// Primary foreground color (`#F6F0FC`).
    #[serde(
        default = "default_fg",
        deserialize_with = "deserialize_hex_color",
        serialize_with = "serialize_hex_color"
    )]
    pub fg: Color,
    /// Signature Neon Violet accent (`#A855F7`).
    #[serde(
        default = "default_accent",
        deserialize_with = "deserialize_hex_color",
        serialize_with = "serialize_hex_color"
    )]
    pub accent: Color,
    /// Dream Pink highlight (`#FF5CB8`).
    #[serde(
        default = "default_secondary",
        deserialize_with = "deserialize_hex_color",
        serialize_with = "serialize_hex_color"
    )]
    pub secondary: Color,
    /// Muted metadata text (`#8B8297`).
    #[serde(
        default = "default_muted",
        deserialize_with = "deserialize_hex_color",
        serialize_with = "serialize_hex_color"
    )]
    pub muted: Color,
    /// Row selection highlight (`#4C3268`).
    #[serde(
        default = "default_selection",
        deserialize_with = "deserialize_hex_color",
        serialize_with = "serialize_hex_color"
    )]
    pub selection: Color,
    /// Critical / error semantic color (`#FF5C72`).
    #[serde(
        default = "default_error",
        deserialize_with = "deserialize_hex_color",
        serialize_with = "serialize_hex_color"
    )]
    pub error: Color,
    /// Warning semantic color (`#FFC36B`).
    #[serde(
        default = "default_warning",
        deserialize_with = "deserialize_hex_color",
        serialize_with = "serialize_hex_color"
    )]
    pub warning: Color,
    /// Success semantic color (`#75D6A3`).
    #[serde(
        default = "default_success",
        deserialize_with = "deserialize_hex_color",
        serialize_with = "serialize_hex_color"
    )]
    pub success: Color,
    /// Informational semantic color (`#72B7FF`).
    #[serde(
        default = "default_info",
        deserialize_with = "deserialize_hex_color",
        serialize_with = "serialize_hex_color"
    )]
    pub info: Color,
}

impl Default for ThemePalette {
    fn default() -> Self {
        Self {
            bg: default_bg(),
            fg: default_fg(),
            accent: default_accent(),
            secondary: default_secondary(),
            muted: default_muted(),
            selection: default_selection(),
            error: default_error(),
            warning: default_warning(),
            success: default_success(),
            info: default_info(),
        }
    }
}

impl ThemePalette {
    /// Returns `true` if all colors match the canonical Nyverune defaults.
    #[must_use]
    pub fn is_default(&self) -> bool {
        *self == Self::default()
    }

    /// Converts this Nyverune palette into a reactive [`Theme`].
    #[must_use]
    pub fn to_nyrui_theme(&self) -> Theme {
        let mut palette = SemanticPalette::dark();
        palette.bg_primary = self.bg;
        palette.bg_surface = Color::Rgb(24, 18, 36);
        palette.bg_elevated = Color::Rgb(33, 24, 43);
        palette.fg_primary = self.fg;
        palette.fg_muted = self.muted;
        palette.accent = self.accent;
        palette.selection = self.selection;
        palette.border = Color::Rgb(46, 34, 66);
        palette.border_focused = self.accent;
        palette.success = self.success;
        palette.warning = self.warning;
        palette.danger = self.error;
        palette.info = self.info;
        Theme::from_palette(palette)
    }
}

/// Appearance settings under `[appearance]`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AppearanceConfig {
    /// Active theme preset (`"nyverune"` or `"light"`).
    #[serde(default = "default_theme_name")]
    pub theme: String,
}

fn default_theme_name() -> String {
    String::from("nyverune")
}

impl Default for AppearanceConfig {
    fn default() -> Self {
        Self {
            theme: default_theme_name(),
        }
    }
}

impl AppearanceConfig {
    /// Returns `true` when configured for light mode.
    #[must_use]
    pub fn is_light(&self) -> bool {
        self.theme.trim().eq_ignore_ascii_case("light")
    }
}
