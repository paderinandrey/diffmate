use super::{
    DEFAULT, DISABLED, IDLE, Operation, RUNNING, ServiceCommand, fixture, invoke, unloaded,
};

#[tokio::test]
async fn start_bootstraps_once_or_kickstarts_idle_without_restarting_a_running_watch() {
    let (_dir, config, plist) = fixture();
    for (state, operation) in [
        (unloaded(), Operation::Bootstrap(&plist)),
        ((Operation::Print, Ok(IDLE)), Operation::Kickstart),
    ] {
        let text = invoke(
            &config,
            ServiceCommand::Start,
            [
                state,
                (Operation::PrintDisabled, Ok(DEFAULT)),
                (operation, Ok("")),
            ],
        )
        .await
        .unwrap();
        assert!(text.contains("start requested"));
    }
    let text = invoke(
        &config,
        ServiceCommand::Start,
        [(Operation::Print, Ok(RUNNING))],
    )
    .await
    .unwrap();
    assert!(text.contains("already running (PID 456)"));
}

#[tokio::test]
async fn disabled_or_invalid_configuration_prevents_a_keepalive_launch_loop() {
    let (_dir, config, _) = fixture();
    std::fs::write(&config.config_file, "[bad").unwrap();
    let disabled = invoke(
        &config,
        ServiceCommand::Start,
        [unloaded(), (Operation::PrintDisabled, Ok(DISABLED))],
    )
    .await
    .unwrap_err();
    assert!(disabled.to_string().contains("diffmate service enable"));
    let broken = invoke(
        &config,
        ServiceCommand::Start,
        [unloaded(), (Operation::PrintDisabled, Ok(DEFAULT))],
    )
    .await
    .unwrap_err();
    assert!(broken.to_string().contains("config.toml"));
}

#[tokio::test]
async fn stop_boots_out_even_idle_or_deleted_agents_without_changing_autostart() {
    let (_dir, config, plist) = fixture();
    std::fs::remove_file(plist).unwrap();
    std::fs::write(&config.config_file, "[bad").unwrap();
    for state in [RUNNING, IDLE] {
        let text = invoke(
            &config,
            ServiceCommand::Stop,
            [(Operation::Print, Ok(state)), (Operation::Bootout, Ok(""))],
        )
        .await
        .unwrap();
        assert!(text.contains("unloaded for this login session"));
    }
    let text = invoke(&config, ServiceCommand::Stop, [unloaded()])
        .await
        .unwrap();
    assert!(text.contains("already unloaded"));
}
