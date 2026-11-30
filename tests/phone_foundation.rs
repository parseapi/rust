use parseapi::{Carrier, Caller, Hlr};
#[test]
fn phone_foundation_preserves_formats_and_unknowns() {
 let data: serde_json::Value = serde_json::from_str(include_str!("fixtures/phone-foundation.json")).unwrap();
 let carrier: Carrier = serde_json::from_value(data["carrier"].clone()).unwrap();
 let caller: Caller = serde_json::from_value(data["caller"].clone()).unwrap();
 let hlr: Hlr = serde_json::from_value(data["hlr"].clone()).unwrap();
 for value in [&carrier.national, &caller.national, &hlr.national] { assert_eq!(value.as_deref(), Some("(415) 375-5556")); }
 for value in [&carrier.timezone, &caller.timezone, &hlr.timezone] { assert_eq!(value.as_deref(), Some("America/Los_Angeles")); }
 assert_eq!(carrier.kind.as_deref(), Some("mobile"));
 assert_eq!(caller.kind.as_deref(), Some("unknown"));
 assert_eq!(hlr.live, Some(false)); assert!(hlr.network.is_none());
 let old: Caller = serde_json::from_str(r#"{"valid":false,"caller":null}"#).unwrap();
 assert!(old.national.is_none() && old.kind.is_none());
}
