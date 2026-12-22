use super::parse;
use serde_json::json;

#[test]
fn own_pr_requires_an_actual_login_even_if_the_username_is_unknown() {
    let mut m = json!({
        "number":1,"url":"https://github.com/o/r/pull/1","title":"Test","body":null,
        "baseRefName":"main","headRefName":"feature","headRefOid":"a",
        "isCrossRepository":false,"state":"OPEN","author":null
    });
    let missing = parse(m.to_string().as_bytes()).unwrap();
    assert!(!missing.is_owned_open("unknown"));
    assert!(!missing.is_owned_open(""));
    m["author"] = json!({"login":"unknown"});
    let resolved = parse(m.to_string().as_bytes()).unwrap();
    assert!(resolved.is_owned_open("UNKNOWN"));
    assert!(!resolved.is_owned_open("someone-else"));
}
