//! Platform-native title bar double-click behavior.
//!
//! - macOS: honors the user's `AppleActionOnDoubleClick` global preference
//!   (`"Minimize"`, `"None"`, `"Maximize"` / `"Fill"` / default zoom).
//! - Windows & Linux: toggles maximized/restored state.

/// Semantic system action to perform when double-clicking a window's free
/// title-bar drag region.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TitleBarDoubleClickAction {
    /// Toggle maximized / zoomed state (Windows, Linux, macOS "Zoom"/"Fill").
    MaximizeToggle,
    /// Minimize the window (macOS "Minimize" setting).
    Minimize,
    /// Do nothing (macOS "Do Nothing" / `"None"` setting).
    None,
}

/// Parse macOS `AppleActionOnDoubleClick` preference string.
pub fn parse_macos_double_click_pref(raw: &str) -> TitleBarDoubleClickAction {
    match raw.trim().to_ascii_lowercase().as_str() {
        "minimize" => TitleBarDoubleClickAction::Minimize,
        "none" => TitleBarDoubleClickAction::None,
        // "Maximize", "Fill", or unset default on modern macOS zooms/fills the window.
        _ => TitleBarDoubleClickAction::MaximizeToggle,
    }
}

/// Query the current OS preference for title-bar double-click.
pub fn system_double_click_action() -> TitleBarDoubleClickAction {
    #[cfg(target_os = "macos")]
    {
        if let Ok(output) = std::process::Command::new("defaults")
            .args(["read", "-g", "AppleActionOnDoubleClick"])
            .output()
        {
            if output.status.success() {
                if let Ok(value) = String::from_utf8(output.stdout) {
                    return parse_macos_double_click_pref(&value);
                }
            }
        }
        TitleBarDoubleClickAction::MaximizeToggle
    }
    #[cfg(not(target_os = "macos"))]
    {
        TitleBarDoubleClickAction::MaximizeToggle
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_macos_double_click_preferences_accurately() {
        assert_eq!(
            parse_macos_double_click_pref("Minimize\n"),
            TitleBarDoubleClickAction::Minimize
        );
        assert_eq!(
            parse_macos_double_click_pref("None\n"),
            TitleBarDoubleClickAction::None
        );
        assert_eq!(
            parse_macos_double_click_pref("Maximize\n"),
            TitleBarDoubleClickAction::MaximizeToggle
        );
        assert_eq!(
            parse_macos_double_click_pref("Fill\n"),
            TitleBarDoubleClickAction::MaximizeToggle
        );
        assert_eq!(
            parse_macos_double_click_pref(""),
            TitleBarDoubleClickAction::MaximizeToggle
        );
    }
}
