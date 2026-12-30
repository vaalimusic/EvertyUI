//! Surface material and linear gradient primitives for EvertyUI.
//!
//! Supports three conceptual surface materials:
//! - `Solid`: opaque surface + optional border, zero translucency overhead.
//! - `SoftGlass`: primary Everty Design System material — translucent base,
//!   subtle vertical gradient, crisp border, and gentle top highlight without
//!   requiring expensive real-time backdrop blur.
//! - `FrostedGlass`: elevated overlay material with optional bounded blur
//!   and automatic fallback to `SoftGlass` / `Solid`.

use crate::{Color, DesignTokens, LogicalRect, PaintBuilder};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GradientDirection {
    Vertical,
    Horizontal,
    Diagonal,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LinearGradient {
    pub start: Color,
    pub end: Color,
    pub direction: GradientDirection,
}

impl LinearGradient {
    pub const fn vertical(top: Color, bottom: Color) -> Self {
        Self {
            start: top,
            end: bottom,
            direction: GradientDirection::Vertical,
        }
    }

    pub const fn horizontal(left: Color, right: Color) -> Self {
        Self {
            start: left,
            end: right,
            direction: GradientDirection::Horizontal,
        }
    }

    /// Sample the gradient at normalized position `(u, v)` in `0.0..=1.0`.
    pub fn sample(self, u: f32, v: f32) -> Color {
        let t = match self.direction {
            GradientDirection::Vertical => v,
            GradientDirection::Horizontal => u,
            GradientDirection::Diagonal => (u + v) * 0.5,
        }
        .clamp(0.0, 1.0);
        let lerp = |a: u8, b: u8| -> u8 {
            (f32::from(a) + (f32::from(b) - f32::from(a)) * t)
                .round()
                .clamp(0.0, 255.0) as u8
        };
        Color::rgba(
            lerp(self.start.0[0], self.end.0[0]),
            lerp(self.start.0[1], self.end.0[1]),
            lerp(self.start.0[2], self.end.0[2]),
            lerp(self.start.0[3], self.end.0[3]),
        )
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SoftGlassParams {
    pub gradient: LinearGradient,
    pub border: Color,
    pub border_width: f64,
    /// Subtle 1 dp top highlight (typically 3–8% white on dark surfaces).
    pub top_highlight: Option<Color>,
    /// Optional subtle inner accent/bottom sheen.
    pub inner_glow: Option<Color>,
    pub radius: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SurfaceMaterial {
    Solid {
        fill: Color,
        border: Option<Color>,
        border_width: f64,
        radius: f64,
    },
    SoftGlass(SoftGlassParams),
    FrostedGlass {
        tint: Color,
        blur_radius: f64,
        border: Color,
        border_width: f64,
        radius: f64,
        fallback: SoftGlassParams,
    },
}

impl SurfaceMaterial {
    /// Resolve material according to the user's "Decorative Effects" setting.
    /// When `decorative_effects` is `false`, `FrostedGlass` and `SoftGlass`
    /// gracefully simplify to `Solid` while preserving base color, border, and
    /// corner radius.
    pub fn resolve(self, decorative_effects: bool, allow_blur: bool) -> Self {
        match self {
            Self::Solid { .. } => self,
            Self::SoftGlass(params) => {
                if decorative_effects {
                    Self::SoftGlass(params)
                } else {
                    Self::Solid {
                        fill: Color::rgba(
                            params.gradient.start.0[0],
                            params.gradient.start.0[1],
                            params.gradient.start.0[2],
                            255,
                        ),
                        border: Some(params.border),
                        border_width: params.border_width,
                        radius: params.radius,
                    }
                }
            }
            Self::FrostedGlass {
                tint,
                blur_radius,
                border,
                border_width,
                radius,
                fallback,
            } => {
                if !decorative_effects {
                    Self::Solid {
                        fill: Color::rgba(tint.0[0], tint.0[1], tint.0[2], 255),
                        border: Some(border),
                        border_width,
                        radius,
                    }
                } else if !allow_blur {
                    Self::SoftGlass(fallback)
                } else {
                    Self::FrostedGlass {
                        tint,
                        blur_radius,
                        border,
                        border_width,
                        radius,
                        fallback,
                    }
                }
            }
        }
    }

    /// Primary card surface (SoftGlass, 82% base opacity on dark, clean white on light).
    pub fn card(tokens: &DesignTokens, radius: f64) -> Self {
        if tokens.is_dark {
            Self::SoftGlass(SoftGlassParams {
                gradient: LinearGradient::vertical(
                    tokens.surface.with_opacity(0.88),
                    tokens.background_elevated.with_opacity(0.80),
                ),
                border: Color::rgba(255, 255, 255, 26), // ~10% light border
                border_width: 1.0,
                top_highlight: Some(Color::rgba(255, 255, 255, 16)), // ~6% top sheen
                inner_glow: None,
                radius,
            })
        } else {
            Self::SoftGlass(SoftGlassParams {
                gradient: LinearGradient::vertical(
                    tokens.surface,
                    tokens.background_elevated,
                ),
                border: tokens.border_subtle,
                border_width: 1.0,
                top_highlight: Some(Color::rgba(255, 255, 255, 180)),
                inner_glow: None,
                radius,
            })
        }
    }

    /// Floating popup menu / overlay surface (FrostedGlass with SoftGlass fallback).
    pub fn popup(tokens: &DesignTokens) -> Self {
        let fallback = if tokens.is_dark {
            SoftGlassParams {
                gradient: LinearGradient::vertical(
                    tokens.surface_hover.with_opacity(0.94),
                    tokens.surface.with_opacity(0.92),
                ),
                border: Color::rgba(255, 255, 255, 30),
                border_width: 1.0,
                top_highlight: Some(Color::rgba(255, 255, 255, 18)),
                inner_glow: None,
                radius: 12.0,
            }
        } else {
            SoftGlassParams {
                gradient: LinearGradient::vertical(
                    tokens.surface.with_opacity(0.97),
                    tokens.background_elevated.with_opacity(0.95),
                ),
                border: tokens.border_strong,
                border_width: 1.0,
                top_highlight: Some(Color::rgba(255, 255, 255, 200)),
                inner_glow: None,
                radius: 12.0,
            }
        };
        Self::FrostedGlass {
            tint: tokens.surface.with_opacity(0.86),
            blur_radius: 14.0,
            border: fallback.border,
            border_width: 1.0,
            radius: 12.0,
            fallback,
        }
    }

    /// Active workspace tab material: crimson-tinted translucent gradient with subtle glow.
    pub fn active_tab(tokens: &DesignTokens) -> Self {
        if tokens.is_dark {
            Self::SoftGlass(SoftGlassParams {
                gradient: LinearGradient::vertical(
                    tokens.accent_deep.with_opacity(0.88),
                    tokens.accent_secondary.with_opacity(0.42),
                ),
                border: tokens.accent_primary.with_opacity(0.55),
                border_width: 1.0,
                top_highlight: Some(tokens.accent_hover.with_opacity(0.28)),
                inner_glow: Some(tokens.accent_primary.with_opacity(0.32)),
                radius: 9.0,
            })
        } else {
            Self::SoftGlass(SoftGlassParams {
                gradient: LinearGradient::vertical(
                    tokens.accent_deep,
                    tokens.surface,
                ),
                border: tokens.accent_primary.with_opacity(0.45),
                border_width: 1.0,
                top_highlight: Some(Color::rgba(255, 255, 255, 160)),
                inner_glow: Some(tokens.accent_primary.with_opacity(0.18)),
                radius: 9.0,
            })
        }
    }

    /// Inactive workspace tab material: muted graphite surface.
    pub fn inactive_tab(tokens: &DesignTokens, hovered: bool) -> Self {
        Self::Solid {
            fill: if hovered {
                tokens.surface_hover
            } else {
                tokens.surface
            },
            border: Some(if hovered {
                tokens.border_strong
            } else {
                tokens.border_subtle
            }),
            border_width: 1.0,
            radius: 9.0,
        }
    }

    /// Primary crimson accent CTA button gradient (e.g. "Подключиться →").
    pub fn primary_cta(tokens: &DesignTokens, hovered: bool, pressed: bool) -> Self {
        let (start, end) = if pressed {
            (tokens.accent_secondary, tokens.accent_deep)
        } else if hovered {
            (tokens.accent_hover, tokens.accent_primary)
        } else {
            (tokens.accent_primary, tokens.accent_secondary)
        };
        Self::SoftGlass(SoftGlassParams {
            gradient: LinearGradient::horizontal(start, end),
            border: tokens.accent_hover.with_opacity(0.35),
            border_width: 1.0,
            top_highlight: Some(Color::rgba(255, 255, 255, 36)),
            inner_glow: None,
            radius: 10.0,
        })
    }

    /// Emit paint commands for this material into a `PaintBuilder`.
    pub fn paint(self, builder: &mut PaintBuilder, rect: LogicalRect, decorative_effects: bool) {
        let resolved = self.resolve(decorative_effects, false);
        match resolved {
            Self::Solid {
                fill,
                border,
                border_width,
                radius,
            } => {
                builder.fill_rect(rect, fill, radius);
                if let Some(border_color) = border {
                    if border_width > 0.0 {
                        builder.stroke_rect(rect, border_color, border_width, radius);
                    }
                }
            }
            Self::SoftGlass(params) => {
                builder.fill_gradient_rect(rect, params.gradient, params.radius);
                if let Some(highlight) = params.top_highlight {
                    if rect.size.width.0 > 4.0 && rect.size.height.0 > 2.0 {
                        let inset = (params.radius * 0.45).min(rect.size.width.0 * 0.25);
                        let top_line = LogicalRect::from_xywh(
                            rect.left() + inset,
                            rect.top() + 1.0,
                            (rect.size.width.0 - inset * 2.0).max(1.0),
                            1.0,
                        );
                        builder.fill_rect(top_line, highlight, 0.5);
                    }
                }
                if let Some(glow) = params.inner_glow {
                    if rect.size.width.0 > 8.0 && rect.size.height.0 > 3.0 {
                        let inset = (params.radius * 0.6).min(rect.size.width.0 * 0.25);
                        let bottom_line = LogicalRect::from_xywh(
                            rect.left() + inset,
                            rect.bottom() - 2.0,
                            (rect.size.width.0 - inset * 2.0).max(1.0),
                            1.5,
                        );
                        builder.fill_rect(bottom_line, glow, 0.75);
                    }
                }
                if params.border_width > 0.0 {
                    builder.stroke_rect(rect, params.border, params.border_width, params.radius);
                }
            }
            Self::FrostedGlass {
                tint,
                border,
                border_width,
                radius,
                ..
            } => {
                builder.fill_rect(rect, tint, radius);
                if border_width > 0.0 {
                    builder.stroke_rect(rect, border, border_width, radius);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gradient_sampling_endpoints_and_midpoint() {
        let g = LinearGradient::vertical(
            Color::rgba(0, 0, 0, 255),
            Color::rgba(200, 100, 50, 255),
        );
        assert_eq!(g.sample(0.5, 0.0), Color::rgba(0, 0, 0, 255));
        assert_eq!(g.sample(0.5, 1.0), Color::rgba(200, 100, 50, 255));
        assert_eq!(g.sample(0.5, 0.5), Color::rgba(100, 50, 25, 255));
    }

    #[test]
    fn decorative_effects_off_downgrades_glass_to_solid() {
        let tokens = DesignTokens::DARK;
        let glass = SurfaceMaterial::card(&tokens, 12.0);
        assert!(matches!(glass.resolve(true, false), SurfaceMaterial::SoftGlass(_)));
        let simplified = glass.resolve(false, false);
        match simplified {
            SurfaceMaterial::Solid { fill, radius, .. } => {
                assert_eq!(fill.0[3], 255);
                assert_eq!(radius, 12.0);
            }
            other => panic!("expected Solid fallback, got {other:?}"),
        }
    }

    #[test]
    fn frosted_glass_falls_back_to_soft_glass_when_blur_disallowed() {
        let tokens = DesignTokens::DARK;
        let popup = SurfaceMaterial::popup(&tokens);
        assert!(matches!(
            popup.resolve(true, false),
            SurfaceMaterial::SoftGlass(_)
        ));
        assert!(matches!(
            popup.resolve(false, true),
            SurfaceMaterial::Solid { .. }
        ));
    }
}
