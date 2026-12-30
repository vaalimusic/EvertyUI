//! Semantic cursors with platform-native fallback, independent of bitmap assets.

use crate::{CursorIcon, DpiScale};

/// Semantic cursor roles for editors and other interactive surfaces.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub enum CursorKind {
    #[default]
    Select,
    Move,
    ResizeLeft,
    ResizeRight,
    ResizeVertical,
    Stretch,
    Split,
    Draw,
    Erase,
    Duplicate,
    Marquee,
    Pan,
    AutomationPoint,
    AutomationCurve,
    Forbidden,
}

impl CursorKind {
    pub const ALL: [Self; 15] = [
        Self::Select,
        Self::Move,
        Self::ResizeLeft,
        Self::ResizeRight,
        Self::ResizeVertical,
        Self::Stretch,
        Self::Split,
        Self::Draw,
        Self::Erase,
        Self::Duplicate,
        Self::Marquee,
        Self::Pan,
        Self::AutomationPoint,
        Self::AutomationCurve,
        Self::Forbidden,
    ];

    pub const fn id(self) -> &'static str {
        match self {
            Self::Select => "select",
            Self::Move => "move",
            Self::ResizeLeft => "resize_left",
            Self::ResizeRight => "resize_right",
            Self::ResizeVertical => "resize_vertical",
            Self::Stretch => "stretch",
            Self::Split => "split",
            Self::Draw => "draw",
            Self::Erase => "erase",
            Self::Duplicate => "duplicate",
            Self::Marquee => "marquee",
            Self::Pan => "pan",
            Self::AutomationPoint => "automation_point",
            Self::AutomationCurve => "automation_curve",
            Self::Forbidden => "forbidden",
        }
    }

}

impl From<CursorIcon> for CursorKind {
    fn from(icon: CursorIcon) -> Self {
        match icon {
            CursorIcon::Default | CursorIcon::Pointer | CursorIcon::Text => Self::Select,
            CursorIcon::ResizeHorizontal => Self::ResizeRight,
            CursorIcon::ResizeVertical => Self::ResizeVertical,
            CursorIcon::Grab | CursorIcon::Grabbing => Self::Move,
            CursorIcon::Kind(k) => k,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum CursorSizeBucket {
    Px32,
    Px40,
    Px48,
    Px64,
}

impl CursorSizeBucket {
    pub fn from_scale(scale: DpiScale) -> Self {
        let s = scale.get();
        if s <= 1.125 {
            Self::Px32
        } else if s <= 1.375 {
            Self::Px40
        } else if s <= 1.75 {
            Self::Px48
        } else {
            Self::Px64
        }
    }

    pub const fn pixels(self) -> u32 {
        match self {
            Self::Px32 => 32,
            Self::Px40 => 40,
            Self::Px48 => 48,
            Self::Px64 => 64,
        }
    }
}

