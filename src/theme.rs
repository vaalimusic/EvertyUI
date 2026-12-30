//! Shared Everty Light design tokens; widgets consume tokens, not ad-hoc sizes.

use crate::LogicalPx;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Color(pub [u8; 4]);

impl Color {
    pub const fn rgba(red: u8, green: u8, blue: u8, alpha: u8) -> Self {
        Self([red, green, blue, alpha])
    }

    /// Linear blend of the RGB channels towards `other` by `amount` (0..=1);
    /// alpha is kept. Used to derive hover/pressed shades from a base token.
    pub fn mix(self, other: Self, amount: f32) -> Self {
        let amount = amount.clamp(0.0, 1.0);
        let blend = |from: u8, to: u8| {
            (f32::from(from) + (f32::from(to) - f32::from(from)) * amount)
                .round()
                .clamp(0.0, 255.0) as u8
        };
        Self([
            blend(self.0[0], other.0[0]),
            blend(self.0[1], other.0[1]),
            blend(self.0[2], other.0[2]),
            self.0[3],
        ])
    }

    /// Same colour with its alpha scaled by `factor` (0..=1).
    pub fn with_opacity(self, factor: f32) -> Self {
        let mut color = self;
        color.0[3] = (f32::from(self.0[3]) * factor.clamp(0.0, 1.0)).round() as u8;
        color
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ThemeMetrics {
    pub font_xs: LogicalPx,
    pub font_sm: LogicalPx,
    pub font_md: LogicalPx,
    pub font_lg: LogicalPx,
    pub font_title: LogicalPx,
    pub line_height_sm: LogicalPx,
    pub line_height_md: LogicalPx,
    pub line_height_lg: LogicalPx,
    pub space_xs: LogicalPx,
    pub space_sm: LogicalPx,
    pub space_md: LogicalPx,
    pub space_lg: LogicalPx,
    pub control_height_sm: LogicalPx,
    pub control_height_md: LogicalPx,
    pub border_width: LogicalPx,
    pub radius_sm: LogicalPx,
    pub radius_md: LogicalPx,
    /// Cards and windows' inner panels.
    pub radius_lg: LogicalPx,
    pub focus_width: LogicalPx,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ThemeColors {
    pub window: Color,
    pub surface: Color,
    pub surface_hover: Color,
    pub surface_pressed: Color,
    pub border: Color,
    pub text_primary: Color,
    pub text_secondary: Color,
    pub text_disabled: Color,
    pub accent: Color,
    pub selection: Color,
    pub focus: Color,
    /// Status colours for notifications, indicators and destructive actions.
    pub success: Color,
    pub warning: Color,
    pub danger: Color,
    /// Dims whatever is behind a modal surface.
    pub scrim: Color,
    /// Foreground on `accent`/`danger` fills.
    pub text_on_accent: Color,
}

/// Semantic design tokens for the Everty Design System (Dark and Light themes).
/// All UI chrome, cards, overlays, and tabs derive colors from these tokens
/// rather than hardcoding HEX values per widget.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DesignTokens {
    pub background_base: Color,
    pub background_elevated: Color,
    pub title_bar: Color,
    pub surface: Color,
    pub surface_hover: Color,
    pub surface_pressed: Color,
    pub border_subtle: Color,
    pub border_strong: Color,
    pub text_primary: Color,
    pub text_secondary: Color,
    pub text_muted: Color,
    pub accent_primary: Color,
    pub accent_secondary: Color,
    pub accent_hover: Color,
    pub accent_deep: Color,
    pub success: Color,
    pub warning: Color,
    pub error: Color,
    pub text_on_accent: Color,
    pub scrim: Color,
    pub is_dark: bool,
}

impl DesignTokens {
    /// Everty Dark palette — deep graphite surfaces with crimson-rose accents.
    pub const DARK: Self = Self {
        background_base: Color::rgba(0x10, 0x11, 0x16, 255),
        background_elevated: Color::rgba(0x15, 0x16, 0x1D, 255),
        title_bar: Color::rgba(0x11, 0x12, 0x19, 255),
        surface: Color::rgba(0x19, 0x1A, 0x22, 255),
        surface_hover: Color::rgba(0x23, 0x24, 0x2D, 255),
        surface_pressed: Color::rgba(0x29, 0x2A, 0x34, 255),
        border_subtle: Color::rgba(0x29, 0x2A, 0x34, 255),
        border_strong: Color::rgba(0x3C, 0x3D, 0x48, 255),
        text_primary: Color::rgba(0xF2, 0xF2, 0xF5, 255),
        text_secondary: Color::rgba(0xA6, 0xA7, 0xB2, 255),
        text_muted: Color::rgba(0x77, 0x79, 0x85, 255),
        accent_primary: Color::rgba(0xFF, 0x42, 0x6D, 255),
        accent_secondary: Color::rgba(0xD5, 0x2C, 0x53, 255),
        accent_hover: Color::rgba(0xFF, 0x64, 0x86, 255),
        accent_deep: Color::rgba(0x74, 0x1B, 0x35, 255),
        success: Color::rgba(0x39, 0xD6, 0x6F, 255),
        warning: Color::rgba(0xE8, 0xB9, 0x4F, 255),
        error: Color::rgba(0xF0, 0x52, 0x65, 255),
        text_on_accent: Color::rgba(0xFF, 0xFF, 0xFF, 255),
        scrim: Color::rgba(0x08, 0x09, 0x0D, 178),
        is_dark: true,
    };

    /// Dedicated Everty Light palette (hand-tuned, never an algorithmic inversion of Dark).
    pub const LIGHT: Self = Self {
        background_base: Color::rgba(0xF4, 0xF5, 0xF8, 255),
        background_elevated: Color::rgba(0xFA, 0xFA, 0xFC, 255),
        title_bar: Color::rgba(0xEC, 0xEE, 0xF3, 255),
        surface: Color::rgba(0xFF, 0xFF, 0xFF, 255),
        surface_hover: Color::rgba(0xF2, 0xF3, 0xF7, 255),
        surface_pressed: Color::rgba(0xE6, 0xE8, 0xEF, 255),
        border_subtle: Color::rgba(0xDC, 0xDF, 0xE7, 255),
        border_strong: Color::rgba(0xC2, 0xC6, 0xD2, 255),
        text_primary: Color::rgba(0x18, 0x1A, 0x22, 255),
        text_secondary: Color::rgba(0x5B, 0x60, 0x70, 255),
        text_muted: Color::rgba(0x88, 0x8D, 0x9E, 255),
        accent_primary: Color::rgba(0xDF, 0x26, 0x50, 255),
        accent_secondary: Color::rgba(0xBD, 0x1C, 0x41, 255),
        accent_hover: Color::rgba(0xF0, 0x3B, 0x64, 255),
        accent_deep: Color::rgba(0xFC, 0xE5, 0xEB, 255),
        success: Color::rgba(0x15, 0x80, 0x3D, 255),
        warning: Color::rgba(0xB8, 0x78, 0x0C, 255),
        error: Color::rgba(0xC8, 0x28, 0x3C, 255),
        text_on_accent: Color::rgba(0xFF, 0xFF, 0xFF, 255),
        scrim: Color::rgba(0x12, 0x16, 0x22, 120),
        is_dark: false,
    };

    pub const fn for_dark(dark: bool) -> Self {
        if dark {
            Self::DARK
        } else {
            Self::LIGHT
        }
    }

    /// Convert to legacy `ThemeColors` so existing EvertyUI widgets work seamlessly.
    pub const fn to_theme_colors(self) -> ThemeColors {
        ThemeColors {
            window: self.background_base,
            surface: self.surface,
            surface_hover: self.surface_hover,
            surface_pressed: self.surface_pressed,
            border: self.border_subtle,
            text_primary: self.text_primary,
            text_secondary: self.text_secondary,
            text_disabled: self.text_muted,
            accent: self.accent_primary,
            selection: self.accent_deep,
            focus: self.accent_hover,
            success: self.success,
            warning: self.warning,
            danger: self.error,
            scrim: self.scrim,
            text_on_accent: self.text_on_accent,
        }
    }
}

/// Centralized typographic scale in logical pixels (dp).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TypographyScale {
    /// Hero card title (24–28 dp).
    pub hero_title: LogicalPx,
    /// Local device ID display (28–36 dp, tabular numerals).
    pub device_id: LogicalPx,
    /// Section headings (16–18 dp).
    pub section_heading: LogicalPx,
    /// Primary body copy (13–14 dp).
    pub body: LogicalPx,
    /// Workspace tab labels (12–14 dp).
    pub tab: LogicalPx,
    /// Captions, status metadata, tooltips (11–12 dp).
    pub caption: LogicalPx,
}

impl TypographyScale {
    pub const DEFAULT: Self = Self {
        hero_title: LogicalPx(26.0),
        device_id: LogicalPx(32.0),
        section_heading: LogicalPx(17.0),
        body: LogicalPx(13.5),
        tab: LogicalPx(13.0),
        caption: LogicalPx(11.5),
    };
}

/// Theme values are immutable and owned by the application/window tree.
/// Adding a future dark theme changes a token set, not widget code.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Theme {
    pub metrics: ThemeMetrics,
    pub colors: ThemeColors,
    pub disabled_opacity: f32,
}

