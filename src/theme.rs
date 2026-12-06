//! The Vim++ palette: Nordic polar night, snow storm, frost and aurora.
//!
//! Everything the UI paints comes from this struct, so a theme override in
//! `~/.vimplus/config.toml` can change the whole editor without touching UI code.

use ratatui::style::Color;
use std::collections::HashMap;

// Core surfaces.
pub const BG: Color = Color::Rgb(46, 52, 64);
pub const BG_ALT: Color = Color::Rgb(59, 66, 82);
pub const PANEL: Color = Color::Rgb(59, 66, 82);
pub const PANEL_ALT: Color = Color::Rgb(67, 76, 94);
pub const BORDER: Color = Color::Rgb(76, 86, 106);
pub const BORDER_SOFT: Color = Color::Rgb(67, 76, 94);

// Text.
pub const TEXT: Color = Color::Rgb(216, 222, 233);
pub const TEXT_DIM: Color = Color::Rgb(229, 233, 240);
pub const MUTED: Color = Color::Rgb(129, 141, 162);

// Brand.
pub const ACCENT: Color = Color::Rgb(163, 190, 140);
pub const ACCENT_DIM: Color = Color::Rgb(126, 158, 110);
pub const ACCENT_INK: Color = Color::Rgb(46, 52, 64);
pub const MINT: Color = Color::Rgb(136, 192, 208);

// Semantic.
pub const RED: Color = Color::Rgb(191, 97, 106);
pub const ORANGE: Color = Color::Rgb(208, 135, 112);
pub const YELLOW: Color = Color::Rgb(235, 203, 139);
pub const BLUE: Color = Color::Rgb(94, 129, 172);
pub const CYAN: Color = Color::Rgb(136, 192, 208);
pub const PURPLE: Color = Color::Rgb(180, 142, 173);

#[derive(Debug, Clone)]
pub struct Theme {
    pub bg: Color,
    pub bg_alt: Color,
    pub panel: Color,
    pub panel_alt: Color,
    pub border: Color,
    pub border_soft: Color,

    pub text: Color,
    pub text_dim: Color,
    pub muted: Color,

    pub accent: Color,
    pub accent_dim: Color,
    pub accent_ink: Color,
    pub mint: Color,

    pub red: Color,
    pub orange: Color,
    pub yellow: Color,
    pub blue: Color,
    pub cyan: Color,
    pub purple: Color,

    pub cursor_line: Color,
    pub selection: Color,
    pub search: Color,
    pub status_bg: Color,
    pub completion_bg: Color,
}

impl Default for Theme {
    fn default() -> Self {
        Self {
            bg: BG,
            bg_alt: BG_ALT,
            panel: PANEL,
            panel_alt: PANEL_ALT,
            border: BORDER,
            border_soft: BORDER_SOFT,
            text: TEXT,
            text_dim: TEXT_DIM,
            muted: MUTED,
            accent: ACCENT,
            accent_dim: ACCENT_DIM,
            accent_ink: ACCENT_INK,
            mint: MINT,
            red: RED,
            orange: ORANGE,
            yellow: YELLOW,
            blue: BLUE,
            cyan: CYAN,
            purple: PURPLE,
            cursor_line: Color::Rgb(59, 66, 82),
            selection: Color::Rgb(67, 76, 94),
            search: Color::Rgb(78, 92, 76),
            status_bg: Color::Rgb(59, 66, 82),
            completion_bg: Color::Rgb(67, 76, 94),
        }
    }
}

impl Theme {
    pub const NAMES: [&'static str; 7] = [
        "nordic", "tokyonight", "catppuccin", "gruvbox", "one-dark", "dracula", "solarized",
    ];

