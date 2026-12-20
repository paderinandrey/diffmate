use super::queue::{open, seed};
use crate::config::{Appearance, Icons};
use crate::procenv::InheritedEnv;
use crate::tui::{
    animate,
    model::Session,
    style::{FRAME, Skin},
};
use std::cell::Cell;
use tokio::time::{Duration, advance, sleep};

#[tokio::test(start_paused = true)]
async fn only_active_work_repaints_between_service_ticks() {
    let (_dir, store) = open().await;
    seed(&store, 1).await;
    let mut session = Session::load(&store).await.unwrap();
    let frames = Cell::new(0);
    let paint = |_: &mut Session, _| {
        frames.set(frames.get() + 1);
        Ok(())
    };
    let work = async || {
        sleep(FRAME * 4).await;
        Ok(())
    };
    animate(&mut session, Some(&paint), false, work())
        .await
        .unwrap();
    assert_eq!(frames.get(), 0);
    store
        .call(|db| db.execute("UPDATE jobs SET state='running'", []))
        .await
        .unwrap();
    session.reload_rows(&store).await.unwrap();
    assert_eq!(session.rows[0].activity.as_deref(), Some("review"));
    animate(&mut session, Some(&paint), false, work())
        .await
        .unwrap();
    assert_eq!(frames.get(), 3);
    session.skin = Skin::new(
        Appearance {
            animations: false,
            ..Appearance::default()
        },
        &InheritedEnv::from_pairs(vec![]),
    );
    animate(&mut session, Some(&paint), true, work())
        .await
        .unwrap();
    assert_eq!(frames.get(), 3);
}

#[tokio::test(start_paused = true)]
async fn feedback_expires_and_spinner_obeys_ascii_and_reduced_motion() {
    let (_dir, store) = open().await;
    seed(&store, 1).await;
    let mut session = Session::load(&store).await.unwrap();
    session.open_draft(&store).await.unwrap();
    session.decide(&store, "kept").await.unwrap();
    assert!(session.flashing());
    advance(Duration::from_secs(1)).await;
    assert!(!session.flashing());
    for animations in [true, false] {
        let options = Appearance {
            icons: Icons::Ascii,
            animations,
            ..Appearance::default()
        };
        let skin = Skin::new(options, &InheritedEnv::from_pairs(vec![]));
        let initial = skin.spinner();
        assert!(initial.is_ascii());
        advance(FRAME).await;
        assert_eq!(initial != skin.spinner(), animations);
    }
}