impl Theme {
    pub const EVERTY_DARK: Self = Self {
        metrics: Self::EVERTY_LIGHT.metrics,
        colors: DesignTokens::DARK.to_theme_colors(),
        disabled_opacity: 0.55,
    };

    pub const fn design_tokens_dark() -> DesignTokens {
        DesignTokens::DARK
    }

    pub const fn design_tokens_light() -> DesignTokens {
        DesignTokens::LIGHT
    }

    pub const fn typography() -> TypographyScale {
        TypographyScale::DEFAULT
    }

    pub const EVERTY_LIGHT: Self = Self {
        metrics: ThemeMetrics {
            font_xs: LogicalPx(12.0),
            font_sm: LogicalPx(13.0),
            font_md: LogicalPx(14.0),
            font_lg: LogicalPx(16.0),
            font_title: LogicalPx(24.0),
            line_height_sm: LogicalPx(18.0),
            line_height_md: LogicalPx(20.0),
            line_height_lg: LogicalPx(24.0),
            space_xs: LogicalPx(4.0),
            space_sm: LogicalPx(8.0),
            space_md: LogicalPx(12.0),
            space_lg: LogicalPx(20.0),
            control_height_sm: LogicalPx(28.0),
            control_height_md: LogicalPx(36.0),
            border_width: LogicalPx(1.0),
            radius_sm: LogicalPx(8.0),
            radius_md: LogicalPx(10.0),
            radius_lg: LogicalPx(14.0),
            focus_width: LogicalPx(2.0),
        },
        colors: ThemeColors {
            window: Color::rgba(243, 243, 244, 255),
            surface: Color::rgba(255, 255, 255, 255),
            surface_hover: Color::rgba(244, 244, 246, 255),
            surface_pressed: Color::rgba(229, 231, 235, 255),
            border: Color::rgba(215, 215, 219, 255),
            text_primary: Color::rgba(31, 31, 33, 255),
            text_secondary: Color::rgba(114, 114, 123, 255),
            text_disabled: Color::rgba(159, 160, 167, 255),
            accent: Color::rgba(216, 59, 49, 255),
            selection: Color::rgba(255, 227, 224, 255),
            focus: Color::rgba(216, 59, 49, 255),
            success: Color::rgba(21, 128, 61, 255),
            warning: Color::rgba(184, 120, 12, 255),
            danger: Color::rgba(196, 44, 56, 255),
            scrim: Color::rgba(18, 26, 38, 140),
            text_on_accent: Color::rgba(255, 255, 255, 255),
        },
        disabled_opacity: 0.55,
    };

