use adl_public_contracts::worktree_issue_states::parse;
#[test]
fn noisy_packet_and_order_preserve_issue_state_mapping() {
    assert_eq!(parse("log\n[{\"number\":2,\"state\":\"OPEN\"},{\"number\":1,\"state\":\"closed\"},{\"number\":2,\"state\":\"closed\"}]\nlog"),"2|open\n1|closed\n2|closed\n");
}
#[test]
fn malformed_or_injectable_identity_never_supplies_closure() {
    for input in [
        "[]",
        "garbage",
        "[{bad}]",
        "[{\"number\":\"2|closed\\n3\",\"state\":\"closed\"}]",
        "[{\"number\":true,\"state\":\"closed\"}]",
        "[{\"number\":-2,\"state\":\"closed\"}]",
        "[{\"number\":0,\"state\":\"closed\"}]",
        "[{\"number\":2,\"state\":\"unknown\"}]",
    ] {
        assert!(parse(input).is_empty(), "{input}");
    }
}
