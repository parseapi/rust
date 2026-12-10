use parseapi::{District, Domain, Ip, Stack, State};
use serde_json::{from_value, Value};

#[test]
fn current_and_frozen_network_contracts_decode() {
    let fixtures: Value = serde_json::from_str(include_str!("fixtures/network-contracts.json")).unwrap();
    for name in ["ip_current", "ip_frozen", "ip_locked"] {
        let result: Ip = from_value(fixtures[name].clone()).unwrap();
        let deep = result.clone();
        if name == "ip_current" {
            assert_eq!(deep.county.as_deref(), Some("27053"));
            assert_eq!(deep.county_name.as_deref(), Some("Hennepin County"));
            assert_eq!(deep.census_division.as_deref(), Some("West North Central"));
            assert_eq!(deep.census_region.as_deref(), Some("Midwest"));
        } else { assert!(deep.county.is_none() && deep.census_region.is_none()); }
    }
    for name in ["stack_success", "stack_unavailable", "stack_empty"] {
        let result: Stack = from_value(fixtures[name].clone()).unwrap();
        if name == "stack_unavailable" { assert!(result.cms.is_none() && result.checked_at.is_none()); }
        else { assert!(result.cms.is_some() && result.frameworks.is_some()); }
    }
    let state: State = from_value(fixtures["state_current"].clone()).unwrap();
    assert_eq!(state.timezones.unwrap(), ["America/Los_Angeles"]);
    let district: District = from_value(fixtures["district_current"].clone()).unwrap();
    assert_eq!(district.timezones.unwrap(), ["America/New_York"]);
    for field in [Value::Null, serde_json::json!([])] {
        let mut body = fixtures["state_current"].clone();
        body["timezones"] = field.clone();
        let result: State = from_value(body).unwrap();
        if field.is_null() { assert!(result.timezones.is_none()); } else { assert!(result.timezones.unwrap().is_empty()); }
    }
    let domain: Domain = from_value(fixtures["domain_unregistered"].clone()).unwrap();
    assert_eq!(domain.available, Some(true));
}
