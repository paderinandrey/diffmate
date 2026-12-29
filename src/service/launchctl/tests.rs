use super::{Live, Operation, State, parse_disabled, parse_state};
use proptest::prelude::*;
use std::ffi::OsStr;
use std::path::Path;

#[test]
fn launch_requests_target_only_the_gui_agent_and_preserve_the_plist_path() {
    let cli = Live::new(501);
    let path = Path::new("/Users/A B/Library/LaunchAgents/dev.diffmate.watch.plist");
    let bootstrap = cli.command(Operation::Bootstrap(path));
    let args: Vec<_> = bootstrap.as_std().get_args().collect();
    assert_eq!(
        args,
        [
            OsStr::new("bootstrap"),
            OsStr::new("gui/501"),
            path.as_os_str()
        ]
    );
    for (operation, verb) in [
        (Operation::Kickstart, "kickstart"),
        (Operation::Bootout, "bootout"),
        (Operation::Enable, "enable"),
        (Operation::Disable, "disable"),
    ] {
        let cmd = cli.command(operation);
        let args: Vec<_> = cmd.as_std().get_args().collect();
        assert_eq!(args, [verb, "gui/501/dev.diffmate.watch"]);
    }
}

proptest! {
    #[test]
    fn only_exact_labels_and_top_level_process_fields_count(
        suffix in "[a-z0-9.]{1,24}",
        pid in 1..=i32::MAX,
    ) {
        let policy = format!("disabled services = {{\n\t\"dev.diffmate.watch{suffix}\" => disabled\n}}");
        prop_assert!(!parse_disabled(&policy).unwrap());
        let status = format!("gui/501/dev.diffmate.watch = {{\n\tstate = waiting\n\tenvironment = {{\n\t\tstate = running\n\t\tpid = {pid}\n\t}}\n}}");
        prop_assert_eq!(parse_state(&status).unwrap(), State::Idle);
    }
}
