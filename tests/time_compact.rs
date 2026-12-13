use parseapi::Timezone;
use serde_json::Value;

#[test]
fn approved_compact_places_and_unresolved_choices_decode() {
 let rows: Value = serde_json::from_str(include_str!("fixtures/time-compact.json")).unwrap();
 for row in rows.as_array().unwrap() {
  let body = &row["body"];
  let decoded: Timezone = serde_json::from_value(body.clone()).unwrap();
  if let Some(place) = body.get("location") {
   let actual = decoded.location.unwrap();
   assert_eq!(actual.name.as_deref(), place["name"].as_str(), "{}", row["id"]);
   assert_eq!(actual.city.as_deref(), place["id"].as_str());
   assert_eq!(actual.country.as_deref(), place["country"].as_str());
   assert_eq!(actual.state.as_deref(), place["state"].as_str());
   assert_eq!(actual.latitude, place["latitude"].as_f64());
   assert_eq!(actual.longitude, place["longitude"].as_f64());
   if let Some(status) = place["status"].as_str() { assert_eq!(actual.status, status); }
  } else { assert!(decoded.location.is_none()); }
 }
}

#[test]
fn both_clock_timestamp_names_decode_at_every_level() {
    use parseapi::TimeZones;
    for key in ["at", "datetime"] {
        let input = r#"{
          "stamp":"clock","to":[{"stamp":"target"}],
          "next_dst":{"stamp":"next"},
          "season":{"start":{"stamp":"change","before":{"stamp":"before"},"after":{"stamp":"after"}}},
          "resolution":{"alternatives":[{"stamp":"alternative"}]}
        }"#.replace("\"stamp\"", &format!("\"{key}\""));
        let clock: Timezone = serde_json::from_str(&input).unwrap();
        assert_eq!(clock.datetime.as_deref(), Some("clock"));
        assert_eq!(clock.to.unwrap()[0].datetime, "target");
        assert_eq!(clock.next_dst.unwrap().datetime, "next");
        let transition = clock.season.unwrap().start.unwrap();
        assert_eq!(transition.datetime.as_deref(), Some("change"));
        assert_eq!(transition.before.unwrap().datetime.as_deref(), Some("before"));
        assert_eq!(transition.after.unwrap().datetime.as_deref(), Some("after"));
        let alternatives = clock.resolution.unwrap().alternatives.unwrap();
        assert_eq!(alternatives[0].datetime.as_deref(), Some("alternative"));
        let catalog: TimeZones = serde_json::from_value(serde_json::json!({key:"instant","zones":[]})).unwrap();
        assert_eq!(catalog.datetime.as_deref(), Some("instant"));
        assert!(catalog.zones.unwrap().is_empty());
    }
}
