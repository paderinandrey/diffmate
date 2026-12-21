use super::*;
#[test]
fn reply_body_and_thread_id_are_separate_from_query_text() {
    let action = Action::Reply("text\n\" } @strange".to_string());
    let payload = action.payload("T");
    assert_eq!(
        payload["variables"]["input"]["pullRequestReviewThreadId"],
        "T"
    );
    assert_eq!(payload["variables"]["input"]["body"], "text\n\" } @strange");
    assert!(!payload["query"].as_str().unwrap().contains("strange"));
    assert!(action.acknowledged("T", &json!({"data":{"change":{"comment":{"id":"C"}}}})));
    assert!(!action.acknowledged(
        "T",
        &json!({"errors":[{}],"data":{"change":{"comment":{"id":"C"}}}})
    ));
}

#[test]
fn resolve_and_reopen_require_the_expected_thread_and_state() {
    for (action, flag, op) in [
        (Action::Resolve, true, "resolveReviewThread"),
        (Action::Reopen, false, "unresolveReviewThread"),
    ] {
        let payload = action.payload("T");
        assert_eq!(payload["variables"]["input"]["threadId"], "T");
        assert!(payload["query"].as_str().unwrap().contains(op));
        let data = json!({"data":{"change":{"thread":{"id":"T","isResolved":flag}}}});
        assert!(action.acknowledged("T", &data));
        assert!(!action.acknowledged("wrong", &data));
        assert!(!action.acknowledged(
            "T",
            &json!({"data":{"change":{"thread":{"id":"T","isResolved":!flag}}}})
        ));
    }
}
