use parseapi::*;
use serde_json::{json, Value};

#[test]
fn response_models_24() {
    let rows: Vec<Value> =
        serde_json::from_str(include_str!("fixtures/models24-cases.json")).unwrap();
    for row in rows {
        let name = row["model"].as_str().unwrap();
        let data = row["body"].clone();
        let actual = match name {
            "Industry" => serde_json::from_value::<Naics>(data).map(|_| json!({})),
            "IndustrySearch" => {
                serde_json::from_value::<NaicsSearch>(data).map(|m| json!({"q":m.q}))
            }
            "Asn" => serde_json::from_value::<Asn>(data).map(|_| json!({})),
            "Ip" => serde_json::from_value::<Ip>(data).map(|m| json!({"asn":m.asn})),
            "Continent" => serde_json::from_value::<Continent>(data).map(|_| json!({})),
            "ContinentCountries" => {
                serde_json::from_value::<ContinentCountries>(data).map(|_| json!({}))
            }
            "Country" => serde_json::from_value::<Country>(data).map(|_| json!({})),
            "CountryStates" => serde_json::from_value::<CountryStates>(data).map(|_| json!({})),
            "State" => serde_json::from_value::<State>(data).map(|_| json!({})),
            "StateCounties" => serde_json::from_value::<StateCounties>(data).map(|_| json!({})),
            "County" => serde_json::from_value::<County>(data).map(|_| json!({})),
            "City" => serde_json::from_value::<City>(data).map(|m| json!({"level":m.level})),
            "CitySearch" => {
                serde_json::from_value::<CitySearch>(data).map(|m| json!({"next":m.next}))
            }
            "CityNearest" => {
                serde_json::from_value::<CityNearest>(data).map(|m| json!({"level":m.city.level}))
            }
            "CityList" => serde_json::from_value::<CityList>(data).map(|m| json!({"next":m.next})),
            "CityNearbyCoords" => {
                serde_json::from_value::<CityNearbyCoords>(data).map(|m| json!({"next":m.next}))
            }
            "CityNearby" => serde_json::from_value::<CityNearby>(data).map(|_| json!({})),
            "Postal" => serde_json::from_value::<Postal>(data).map(|_| json!({})),
            "PostalNearby" => serde_json::from_value::<PostalNearby>(data).map(|_| json!({})),
            "PostalDistance" => serde_json::from_value::<PostalDistance>(data).map(|_| json!({})),
            "Address" => serde_json::from_value::<Address>(data).map(|_| json!({})),
            "AddressSearch" => serde_json::from_value::<AddressSearch>(data).map(|_| json!({})),
            "Email" => serde_json::from_value::<Email>(data)
                .map(|m| json!({"status":m.status,"reason":m.reason})),
            "Card" => serde_json::from_value::<Card>(data).map(|_| json!({})),
            "Phone" => serde_json::from_value::<Phone>(data).map(|_| json!({})),
            "Carrier" => serde_json::from_value::<Carrier>(data).map(|_| json!({})),
            "Caller" => serde_json::from_value::<Caller>(data).map(|_| json!({})),
            "Hlr" => serde_json::from_value::<Hlr>(data)
                .map(|m| json!({"assigned":m.assigned,"reachable":m.reachable})),
            "CompanySearch" => {
                serde_json::from_value::<CompanySearch>(data).map(|m| json!({"next":m.next}))
            }
            "CompanyProfile" => {
                serde_json::from_value::<CompanyProfile>(data).map(|m| json!({"founded":m.founded}))
            }
            "Domain" => {
                let alternate: DomainResult = serde_json::from_value(data.clone()).unwrap();
                serde_json::from_value::<Domain>(data).map(|domain| {
                    assert_eq!(domain.registered, alternate.registered);
                    json!({"registered":domain.registered})
                })
            }
            "Dns" => serde_json::from_value::<Dns>(data).map(|_| json!({})),
            "Mx" => serde_json::from_value::<Mx>(data).map(|_| json!({})),
            "Useragent" => serde_json::from_value::<Useragent>(data)
                .map(|m| json!({"bot":m.bot,"mobile":m.mobile,"headless":m.headless})),
            "Currency" => serde_json::from_value::<Currency>(data).map(|_| json!({})),
            "CurrencyRate" => serde_json::from_value::<CurrencyRate>(data).map(|_| json!({})),
            "Language" => serde_json::from_value::<Language>(data).map(|_| json!({})),
            "TimeZones" => {
                serde_json::from_value::<TimeZones>(data).map(|m| json!({"datetime":m.datetime}))
            }
            "Time" => {
                serde_json::from_value::<Timezone>(data).map(|m| json!({"datetime":m.datetime}))
            }
            "Timezone" => {
                serde_json::from_value::<Timezone>(data).map(|m| json!({"datetime":m.datetime}))
            }
            "DateInfo" => serde_json::from_value::<DateInfo>(data).map(|_| json!({})),
            "Elevation" => serde_json::from_value::<Elevation>(data).map(|_| json!({})),
            "Point" => serde_json::from_value::<Point>(data).map(|_| json!({})),
            "Weather" => serde_json::from_value::<Weather>(data).map(|_| json!({})),
            "Emoji" => serde_json::from_value::<Emoji>(data).map(|_| json!({})),
            "EmojiSearch" => {
                serde_json::from_value::<EmojiSearch>(data).map(|m| json!({"next":m.next}))
            }
            "EmojiBrowse" => {
                serde_json::from_value::<EmojiBrowse>(data).map(|m| json!({"next":m.next}))
            }
            "EmojiCategories" => serde_json::from_value::<EmojiCategories>(data).map(|_| json!({})),
            "EmojiCatalog" => serde_json::from_value::<EmojiCatalog>(data).map(|_| json!({})),
            "EmojiConversion" => serde_json::from_value::<EmojiConversion>(data).map(|_| json!({})),
            "EmojiParse" => serde_json::from_value::<EmojiParse>(data).map(|_| json!({})),
            "HolidayYear" => serde_json::from_value::<HolidayYear>(data).map(|_| json!({})),
            "HolidayDate" => serde_json::from_value::<HolidayDate>(data)
                .map(|m| json!({"completeness":m.completeness})),
            "CityRelations" => {
                serde_json::from_value::<CityRelations>(data).map(|m| json!({"next":m.next}))
            }
            "CityDistance" => serde_json::from_value::<CityDistance>(data).map(|_| json!({})),
            "Name" => serde_json::from_value::<Name>(data).map(|_| json!({})),
            "Stack" => serde_json::from_value::<Stack>(data).map(|_| json!({})),
            "Company" => serde_json::from_value::<Company>(data).map(|_| json!({})),
            _ => panic!("Unknown response model {name}"),
        }
        .unwrap_or_else(|e| panic!("{name}/{}: {e}", row["mode"]));
        for (key, expected) in row["checks"].as_object().unwrap() {
            assert_eq!(&actual[key], expected, "{name}/{}/{key}", row["mode"]);
        }
    }
}
