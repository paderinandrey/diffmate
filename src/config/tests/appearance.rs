use super::{PATH, Path, parse};
use crate::config::{Appearance, Icons, Theme};

#[test]
fn themes_and_icons_can_be_set_independently() {
    for (name, icons) in [
        ("nerd-font", Icons::NerdFont),
        ("unicode", Icons::Unicode),
        ("emoji", Icons::Emoji),
        ("ascii", Icons::Ascii),
    ] {
        let config = format!("max_retries = 4\n[appearance]\nicons = '{name}'");
        let settings = parse(&config, Path::new(PATH)).unwrap();
        assert_eq!(settings.max_retries(), 4);
        assert_eq!(
            settings.appearance,
            Appearance {
                icons,
                ..Appearance::default()
            }
        );
    }
    for (name, theme) in [
        ("catppuccin-mocha", Theme::CatppuccinMocha),
        ("tokyo-night", Theme::TokyoNight),
        ("system", Theme::System),
    ] {
        let config = format!(
            "[appearance]\ntheme = '{name}'\nanimations = false\nnotification_emoji = false"
        );
        let settings = parse(&config, Path::new(PATH)).unwrap();
        assert_eq!(
            settings.appearance,
            Appearance {
                theme,
                animations: false,
                notification_emoji: false,
                ..Appearance::default()
            }
        );
    }
}

#[test]
fn bad_appearance_settings_fail_on_the_offending_line() {
    for assignment in [
        "icons = 'emojis'",
        "theme = 'dark'",
        "animations = 0",
        "unknown = true",
    ] {
        let config = format!("[appearance]\n{assignment}");
        let error = parse(&config, Path::new(PATH)).unwrap_err();
        assert_eq!(error.line, Some(2), "{error}");
    }
}
