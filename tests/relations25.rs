use parseapi::*;

#[test]
fn relations_25() {
    let profile: CompanyProfile = serde_json::from_str(r#"{"company":"co_23456789abc4","name":"Example Subsidiary","country":"US","website":null,"listings":[],"address":null,"parent":{"company":"co_23456789abc5"}}"#).unwrap();
    assert_eq!(profile.parent.unwrap().company, "co_23456789abc5");
    let point: Point = serde_json::from_str(r#"{"latitude":39.77,"longitude":-104.9,"county":"08031","county_name":"Denver","state":"CO","state_name":"Colorado","country":"US","country_name":"United States","timezone":"America/Denver","elevation":1610,"elevation_ft":5282,"nearest":{"name":"Denver","name_local":null,"type":"city","state":"CO","state_name":"Colorado","country":"US","country_name":"United States","latitude":39.76185,"longitude":-104.881105,"distance":1.85,"distance_mi":1.15,"city":"city_ccvrzq54e65m"},"electoral":{"code":"0801","name":"Congressional District 1","congress":119}}"#).unwrap();
    assert_eq!(point.nearest.unwrap().city.unwrap(), "city_ccvrzq54e65m");
    let location: TimeLocation = serde_json::from_str(r#"{"city":"city_ccvrzq54e65m","status":"resolved","name":"Denver","state":"CO","country":"US","latitude":39.76185,"longitude":-104.881105}"#).unwrap();
    assert_eq!(location.city.unwrap(), "city_ccvrzq54e65m");
    let carrier: Carrier = serde_json::from_str(r#"{"phone":"+14153755556","valid":true,"country":"US","national":null,"international":null,"type":"mobile","carrier":"T-Mobile US","burner":false,"city":"city_4zmfcrw4prz6","state":"CA","state_name":"California","city_name":"San Francisco"}"#).unwrap();
    assert_eq!(carrier.city_name.unwrap(), "San Francisco");

    let legacy: CompanyProfile = serde_json::from_str(r#"{"id":"co_23456789abc4","name":"Legacy","listings":[],"parent":"co_23456789abc5"}"#).unwrap();
    assert_eq!(legacy.company.as_deref(), Some("co_23456789abc4"));
    assert_eq!(legacy.parent.unwrap().company, "co_23456789abc5");
    let page: CityRelations = serde_json::from_str(r#"{"city_id":"city_ccvrzq54e65m","parent_id":"city_4zmfcrw4prz6","relationship":"siblings","coverage":"partial","cities":[]}"#).unwrap();
    assert_eq!(page.city.as_deref(), Some("city_ccvrzq54e65m"));
    assert_eq!(page.parent.unwrap().city, "city_4zmfcrw4prz6");
}
