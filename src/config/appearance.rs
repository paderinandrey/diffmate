use serde::Deserialize;

#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub(crate) enum Theme {
    #[default]
    CatppuccinMocha,
    TokyoNight,
    System,
}

#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub(crate) enum Icons {
    #[default]
    NerdFont,
    Unicode,
    Emoji,
    Ascii,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(default, deny_unknown_fields)]
pub(crate) struct Appearance {
    pub theme: Theme,
    pub icons: Icons,
    pub animations: bool,
    pub notification_emoji: bool,
}

impl Default for Appearance {
    fn default() -> Self {
        Self {
            theme: Theme::default(),
            icons: Icons::default(),
            animations: true,
            notification_emoji: true,
        }
    }
}
