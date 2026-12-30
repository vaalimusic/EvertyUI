//! Choose an installed UI family before shaping. Cosmic Text still handles
//! fallback for individual scripts, symbols, and emoji.
use cosmic_text::{fontdb, FontSystem};
use std::sync::OnceLock;

pub(crate) fn new_font_system() -> FontSystem {
    // Native settings are independent of the glyph cache. Read them only
    // once even when another window creates its own FontSystem.
    static PREFERRED: OnceLock<Option<String>> = OnceLock::new();
    let preferred = PREFERRED.get_or_init(preferred_family).as_deref();
    let mut fonts = FontSystem::new();
    if let Some(family) = installed_family(fonts.db(), preferred, fallback_families()) {
        fonts.db_mut().set_sans_serif_family(family);
    }
    fonts
}

fn installed_family(
    db: &fontdb::Database,
    preferred: Option<&str>,
    fallbacks: &[&str],
) -> Option<String> {
    for name in preferred.into_iter().chain(fallbacks.iter().copied()) {
        if let Some((family, _)) = db
            .faces()
            .flat_map(|face| &face.families)
            .find(|(family, _)| family.eq_ignore_ascii_case(name))
        {
            // Font matching in Cosmic Text uses the spelling from the font.
            return Some(family.clone());
        }
    }
    None
}

#[cfg(target_os = "windows")]
fn fallback_families() -> &'static [&'static str] {
    &[
        "Segoe UI Variable Text",
        "Segoe UI Variable",
        "Segoe UI",
        "Arial",
        "Tahoma",
    ]
}

#[cfg(target_os = "macos")]
fn fallback_families() -> &'static [&'static str] {
    // SF's underlying font records use different family names across macOS
    // releases. "System Font" is the family in the current SFNS file.
    &[
        "System Font",
        ".SF NS",
        "SF Pro Text",
        "Helvetica Neue",
        "Helvetica",
        "Arial",
    ]
}

#[cfg(target_os = "linux")]
fn preferred_family() -> Option<String> {
    // Fontconfig applies the machine/user font aliases before picking a
    // face. Minimal installs might omit fc-match; installed fallbacks below
    // still work in that case.
    let result = std::process::Command::new("fc-match")
        .args(["--format=%{family}", "sans-serif"])
        .output()
        .ok()?;
    if !result.status.success() {
        return None;
    }
    let families = String::from_utf8(result.stdout).ok()?;
    let family = families.split(',').next()?.trim();
    (!family.is_empty()).then(|| family.to_owned())
}

#[cfg(target_os = "linux")]
fn fallback_families() -> &'static [&'static str] {
    &[
        "Adwaita Sans",
        "Noto Sans",
        "DejaVu Sans",
        "Liberation Sans",
        "Arial",
    ]
}

#[cfg(not(target_os = "linux"))]
fn preferred_family() -> Option<String> {
    None
}

#[cfg(not(any(target_os = "linux", target_os = "windows", target_os = "macos")))]
fn fallback_families() -> &'static [&'static str] {
    &[]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{TextStyle, TextSystem};

    #[test]
    #[cfg(any(target_os = "macos", target_os = "windows", target_os = "linux"))]
    fn platform_alias_shapes_latin_and_cyrillic_in_the_selected_family() {
        let fonts = new_font_system();
        let db = fonts.db();
        let family = db.family_name(&fontdb::Family::SansSerif).to_owned();
        let expected = installed_family(db, preferred_family().as_deref(), fallback_families());
        let Some(expected) = expected else {
            // A minimal system can lack every font in the fallback list.
            return;
        };
        assert_eq!(family, expected);
        let faces: Vec<_> = db
            .faces()
            .filter(|face| face.families.iter().any(|(name, _)| *name == family))
            .map(|face| &face.post_script_name)
            .collect();
        let mut text = TextSystem::for_desktop_ui();
        for sample in ["EvertyDesk 123", "Настройки Ёж 123"] {
            let layout = text.shape(sample, &TextStyle::default(), None);
            let usage = text.font_usage(&layout);
            assert!(!usage.is_empty(), "{sample}");
            assert!(
                usage.iter().any(|face| faces.contains(&&face.face)),
                "{sample}: {usage:?}, expected {family}"
            );
            assert!(
                usage.iter().all(|face| face.missing_glyphs == 0),
                "{sample}: {usage:?}"
            );
            eprintln!("{sample}: {usage:?}");
        }
    }
}
