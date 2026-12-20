use crate::config::Theme;
use ratatui::style::{Color, Style};

#[derive(Clone, Copy, Default)]
pub(in crate::tui) struct Palette {
    pub text: Style,
    pub panel: Style,
    pub focus: Style,
    pub muted: Style,
    pub accent: Style,
    pub teal: Style,
    pub red: Style,
    pub green: Style,
    pub yellow: Style,
    pub blue: Style,
    pub orange: Style,
}

impl Palette {
    pub(super) fn new(theme: Theme, plain: bool) -> Self {
        use Color::{Cyan, Green, LightBlue, LightMagenta, LightYellow, Red, Reset, Yellow};
        const AMBER: u32 = 0x00ff_9e64;
        if plain {
            return Self {
                focus: Style::new().reversed().bold(),
                ..Self::default()
            };
        }
        let rgb = |value: u32| {
            let [_, r, g, b] = value.to_be_bytes();
            Color::Rgb(r, g, b)
        };
        let [
            base,
            text,
            panel,
            focus,
            muted,
            accent,
            teal,
            red,
            green,
            yellow,
            blue,
            orange,
        ] = match theme {
            Theme::CatppuccinMocha => [
                0x1e_1e_2e, 0xcd_d6_f4, 0x18_18_25, 0x31_32_44, 0xa6_ad_c8, 0xcb_a6_f7, 0x94_e2_d5,
                0xf3_8b_a8, 0xa6_e3_a1, 0xf9_e2_af, 0x89_b4_fa, 0xfa_b3_87,
            ]
            .map(rgb),
            Theme::TokyoNight => [
                0x1a_1b_26, 0xc0_ca_f5, 0x16_16_1e, 0x29_2e_42, 0x9a_a5_ce, 0xbb_9a_f7, 0x73_da_ca,
                0xf7_76_8e, 0x9e_ce_6a, 0xe0_af_68, 0x7a_a2_f7, AMBER,
            ]
            .map(rgb),
            Theme::System => [
                Reset,
                Reset,
                Reset,
                Reset,
                Reset,
                LightMagenta,
                Cyan,
                Red,
                Green,
                Yellow,
                LightBlue,
                LightYellow,
            ],
        };
        let fg = |color| Style::new().fg(color);
        let bg = |color| Style::new().bg(color);
        let focus = if theme == Theme::System {
            Style::new().reversed()
        } else {
            bg(focus)
        };
        Self {
            text: fg(text).patch(bg(base)),
            panel: bg(panel),
            focus: focus.bold(),
            muted: fg(muted),
            accent: fg(accent),
            teal: fg(teal),
            red: fg(red),
            green: fg(green),
            yellow: fg(yellow),
            blue: fg(blue),
            orange: fg(orange),
        }
    }
}
