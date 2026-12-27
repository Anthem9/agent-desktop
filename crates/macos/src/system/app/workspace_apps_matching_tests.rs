use super::*;
use agent_desktop_core::Deadline;

fn deadline() -> Deadline {
    Deadline::after(1000).unwrap()
}

fn sorted_pids(snapshot: &WindowOwnerSnapshot, identifier: &str) -> Vec<i32> {
    let mut pids = snapshot
        .matching_pids(identifier)
        .into_iter()
        .collect::<Vec<_>>();
    pids.sort_unstable();
    pids
}

#[test]
fn regular_owner_outranks_same_name_accessory_and_prohibited_helpers() {
    let bytes = br#"{
        "applications":[
            {"name":"Browser","pid":10,"bundle_id":"com.example.browser","launch_time":100.25,"activation_policy":"regular"},
            {"name":"Browser","pid":11,"bundle_id":"com.example.browser.alerts","launch_time":101.5,"activation_policy":"accessory"},
            {"name":"Browser","pid":12,"bundle_id":"com.example.browser.helper","launch_time":102.0,"activation_policy":"accessory"},
            {"name":"Browser","pid":13,"bundle_id":"com.example.browser.daemon","launch_time":102.5,"activation_policy":"prohibited"}
        ],
        "frontmost_pid":10,
        "frontmost_launch_time":100.25
    }"#;
    let snapshot = window_owner_snapshot_from_json(bytes, deadline()).unwrap();

    assert_eq!(sorted_pids(&snapshot, "Browser"), vec![10]);
    assert_eq!(sorted_pids(&snapshot, "browser"), vec![10]);
    assert_eq!(
        sorted_pids(&snapshot, "com.example.browser.alerts"),
        vec![11]
    );
    let mut eligible = snapshot.eligible_pids().into_iter().collect::<Vec<_>>();
    eligible.sort_unstable();
    assert_eq!(eligible, vec![10, 11, 12]);
}

#[test]
fn multiple_regular_owners_stay_ambiguous_while_dropping_accessory_helpers() {
    let bytes = br#"{
        "applications":[
            {"name":"Browser","pid":10,"bundle_id":"com.example.browser","launch_time":100.25,"activation_policy":"regular"},
            {"name":"Browser","pid":11,"bundle_id":"com.example.browser","launch_time":101.5,"activation_policy":"regular"},
            {"name":"Browser","pid":12,"bundle_id":"com.example.browser.alerts","launch_time":102.0,"activation_policy":"accessory"}
        ],
        "frontmost_pid":10,
        "frontmost_launch_time":100.25
    }"#;
    let snapshot = window_owner_snapshot_from_json(bytes, deadline()).unwrap();

    assert_eq!(sorted_pids(&snapshot, "Browser"), vec![10, 11]);
}

#[test]
fn accessory_only_owners_still_match_when_no_regular_owner_shares_the_name() {
    let single = br#"{
        "applications":[
            {"name":"Palette","pid":20,"bundle_id":"com.example.palette","launch_time":100.25,"activation_policy":"accessory"}
        ],
        "frontmost_pid":0,
        "frontmost_launch_time":null
    }"#;
    let single_snapshot = window_owner_snapshot_from_json(single, deadline()).unwrap();
    assert_eq!(sorted_pids(&single_snapshot, "Palette"), vec![20]);

    let pair = br#"{
        "applications":[
            {"name":"Palette","pid":20,"bundle_id":"com.example.palette","launch_time":100.25,"activation_policy":"accessory"},
            {"name":"Palette","pid":21,"bundle_id":"com.example.palette","launch_time":101.5,"activation_policy":"accessory"}
        ],
        "frontmost_pid":0,
        "frontmost_launch_time":null
    }"#;
    let pair_snapshot = window_owner_snapshot_from_json(pair, deadline()).unwrap();
    assert_eq!(sorted_pids(&pair_snapshot, "Palette"), vec![20, 21]);
}

#[test]
fn workspace_inventory_preserves_both_regular_and_accessory_for_listing_while_target_selection_prefers_regular()
 {
    let bytes = br#"{
        "applications":[
            {"name":"Browser","pid":10,"bundle_id":"com.example.browser","launch_time":100.25,"activation_policy":"regular"},
            {"name":"Browser","pid":11,"bundle_id":"com.example.browser.alerts","launch_time":101.5,"activation_policy":"accessory"},
            {"name":"Browser","pid":12,"bundle_id":"com.example.browser.daemon","launch_time":102.0,"activation_policy":"prohibited"}
        ],
        "frontmost_pid":10,
        "frontmost_launch_time":100.25
    }"#;
    let listed = apps_from_json_with(
        bytes,
        deadline(),
        |_| true,
        true,
        |pid| Ok(PidOwnership::Owned(format!("instance-{pid}"))),
    )
    .unwrap();
    assert_eq!(
        listed.iter().map(|app| app.pid.get()).collect::<Vec<_>>(),
        vec![10, 11]
    );

    let selected = AppInventoryQuery::prefer_foreground(
        AppInventoryQuery::Exact {
            name: "Browser",
            bundle_id: None,
        }
        .select(listed),
    );
    assert_eq!(
        selected.iter().map(|app| app.pid.get()).collect::<Vec<_>>(),
        vec![10]
    );
}