    pub fn named(name: &str) -> Self {
        let mut t = Self::default();
        let colors: &[(&str, &str)] = match name.to_ascii_lowercase().as_str() {
            "tokyonight" | "tokyo-night" => &[("bg","#1a1b26"),("bg_alt","#24283b"),("panel","#24283b"),("panel_alt","#292e42"),("border","#414868"),("text","#c0caf5"),("text_dim","#a9b1d6"),("muted","#565f89"),("accent","#7aa2f7"),("accent_dim","#3d59a1"),("mint","#9ece6a"),("red","#f7768e"),("orange","#ff9e64"),("yellow","#e0af68"),("blue","#7aa2f7"),("cyan","#7dcfff"),("purple","#bb9af7"),("cursor_line","#24283b"),("selection","#292e42"),("search","#3d4059"),("status_bg","#24283b"),("completion_bg","#292e42")],
            "catppuccin" | "catppuccin-mocha" => &[("bg","#1e1e2e"),("bg_alt","#313244"),("panel","#313244"),("panel_alt","#45475a"),("border","#585b70"),("text","#cdd6f4"),("text_dim","#bac2de"),("muted","#7f849c"),("accent","#cba6f7"),("accent_dim","#b4befe"),("mint","#a6e3a1"),("red","#f38ba8"),("orange","#fab387"),("yellow","#f9e2af"),("blue","#89b4fa"),("cyan","#94e2d5"),("purple","#cba6f7"),("cursor_line","#313244"),("selection","#45475a"),("search","#45475a"),("status_bg","#313244"),("completion_bg","#45475a")],
            "gruvbox" => &[("bg","#282828"),("bg_alt","#3c3836"),("panel","#3c3836"),("panel_alt","#504945"),("border","#665c54"),("text","#ebdbb2"),("text_dim","#d5c4a1"),("muted","#928374"),("accent","#b8bb26"),("accent_dim","#98971a"),("mint","#8ec07c"),("red","#fb4934"),("orange","#fe8019"),("yellow","#fabd2f"),("blue","#83a598"),("cyan","#8ec07c"),("purple","#d3869b"),("cursor_line","#3c3836"),("selection","#504945"),("search","#504945"),("status_bg","#3c3836"),("completion_bg","#504945")],
            "one-dark" | "onedark" => &[("bg","#282c34"),("bg_alt","#21252b"),("panel","#21252b"),("panel_alt","#2c313a"),("border","#3e4451"),("text","#abb2bf"),("text_dim","#9da5b4"),("muted","#5c6370"),("accent","#61afef"),("accent_dim","#528bff"),("mint","#98c379"),("red","#e06c75"),("orange","#d19a66"),("yellow","#e5c07b"),("blue","#61afef"),("cyan","#56b6c2"),("purple","#c678dd"),("cursor_line","#2c313a"),("selection","#3e4451"),("search","#3e4451"),("status_bg","#21252b"),("completion_bg","#2c313a")],
            "dracula" => &[("bg","#282A36"),("bg_alt","#21222C"),("panel","#343746"),("panel_alt","#44475A"),("border","#6272A4"),("border_soft","#44475A"),("text","#F8F8F2"),("text_dim","#F8F8F2"),("muted","#6272A4"),("accent","#BD93F9"),("accent_dim","#FF79C6"),("accent_ink","#282A36"),("mint","#50FA7B"),("red","#FF5555"),("orange","#FFB86C"),("yellow","#F1FA8C"),("blue","#BD93F9"),("cyan","#8BE9FD"),("purple","#BD93F9"),("cursor_line","#343746"),("selection","#44475A"),("search","#44475A"),("status_bg","#21222C"),("completion_bg","#343746")],
            "solarized" | "solarized-dark" => &[("bg","#002B36"),("bg_alt","#073642"),("panel","#073642"),("panel_alt","#09404D"),("border","#586E75"),("border_soft","#09404D"),("text","#839496"),("text_dim","#93A1A1"),("muted","#586E75"),("accent","#268BD2"),("accent_dim","#2AA198"),("accent_ink","#002B36"),("mint","#859900"),("red","#DC322F"),("orange","#CB4B16"),("yellow","#B58900"),("blue","#268BD2"),("cyan","#2AA198"),("purple","#6C71C4"),("cursor_line","#073642"),("selection","#09404D"),("search","#09404D"),("status_bg","#073642"),("completion_bg","#09404D")],
            _ => return t,
        };
        let map = colors.iter().map(|(k,v)| ((*k).to_string(),(*v).to_string())).collect();
        t.apply_overrides(&map);
        t
    }

    /// Apply `key = "#rrggbb"` overrides from the config file.
    pub fn apply_overrides(&mut self, values: &HashMap<String, String>) {
        for (key, value) in values {
            let color = match parse_hex_color(value) {
                Some(color) => color,
                None => continue,
            };
            match key.as_str() {
                "bg" => self.bg = color,
                "bg_alt" => self.bg_alt = color,
                "panel" => self.panel = color,
                "panel_alt" => self.panel_alt = color,
                "border" => self.border = color,
                "border_soft" => self.border_soft = color,
                "text" => self.text = color,
                "text_dim" => self.text_dim = color,
                "muted" => self.muted = color,
                "accent" => self.accent = color,
                "accent_dim" => self.accent_dim = color,
                "accent_ink" => self.accent_ink = color,
                "mint" => self.mint = color,
                "red" => self.red = color,
                "orange" => self.orange = color,
                "yellow" => self.yellow = color,
                "blue" => self.blue = color,
                "cyan" => self.cyan = color,
                "purple" => self.purple = color,
                "cursor_line" => self.cursor_line = color,
                "selection" => self.selection = color,
                "search" => self.search = color,
                "status_bg" => self.status_bg = color,
                "completion_bg" => self.completion_bg = color,
                _ => {}
            }
        }
    }
}

/// Parse `#rrggbb` or `rrggbb` (and the short `#rgb` form) into a terminal RGB.
pub fn parse_hex_color(value: &str) -> Option<Color> {
    let hex = value.trim().trim_start_matches('#');
    let (r, g, b) = match hex.len() {
        3 => {
            let r = u8::from_str_radix(&hex[0..1], 16).ok()?;
            let g = u8::from_str_radix(&hex[1..2], 16).ok()?;
            let b = u8::from_str_radix(&hex[2..3], 16).ok()?;
            (r * 17, g * 17, b * 17)
        }
        6 => {
            let r = u8::from_str_radix(&hex[0..2], 16).ok()?;
            let g = u8::from_str_radix(&hex[2..4], 16).ok()?;
            let b = u8::from_str_radix(&hex[4..6], 16).ok()?;
            (r, g, b)
        }
        _ => return None,
    };
    Some(Color::Rgb(r, g, b))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_colors() {
        assert_eq!(parse_hex_color("#b6ff3b"), Some(Color::Rgb(182, 255, 59)));
        assert_eq!(parse_hex_color("0a1024"), Some(Color::Rgb(10, 16, 36)));
        assert_eq!(parse_hex_color("#fff"), Some(Color::Rgb(255, 255, 255)));
        assert_eq!(parse_hex_color("#xyzxyz"), None);
    }

    #[test]
    fn overrides_only_known_keys() {
        let mut theme = Theme::default();
        let values = HashMap::from([
            ("accent".to_string(), "#ff0000".to_string()),
            ("nonsense".to_string(), "#ffffff".to_string()),
        ]);
        theme.apply_overrides(&values);
        assert_eq!(theme.accent, Color::Rgb(255, 0, 0));
    }
}