    pub const ATLET_LIGHT: Self = Self::EVERTY_LIGHT;

    pub const ATLET_DARK: Self = Self {
        metrics: Self::EVERTY_LIGHT.metrics,
        colors: ThemeColors {
            window: Color::rgba(32, 32, 37, 255),
            surface: Color::rgba(38, 38, 43, 255),
            surface_hover: Color::rgba(48, 48, 55, 255),
            surface_pressed: Color::rgba(56, 56, 64, 255),
            border: Color::rgba(59, 59, 66, 255),
            text_primary: Color::rgba(245, 245, 247, 255),
            text_secondary: Color::rgba(169, 169, 177, 255),
            text_disabled: Color::rgba(102, 102, 109, 255),
            accent: Color::rgba(216, 59, 49, 255),
            selection: Color::rgba(86, 41, 38, 255),
            focus: Color::rgba(255, 90, 79, 255),
            success: Color::rgba(34, 197, 94, 255),
            warning: Color::rgba(245, 158, 11, 255),
            danger: Color::rgba(239, 68, 68, 255),
            scrim: Color::rgba(0, 0, 0, 180),
            text_on_accent: Color::rgba(255, 255, 255, 255),
        },
        disabled_opacity: 0.55,
    };
}

impl Default for Theme {
    fn default() -> Self {
        Self::EVERTY_LIGHT
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn everty_light_has_positive_and_consistent_metrics() {
        let theme = std::hint::black_box(Theme::EVERTY_LIGHT);
        let metrics = theme.metrics;
        assert!(metrics.font_xs.0 > 0.0 && metrics.font_xs.0 < metrics.font_md.0);
        assert!(metrics.font_md.0 < metrics.font_lg.0 && metrics.font_lg.0 < metrics.font_title.0);
        assert!(metrics.line_height_md.0 >= metrics.font_md.0);
        assert!(metrics.control_height_md.0 >= metrics.line_height_md.0);
        assert!(theme.disabled_opacity > 0.0 && theme.disabled_opacity < 1.0);
    }

    #[test]
    fn theme_has_distinct_interaction_and_focus_tokens() {
        let colors = Theme::EVERTY_LIGHT.colors;
        assert_ne!(colors.surface, colors.surface_hover);
        assert_ne!(colors.surface_hover, colors.surface_pressed);
        assert_ne!(colors.focus, colors.border);
    }

    #[test]
    fn mix_and_opacity_keep_channels_in_range_and_alpha_semantics() {
        let a = Color::rgba(200, 100, 0, 255);
        let black = Color::rgba(0, 0, 0, 255);
        assert_eq!(a.mix(black, 0.0), a);
        assert_eq!(a.mix(black, 1.0), black);
        assert_eq!(a.mix(black, 0.5), Color::rgba(100, 50, 0, 255));
        assert_eq!(a.mix(black, 9.0), black, "amount is clamped");
        assert_eq!(a.with_opacity(0.5).0[3], 128);
        assert_eq!(a.with_opacity(-1.0).0[3], 0);
        assert_eq!(a.with_opacity(2.0), a);
    }

    #[test]
    fn status_tokens_are_distinct_and_readable_on_the_surface() {
        let colors = Theme::EVERTY_LIGHT.colors;
        let status = [colors.success, colors.warning, colors.danger, colors.accent];
        for (index, a) in status.iter().enumerate() {
            for b in &status[index + 1..] {
                assert_ne!(a, b);
            }
        }
        // Status colours are used for text and thin strokes on `surface`:
        // require WCAG-style contrast >= 3:1 (large text / UI components).
        let luminance = |color: Color| {
            let channel = |value: u8| {
                let value = f64::from(value) / 255.0;
                if value <= 0.04045 {
                    value / 12.92
                } else {
                    ((value + 0.055) / 1.055).powf(2.4)
                }
            };
            0.2126 * channel(color.0[0])
                + 0.7152 * channel(color.0[1])
                + 0.0722 * channel(color.0[2])
        };
        let surface = luminance(colors.surface);
        for color in status {
            let ratio = (surface + 0.05) / (luminance(color) + 0.05);
            assert!(ratio >= 3.0, "{color:?} has contrast {ratio:.2} on surface");
        }
        assert!(colors.scrim.0[3] < 255, "scrim must stay translucent");
    }
}
