use super::draft::seed_draft;
use super::queue::{open, seed};
use crate::config::{Appearance, Icons, Theme};
use crate::procenv::InheritedEnv;
use crate::tui::{draw_scripted, model::Session, style::Skin};
use ratatui::{Terminal, backend::TestBackend, style::Color};

fn view(session: &mut Session, size: (u16, u16)) -> TestBackend {
    let mut terminal = Terminal::new(TestBackend::new(size.0, size.1)).unwrap();
    draw_scripted(&mut terminal, session);
    terminal.backend().clone()
}

#[tokio::test]
async fn every_icon_set_preserves_labels_and_decision_progress() {
    let (_dir, store) = open().await;
    seed_draft(&store).await;
    store.set_decision("loose", "dropped").await.unwrap();
    let env = InheritedEnv::from_pairs(vec![]);
    for (icons, symbol) in [
        (Icons::Unicode, "●"),
        (Icons::Emoji, "🔴"),
        (Icons::NerdFont, ""),
        (Icons::Ascii, "!"),
    ] {
        let mut session = Session::load(&store).await.unwrap();
        session.skin = Skin::new(
            Appearance {
                icons,
                ..Appearance::default()
            },
            &env,
        );
        let queue = view(&mut session, (160, 18)).to_string();
        assert!(queue.contains(&format!("{symbol}1H")), "{queue}");
        assert!(queue.contains("1L"), "{queue}");
        session.open_draft(&store).await.unwrap();
        let draft = view(&mut session, (120, 16)).to_string();
        for part in [
            symbol,
            "[high]",
            "RIGHT",
            "undecided",
            "dropped",
            "1/2 decided",
            "p preview",
        ] {
            assert!(draft.contains(part), "{part} missing from {draft}");
        }
        if icons == Icons::Ascii {
            assert!(draft.is_ascii() && queue.is_ascii(), "{draft}");
        }
        for size in [(1, 1), (10, 3), (30, 4), (40, 9), (80, 20)] {
            view(&mut session, size);
        }
    }
}

#[tokio::test]
async fn themes_change_the_frame_and_no_color_preserves_text() {
    let (_dir, store) = open().await;
    seed(&store, 1).await;
    let mut session = Session::load(&store).await.unwrap();
    for (theme, color) in [
        (Theme::CatppuccinMocha, Color::Rgb(243, 139, 168)),
        (Theme::TokyoNight, Color::Rgb(247, 118, 142)),
        (Theme::System, Color::Red),
    ] {
        let options = Appearance {
            theme,
            icons: Icons::Unicode,
            ..Appearance::default()
        };
        session.skin = Skin::new(options, &InheritedEnv::from_pairs(vec![]));
        let frame = view(&mut session, (150, 16));
        assert!(
            frame
                .buffer()
                .content()
                .iter()
                .any(|c| c.fg == color && c.symbol() == "●")
        );
        let env = InheritedEnv::from_pairs(vec![("NO_COLOR".into(), "1".into())]);
        session.skin = Skin::new(options, &env);
        let plain = view(&mut session, (150, 16));
        assert_eq!(plain.to_string(), frame.to_string());
        assert!(
            plain
                .buffer()
                .content()
                .iter()
                .all(|c| c.fg == Color::Reset && c.bg == Color::Reset)
        );
    }
    let env = InheritedEnv::from_pairs(vec![("TERM".into(), "dumb".into())]);
    session.skin = Skin::new(Appearance::default(), &env);
    assert!(view(&mut session, (150, 16)).to_string().is_ascii());
    assert!(!session.skin.animations);
}
