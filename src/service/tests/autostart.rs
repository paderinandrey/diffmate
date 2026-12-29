use super::{DEFAULT, DISABLED, IDLE, Operation, ServiceCommand, failure, fixture, invoke};

#[tokio::test]
async fn enable_and_disable_change_only_the_login_override_and_are_idempotent() {
    let (_dir, config, _) = fixture();
    let enabled = "disabled services = {\n\"dev.diffmate.watch\" => enabled\n}";
    for (command, before, action, expected) in [
        (
            ServiceCommand::Enable,
            DISABLED,
            Operation::Enable,
            "enabled",
        ),
        (
            ServiceCommand::Disable,
            DEFAULT,
            Operation::Disable,
            "disabled",
        ),
    ] {
        let text = invoke(
            &config,
            command,
            [(Operation::PrintDisabled, Ok(before)), (action, Ok(""))],
        )
        .await
        .unwrap();
        assert_eq!(text, format!("autostart: {expected}"));
    }
    for (command, setting, expected) in [
        (ServiceCommand::Enable, enabled, "enabled"),
        (ServiceCommand::Disable, DISABLED, "disabled"),
    ] {
        let text = invoke(&config, command, [(Operation::PrintDisabled, Ok(setting))])
            .await
            .unwrap();
        assert_eq!(text, format!("autostart: {expected}"));
    }
}

#[tokio::test]
async fn unknown_launchd_state_and_failed_bootout_are_not_reported_as_success() {
    let (_dir, config, _) = fixture();
    for reply in [Err(failure("Could not find domain")), Ok("unexpected")] {
        let result = invoke(&config, ServiceCommand::Stop, [(Operation::Print, reply)]).await;
        assert!(result.is_err());
    }
    let denied = invoke(
        &config,
        ServiceCommand::Stop,
        [
            (Operation::Print, Ok(IDLE)),
            (Operation::Bootout, Err(failure("permission denied"))),
        ],
    )
    .await
    .unwrap_err();
    assert!(denied.to_string().contains("permission denied"));
    let unknown = "disabled services = {\n\"dev.diffmate.watch\" => unknown\n}";
    let result = invoke(
        &config,
        ServiceCommand::Enable,
        [(Operation::PrintDisabled, Ok(unknown))],
    )
    .await;
    assert!(result.unwrap_err().to_string().contains("print-disabled"));
}
