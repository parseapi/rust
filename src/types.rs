//! Response types for the ParseAPI public API. Nullable fields are `Option`.
// Optional 2.2 detail belongs to its owning resource. Missing and null remain unknown.

use serde::Deserialize;

/// The API sends explicit nulls for some array fields. Treat null like missing.
fn null_default<'de, D, T>(deserializer: D) -> Result<T, D::Error>
where
	D: serde::Deserializer<'de>,
	T: Default + serde::Deserialize<'de>,
{
	Ok(Option::<T>::deserialize(deserializer)?.unwrap_or_default())
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct IpDeep {
	/// Approximate range location; ASN type is the origin network category.
	pub state_name: Option<String>,
	pub postal: Option<String>,
	pub latitude: Option<f64>,
	pub longitude: Option<f64>,
	pub timezone: Option<String>,
	pub network: Option<String>,
	pub asn_type: Option<String>,
	pub proxy: Option<bool>,
	pub state: Option<String>,
	pub city: Option<String>,
	pub registry: Option<String>,
	pub datacenter: Option<bool>,
	pub relay: Option<bool>,
	pub tor: Option<bool>,
	pub vpn: Option<bool>,
	pub provider: Option<String>,
	/// Present only when supported. County is qualified by the response country.
	#[serde(alias = "district")]
	pub county: Option<String>,
	#[serde(alias = "district_name")]
	pub county_name: Option<String>,
	pub census_division: Option<String>,
	pub census_region: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct Ip {
	pub map: Option<String>,
	pub city_name: Option<String>,
	pub state_name: Option<String>,
	pub postal: Option<String>,
	pub latitude: Option<f64>,
	pub longitude: Option<f64>,
	pub timezone: Option<String>,
	pub network: Option<String>,
	pub asn_type: Option<String>,
	pub proxy: Option<bool>,
	pub ip: String,
	pub country: Option<String>,
	pub country_name: Option<String>,
	pub continent: Option<String>,
	#[serde(default, deserialize_with = "ip_asn")]
	pub asn: Option<u32>,
	pub asn_name: Option<String>,
	pub state: Option<String>,
	pub city: Option<String>,
	pub registry: Option<String>,
	pub datacenter: Option<bool>,
	pub relay: Option<bool>,
	pub tor: Option<bool>,
	pub vpn: Option<bool>,
	pub provider: Option<String>,
	#[serde(alias = "district")]
	pub county: Option<String>,
	#[serde(alias = "district_name")]
	pub county_name: Option<String>,
	pub census_division: Option<String>,
	pub census_region: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct Continent {
	pub continent: String,
	pub name: Option<String>,
	pub region: Option<String>,
	pub subregion: Option<String>,
	pub population: Option<i64>,
	pub area: Option<f64>,
	pub emoji: Option<String>,
}

#[derive(Debug, Clone, Default)]
#[non_exhaustive]
pub struct ContinentCountryItem {
 pub country: Option<String>,
 pub name: Option<String>,
 pub flag: Option<String>,
 /// Legacy source adapter for the flag emoji.
 pub emoji: Option<String>,
 pub calling_code: Option<String>,
}
impl<'de> Deserialize<'de> for ContinentCountryItem {
 fn deserialize<D: serde::Deserializer<'de>>(decoder: D) -> Result<Self,D::Error> {
  #[derive(Default,Deserialize)] #[serde(default)]
  struct Wire { country:Option<String>, name:Option<String>, flag:Option<String>, calling_code:Option<String> }
  let mut value=serde_json::Value::deserialize(decoder)?;
  country_shape_alias(&mut value,"flag","emoji");
  let wire:Wire=serde_json::from_value(value).map_err(serde::de::Error::custom)?;
  Ok(Self{country:wire.country,name:wire.name,emoji:wire.flag.clone(),flag:wire.flag,calling_code:wire.calling_code})
 }
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct ContinentCountries {
	pub continent: String,
	#[serde(default, deserialize_with = "null_default")]
	pub countries: Vec<ContinentCountryItem>,
}







#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct CountryCapital {
	pub city: Option<String>, pub name:Option<String>, pub latitude:Option<f64>, pub longitude:Option<f64> }

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct CountryTax {
 pub name:Option<String>,
 /// Standard national reference percentage, not calculated tax due.
 pub rate:Option<f64>,
}

fn country_shape_alias(value:&mut serde_json::Value,current:&str,legacy:&str) {
 if let Some(row)=value.as_object_mut() {
  if !row.contains_key(current) { if let Some(old)=row.get(legacy).cloned(){row.insert(current.to_owned(),old);} }
 }
}

fn country_tax_shape(value:&mut serde_json::Value) {
 if let Some(row)=value.as_object_mut() {
  if row.get("tax").is_some_and(serde_json::Value::is_object){return;}
  if row.get("tax").is_some_and(serde_json::Value::is_string)||["tax_rate","tax_id_format","tax_id_regex"].iter().any(|key|row.contains_key(*key)) {
   let name=row.get("tax").cloned().unwrap_or(serde_json::Value::Null);
   let rate=row.get("tax_rate").cloned().unwrap_or(serde_json::Value::Null);
   row.insert("tax".into(),serde_json::json!({"name":name,"rate":rate}));
  }
 }
}

#[derive(Debug, Clone, Default)]
#[non_exhaustive]
pub struct Country {
 pub country: String,
 pub name: Option<String>,
 pub name_local: Option<String>,
 pub continent: Option<String>,
 pub currency: Option<String>,
 pub currency_name: Option<String>,
 pub currency_symbol: Option<String>,
 pub flag: Option<String>,
 pub calling_code: Option<String>,

 pub languages: Option<Vec<String>>,

 pub timezones: Option<Vec<String>>,

pub iso3: Option<String>,

pub numeric: Option<i32>,
 pub name_full: Option<String>,
 pub demonym: Option<String>,
 pub region: Option<String>,
 pub subregion: Option<String>,
 pub capital: Option<CountryCapital>,
 pub borders: Option<Vec<String>>,
 pub blocs: Option<Vec<String>>,
 /// Legacy source adapters; canonical properties are flag, name_full and capital.
 pub emoji:Option<String>, pub full_name:Option<String>,
 pub capital_lat:Option<f64>, pub capital_lon:Option<f64>,
	pub gdp: Option<f64>,
	pub gdp_per_capita: Option<f64>,
	pub population_growth: Option<f64>,
	pub urban_population: Option<f64>,
	pub internet_users: Option<f64>,
	pub population: Option<i64>,
	pub population_period: Option<String>,
	pub area: Option<f64>,
	pub land_area: Option<f64>,
	pub water_area: Option<f64>,
	pub coastline: Option<f64>,
	pub elevation: Option<f64>,
	pub lowest_point: Option<CountryElevationPoint>,
	pub highest_point: Option<CountryElevationPoint>,
	pub tld: Option<String>,
	pub tax: Option<CountryTax>,
	pub tax_rate: Option<f64>,
	pub tax_id_format: Option<String>,
	pub tax_id_regex: Option<String>,
	pub week_start: Option<String>,
	pub units: Option<String>,
	pub driving_side: Option<String>,
	pub plugs: Option<Vec<String>>,
	pub voltage: Option<i32>,
	pub frequency: Option<i32>,
	pub emergency: Option<CountryEmergency>,
	pub postal_format: Option<String>,
	pub postal_regex: Option<String>,
	pub ioc: Option<String>,
	pub fifa: Option<String>,
	pub plate: Option<String>,
	pub gdp_usd: Option<f64>,
	pub gdp_per_capita_usd: Option<f64>,
	pub population_growth_percent: Option<f64>,
	pub urban_population_percent: Option<f64>,
	pub internet_users_percent: Option<f64>,
	pub elevation_average: Option<f64>,
}
impl<'de> Deserialize<'de> for Country {
 fn deserialize<D: serde::Deserializer<'de>>(decoder: D) -> Result<Self, D::Error> {
  #[derive(Default, Deserialize)]
  #[serde(default)]
  struct Wire {
 country: String,
 name: Option<String>,
 name_local: Option<String>,
 continent: Option<String>,
 currency: Option<String>,
 currency_name: Option<String>,
 currency_symbol: Option<String>,
 flag: Option<String>,
 calling_code: Option<String>,
 #[serde(default, deserialize_with = "null_default")]
 languages: Option<Vec<String>>,

 timezones: Option<Vec<String>>,
 #[serde(rename = "iso_alpha3")]
iso3: Option<String>,
 #[serde(rename = "iso_numeric")]
numeric: Option<i32>,
 name_full: Option<String>,
 demonym: Option<String>,
 region: Option<String>,
 subregion: Option<String>,
 capital: Option<CountryCapital>,
 borders: Option<Vec<String>>,
 blocs: Option<Vec<String>>,
 /// Legacy source adapters; canonical properties are flag, name_full and capital.
 emoji:Option<String>, full_name:Option<String>,
 capital_lat:Option<f64>, capital_lon:Option<f64>,
	gdp: Option<f64>,
	gdp_per_capita: Option<f64>,
	population_growth: Option<f64>,
	urban_population: Option<f64>,
	internet_users: Option<f64>,
	population: Option<i64>,
	population_period: Option<String>,
	area: Option<f64>,
	land_area: Option<f64>,
	water_area: Option<f64>,
	coastline: Option<f64>,
	elevation: Option<f64>,
	lowest_point: Option<CountryElevationPoint>,
	highest_point: Option<CountryElevationPoint>,
	tld: Option<String>,
	tax: Option<CountryTax>,
	tax_rate: Option<f64>,
	tax_id_format: Option<String>,
	tax_id_regex: Option<String>,
	week_start: Option<String>,
	units: Option<String>,
	driving_side: Option<String>,
	plugs: Option<Vec<String>>,
	voltage: Option<i32>,
	frequency: Option<i32>,
	emergency: Option<CountryEmergency>,
	postal_format: Option<String>,
	postal_regex: Option<String>,
	ioc: Option<String>,
	fifa: Option<String>,
	plate: Option<String>,
	gdp_usd: Option<f64>,
	gdp_per_capita_usd: Option<f64>,
	population_growth_percent: Option<f64>,
	urban_population_percent: Option<f64>,
	internet_users_percent: Option<f64>,
	elevation_average: Option<f64>,
  }
  let mut value = serde_json::Value::deserialize(decoder)?;
  country_shape_alias(&mut value,"iso_alpha3","iso3");
  country_shape_alias(&mut value,"iso_numeric","numeric");
  let wire: Wire = serde_json::from_value(value).map_err(serde::de::Error::custom)?;
  Ok(Self {country: wire.country, name: wire.name, name_local: wire.name_local, continent: wire.continent, currency: wire.currency, currency_name: wire.currency_name, currency_symbol: wire.currency_symbol, flag: wire.flag, calling_code: wire.calling_code, languages: wire.languages, timezones: wire.timezones, iso3: wire.iso3, numeric: wire.numeric, name_full: wire.name_full, demonym: wire.demonym, region: wire.region, subregion: wire.subregion, capital: wire.capital, borders: wire.borders, blocs: wire.blocs, emoji: wire.emoji, full_name: wire.full_name, capital_lat: wire.capital_lat, capital_lon: wire.capital_lon, gdp: wire.gdp, gdp_per_capita: wire.gdp_per_capita, population_growth: wire.population_growth, urban_population: wire.urban_population, internet_users: wire.internet_users, population: wire.population, population_period: wire.population_period, area: wire.area, land_area: wire.land_area, water_area: wire.water_area, coastline: wire.coastline, elevation: wire.elevation, lowest_point: wire.lowest_point, highest_point: wire.highest_point, tld: wire.tld, tax: wire.tax, tax_rate: wire.tax_rate, tax_id_format: wire.tax_id_format, tax_id_regex: wire.tax_id_regex, week_start: wire.week_start, units: wire.units, driving_side: wire.driving_side, plugs: wire.plugs, voltage: wire.voltage, frequency: wire.frequency, emergency: wire.emergency, postal_format: wire.postal_format, postal_regex: wire.postal_regex, ioc: wire.ioc, fifa: wire.fifa, plate: wire.plate, gdp_usd: wire.gdp_usd, gdp_per_capita_usd: wire.gdp_per_capita_usd, population_growth_percent: wire.population_growth_percent, urban_population_percent: wire.urban_population_percent, internet_users_percent: wire.internet_users_percent, elevation_average: wire.elevation_average})
 }
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct CountryStateItem {
	pub state: Option<String>,
	pub name: Option<String>,
	#[serde(rename = "type")]
	pub kind: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct CountryStates {
	pub country: String,
	#[serde(default, deserialize_with = "null_default")]
	pub states: Vec<CountryStateItem>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct StateCapital {
	pub city: Option<String>,
	pub name: Option<String>,
	pub latitude: Option<f64>,
	pub longitude: Option<f64>,
}

#[derive(Debug, Clone, Default)]
#[non_exhaustive]
pub struct State {
	pub state: String,
	pub name: Option<String>,
	pub name_local: Option<String>,
	pub kind: Option<String>,
	pub country: Option<String>,
	pub country_name: Option<String>,
	pub latitude: Option<f64>,
	pub longitude: Option<f64>,

 pub timezones: Option<Vec<String>>,

 pub iso_code: Option<String>,
 /// Legacy native read adapter. New code should read iso_code.
 pub iso: Option<String>,
 pub iso_3166_2:Option<String>,
	pub fips: Option<String>,
	pub area_codes: Option<Vec<String>>,
	pub capital: Option<StateCapital>,
	pub population:Option<i64>,
	pub population_period:Option<String>,
	pub area:Option<f64>,
	pub tax:Option<StateTax>,
	pub tax_rate:Option<f64>,
}
impl<'de> Deserialize<'de> for State {
 fn deserialize<D: serde::Deserializer<'de>>(decoder: D) -> Result<Self, D::Error> {
  #[derive(Default, Deserialize)]
  #[serde(default)]
  struct Wire {
	state: String,
	name: Option<String>,
	name_local: Option<String>,
	kind: Option<String>,
	country: Option<String>,
	country_name: Option<String>,
	latitude: Option<f64>,
	longitude: Option<f64>,
	#[serde(default, deserialize_with = "null_default")]
 timezones: Option<Vec<String>>,
 iso_code: Option<String>,
	fips: Option<String>,
	area_codes: Option<Vec<String>>,
	capital: Option<StateCapital>,
	population:Option<i64>,
	population_period:Option<String>,
	area:Option<f64>,
	tax:Option<StateTax>,
	tax_rate:Option<f64>,
  }
  let mut value = serde_json::Value::deserialize(decoder)?;
  country_shape_alias(&mut value,"iso_code","iso_subdivision");
  country_shape_alias(&mut value,"iso_code","iso");
  country_shape_alias(&mut value,"iso_code","iso_3166_2");
  let wire: Wire = serde_json::from_value(value).map_err(serde::de::Error::custom)?;
  Ok(Self {state: wire.state, name: wire.name, name_local: wire.name_local, kind: wire.kind, country: wire.country, country_name: wire.country_name, latitude: wire.latitude, longitude: wire.longitude, timezones: wire.timezones, iso: wire.iso_code.clone(), iso_3166_2: wire.iso_code.clone(), iso_code: wire.iso_code, fips: wire.fips, area_codes: wire.area_codes, capital: wire.capital, population: wire.population, population_period: wire.population_period, area: wire.area, tax: wire.tax, tax_rate: wire.tax_rate})
 }
}




#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct StateCountyItem {
	#[serde(alias = "district")]
	pub county: Option<String>,
	pub iso_code: Option<String>,
	pub name: Option<String>,
	#[serde(rename = "type")]
	pub kind: Option<String>,
	pub population: Option<i64>,
	#[serde(skip)]
	pub population_period: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct StateCounties {
	pub state: String,
	pub state_name: Option<String>,
	pub country: Option<String>,
	pub country_name: Option<String>,
	#[serde(default, deserialize_with = "null_default")]
	#[serde(alias = "districts")]
	pub counties: Vec<StateCountyItem>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct County {
	#[serde(alias = "district")]
	pub county: Option<String>,
	pub iso_code: Option<String>,
	pub name: Option<String>,
	#[serde(rename = "type")]
	pub kind: Option<String>,
	pub state: Option<String>,
	pub state_name: Option<String>,
	pub country: Option<String>,
	pub country_name: Option<String>,
	pub latitude: Option<f64>,
	pub longitude: Option<f64>,
	#[serde(default, deserialize_with = "null_default")]
	pub timezones: Option<Vec<String>>,
	pub population: Option<i64>,
	#[serde(skip)]
	pub population_period: Option<String>,
	pub area: Option<f64>,
	pub land_area: Option<f64>,
	pub water_area: Option<f64>,
	pub seat: Option<CountySeat>,
	pub property_tax: Option<PropertyTax>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct City {
	pub map: Option<String>,
	#[serde(alias = "id")]
	pub city: Option<String>,
	pub name_romanized: Option<String>,
	pub romanization_language: Option<String>,
	pub r#match: Option<CityMatch>,
	pub name: Option<String>,
	pub name_local: Option<String>,
	#[serde(rename = "type")]
	pub kind: Option<String>,
	pub state: Option<String>,
	pub state_name: Option<String>,
	#[serde(alias = "district")]
	pub county: Option<String>,
	#[serde(alias = "district_name")]
	pub county_name: Option<String>,
	pub country: Option<String>,
	pub country_name: Option<String>,
	pub latitude: Option<f64>,
	pub longitude: Option<f64>,
	pub timezone: Option<String>,
	/// Minted parse id (`city_` + 12 chars). Stable pin via `/city/id/{id}`.

	/// Present when hierarchy is requested; missing and null remain unknown.
	pub grain: Option<String>,
	pub parent: Option<CityParent>,
	pub capital_of: Option<String>,
	pub elevation: Option<f64>,
	pub elevation_ft: Option<f64>,
	pub population: Option<i64>,
	#[serde(skip)]
	pub population_period: Option<String>,
	pub population_observed_on: Option<String>,
	pub population_basis: Option<String>,
	pub area: Option<f64>,
	pub land_area: Option<f64>,
	pub water_area: Option<f64>,
	pub level: Option<String>,
}

/// A [`City`] plus the distance from the query point.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct CityNearest {
	#[serde(flatten)]
	place: City,
	pub distance: f64,
	pub distance_mi: f64,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct CitySearch {
	pub q: String,
	pub r#match: Option<String>,
	pub country: Option<String>,
	pub state: Option<String>,
	#[serde(default, deserialize_with = "null_default")]
	pub cities: Vec<City>,
	pub next_cursor: Option<String>,
	pub next: Option<String>,
	pub level: Option<String>,
	pub r#type: Option<String>,
	pub aliases: Option<bool>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct CityNearby {
	pub city_name: Option<String>,
	pub city: Option<String>,
	pub state: Option<String>,
	pub country: Option<String>,
	pub radius: f64,
	pub unit: String,
	#[serde(default, deserialize_with = "null_default")]
	pub nearby: Vec<CityNearest>,
	pub next_cursor: Option<String>,
	pub next: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct PostalMetro {
	pub code: String,
	pub name: String,
	pub r#type: String,
	/// Fraction of ZIP addresses; category shares are measured independently.
	pub share: Option<f64>,
	pub residential_share: Option<f64>,
	pub business_share: Option<f64>,
	pub other_share: Option<f64>,
	pub share_percent: Option<f64>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct PostalLocality {
	pub city: Option<String>,
	pub city_name: Option<String>,
	pub state: String,
	pub state_name: String,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct Postal {
	pub map: Option<String>,
	pub postal: String,
	pub city: Option<String>,
	pub city_name: Option<String>,
	#[serde(alias = "city_local")]
	pub city_name_local: Option<String>,
	/// None is unknown. An empty list has no eligible choices. One choice does not imply city.
	pub localities: Option<Vec<PostalLocality>>,
	#[serde(alias = "district")]
	pub county: Option<String>,
	#[serde(alias = "district_name")]
	pub county_name: Option<String>,
	#[serde(alias = "district_name_local")]
	pub county_name_local: Option<String>,
	pub state: Option<String>,
	pub state_name: Option<String>,
	pub state_name_local: Option<String>,
	pub country: String,
	pub country_name: Option<String>,
	pub latitude: Option<f64>,
	pub longitude: Option<f64>,
	pub timezone: Option<String>,

	/// Open ZIP type, including future values. None is unknown or absent.
	pub r#type: Option<String>,
	pub elevation: Option<f64>,
	pub elevation_ft: Option<f64>,
	pub population: Option<i64>,
	#[serde(skip)]
	pub population_period: Option<String>,
	pub area: Option<f64>,
	pub land_area: Option<f64>,
	pub water_area: Option<f64>,
	pub currency: Option<String>,
	pub neighbors: Option<Vec<String>>,
	pub metros: Option<Vec<PostalMetro>>,
	pub property_tax: Option<PostalPropertyTax>,
	pub tax: Option<PostalTax>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct PostalNearbyItem {
	pub map: Option<String>,
	pub postal: String,
	pub city: Option<String>,
	pub city_name: Option<String>,
	pub state: Option<String>,
	pub country: String,
	pub distance: f64,
	pub distance_mi: f64,
	pub metros: Option<Vec<PostalMetro>>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct PostalNearby {
	pub postal: String,
	pub country: String,
	pub radius: f64,
	pub unit: String,
	#[serde(default, deserialize_with = "null_default")]
	pub nearby: Vec<PostalNearbyItem>,
	pub metros: Option<Vec<PostalMetro>>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct PostalDistanceEnd {
	pub postal: String,
	pub city: Option<String>,
	pub city_name: Option<String>,
	pub metros: Option<Vec<PostalMetro>>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct PostalDistance {
	pub country: String,
	pub from: PostalDistanceEnd,
	pub to: PostalDistanceEnd,
	pub distance: f64,
	pub distance_mi: f64,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct EmailDeep {
	/// Suggested first name. Not a verified identity.
	pub first_name: Option<String>,
	pub no_reply: Option<bool>,
	pub tag: Option<String>,
	pub mail_provider: Option<String>,
	pub deliverable: Option<bool>,
	pub catchall: Option<bool>,
	/// Mailbox status: deliverable, undeliverable or risky. Null when unavailable.
	pub status: Option<String>,
	/// Why the address received this result, such as mailbox_full or mailbox_not_found. Null when unavailable.
	pub reason: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct Email {
	pub email: String,
	pub valid: bool,
	pub free: bool,
	pub domain: Option<String>,
	pub domain_type: Option<String>,
	pub domain_valid: Option<bool>,
	pub role: bool,
	pub disposable: bool,

	pub didyoumean: Option<String>,
	pub first_name: Option<String>,
	pub no_reply: Option<bool>,
	pub tag: Option<String>,
	pub mail_provider: Option<String>,
	pub deliverable: Option<bool>,
	pub catchall: Option<bool>,
	pub status: Option<String>,
	pub reason: Option<String>,
}























































#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct Phone {
	pub phone: Option<String>,
	pub valid: bool,
	pub country: Option<String>,
	/// What the numbering plan can see: mobile, landline, toll_free, unknown. Never voip.
	#[serde(rename = "type")]
	pub kind: Option<String>,
	pub national: Option<String>,
	pub international: Option<String>,
	pub state: Option<String>,
	pub state_name: Option<String>,
	pub timezone: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct Carrier {
	pub city_name: Option<String>,
	pub phone: Option<String>,
	pub valid: bool,
	pub country: Option<String>,
	/// The network's word, including voip.
	#[serde(rename = "type")]
	pub kind: Option<String>,
	/// Current carrier display name. None when the probe had no answer.
	pub carrier: Option<String>,
	pub national: Option<String>,
	pub international: Option<String>,
	pub timezone: Option<String>,
	/// Carrier is a known burner number app. None when carrier is unknown.
	pub burner: Option<bool>,
	pub city: Option<String>,
	pub state: Option<String>,
	pub state_name: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct Caller {
	pub phone: Option<String>,
	pub valid: bool,
	pub country: Option<String>,
	#[serde(rename = "type")]
	pub kind: Option<String>,
	pub national: Option<String>,
	pub international: Option<String>,
	pub state: Option<String>,
	pub state_name: Option<String>,
	pub timezone: Option<String>,
	/// CNAM record verbatim (all-caps telco artifact). None when no record or outside NANP.
	pub caller: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct Hlr {
	pub phone: Option<String>,
	pub valid: bool,
	pub country: Option<String>,
	#[serde(rename = "type")]
	pub kind: Option<String>,
	pub national: Option<String>,
	pub international: Option<String>,
	pub state: Option<String>,
	pub state_name: Option<String>,
	pub timezone: Option<String>,
	/// Assigned to a subscriber at the last check.
	pub live: Option<bool>,
	/// Handset reachable at the last check. None means unconfirmed, never no.
	pub connected: Option<bool>,
	pub roaming: Option<bool>,
	pub roaming_network: Option<String>,
	pub roaming_country: Option<String>,
	pub network: Option<String>,
	pub original_network: Option<String>,
	pub mcc: Option<String>,
	pub mnc: Option<String>,
	pub assigned: Option<bool>,
	pub reachable: Option<bool>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct MxRecord {
	pub priority: i32,
	pub host: String,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct StackTechnology {
	pub technology: String,
	pub name: String,
	pub version: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct Stack {
	pub domain: String,
	pub url: String,
	pub checked_at: Option<String>,
	pub cms: Option<Vec<StackTechnology>>,
	pub servers: Option<Vec<StackTechnology>>,
	pub frameworks: Option<Vec<StackTechnology>>,
	pub ecommerce: Option<Vec<StackTechnology>>,
	pub analytics: Option<Vec<StackTechnology>>,
	pub chat: Option<Vec<StackTechnology>>,
	pub payments: Option<Vec<StackTechnology>>,
	pub hosting: Option<Vec<StackTechnology>>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct DomainRegistration {
	pub created: Option<String>,
	pub updated: Option<String>,
	pub expires: Option<String>,
	pub registrar: Option<String>,
	pub status: Option<Vec<String>>,
	/// None means signing evidence is unknown.
	pub dnssec: Option<bool>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct DomainDeep {
	pub registration: Option<DomainRegistration>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct Domain {
	pub domain: String,
	/// Some(true) means unregistered, Some(false) registered, None unknown.
	pub available: Option<bool>,
	pub registration: Option<DomainRegistration>,
	pub registered: Option<bool>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct Asn {
	pub asn: u32,
	pub name: Option<String>,
	pub country: Option<String>,
	pub country_name: Option<String>,
}


/// Network identity. None means unknown or ambiguous.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct Card {
	pub bin: String,
	pub brand: Option<String>,
	pub brand_name: Option<String>,
	pub logo: String,
	pub prefix: Option<String>,
	pub issuer: Option<String>,
	pub country: Option<String>,
	pub prepaid: Option<bool>,
}

/// Optional recorded issuer data. None fields mean unknown.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct CardDeep {
	pub prefix: Option<String>,
	pub issuer: Option<String>,
	pub country: Option<String>,
	pub r#type: Option<String>,
	pub prepaid: Option<bool>,
}

/// A published DNS record. Value retains DNS presentation syntax, including TXT quoting.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct DnsRecord {
	pub name: String,
	pub r#type: String,
	pub ttl: u32,
	pub value: String,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct Dns {
	pub domain: String,
	#[serde(default, deserialize_with = "null_default")]
	pub records: Vec<DnsRecord>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct Mx {
	pub domain: String,
	#[serde(default, deserialize_with = "null_default")]
	pub mx: Vec<MxRecord>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct UseragentClient {
	pub icon: Option<String>,
	pub name: Option<String>,
	#[serde(rename = "type")]
	pub kind: Option<String>,
	pub version: Option<String>,
	pub category: Option<String>,
	pub vendor: Option<String>,
	pub url: Option<String>,
	pub engine: Option<UseragentEngineDeep>,
	pub brands: Vec<UseragentBrowserBrand>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct UseragentDeviceDeep {
	pub brand_icon: Option<String>,
	pub icon: Option<String>,
	pub architecture: Option<String>,
	#[serde(rename = "type")]
	pub kind: Option<String>,
	pub brand: Option<String>,
	pub model: Option<String>,
	pub cpu: Option<String>,
	pub touchscreen: Option<bool>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct UseragentOsDeep {
	pub icon: Option<String>,
	pub name: Option<String>,
	pub version: Option<String>,
	pub platform: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct UseragentBrowserBrand {
	pub brand: String,
	pub version: String,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct UseragentBrowserDeep {
	pub name: Option<String>,
	pub version: Option<String>,
	#[serde(rename = "type")]
	pub kind: Option<String>,
	#[serde(default, deserialize_with = "null_default")]
	pub brands: Vec<UseragentBrowserBrand>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct UseragentEngineDeep {
	pub icon: Option<String>,
	pub name: Option<String>,
	pub version: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct UseragentDeep {
	pub device: Option<UseragentDeviceDeep>,
	pub os: Option<UseragentOsDeep>,
	pub browser: Option<UseragentBrowserDeep>,
	pub engine: Option<UseragentEngineDeep>,
	pub headless: Option<bool>,
	pub ai: Option<bool>,
	pub bot: Option<serde_json::Value>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct Useragent {
	pub client: Option<UseragentClient>,
	pub useragent: String,
	pub device: Option<UseragentDeviceDeep>,
	pub os: Option<UseragentOsDeep>,
	pub browser: Option<UseragentBrowserDeep>,
	pub bot: bool,
	pub mobile: bool,
	pub engine: Option<UseragentEngineDeep>,
	pub headless: Option<bool>,
	pub ai: Option<bool>,
	pub bot_details: Option<serde_json::Value>,
}


/// One language by BCP 47 shortest code or ISO 639-3. Codes are lowercase.
#[derive(Debug, Clone, Default)]
#[non_exhaustive]
pub struct Language {
	pub language: String,
	pub name: Option<String>,
	pub name_local: Option<String>,
	pub script: Option<String>,
	pub direction: String,

pub iso3: Option<String>,
	pub countries: Option<Vec<String>>,
	
}
impl<'de> Deserialize<'de> for Language {
 fn deserialize<D: serde::Deserializer<'de>>(decoder: D) -> Result<Self, D::Error> {
  #[derive(Default, Deserialize)]
  #[serde(default)]
  struct Wire {
	language: String,
	name: Option<String>,
	name_local: Option<String>,
	script: Option<String>,
	direction: String,

	#[serde(rename = "iso_alpha3")]
iso3: Option<String>,
	countries: Option<Vec<String>>,
	
  }
  let mut value = serde_json::Value::deserialize(decoder)?;
  country_shape_alias(&mut value,"iso_alpha3","iso3");
  let wire: Wire = serde_json::from_value(value).map_err(serde::de::Error::custom)?;
  Ok(Self {language: wire.language, name: wire.name, name_local: wire.name_local, script: wire.script, direction: wire.direction, iso3: wire.iso3, countries: wire.countries})
 }
}




/// A parsed person name. Junk input returns valid false, never an error.
/// Gender comes from dictionary data and is None when the data does not decide.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct Name {
	pub name: String,
	pub valid: bool,
	pub prefix: Option<String>,
	pub first: Option<String>,
	pub middle: Option<String>,
	pub last: Option<String>,
	pub suffix: Option<String>,
	pub gender: Option<String>,
	pub salutation: Option<String>,
	pub short: Option<String>,
	pub directory: Option<String>,
	pub initials: Option<String>,
}


#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct TimezoneNextDst {
	#[serde(alias = "at")]
	pub datetime: String,
	pub dst: bool,
	pub offset: String,
	pub abbreviation: Option<String>,
}

/// Local clock and timezone facts. Missing clock fields remain unknown.
pub type Time = Timezone;

/// Serving timezone IDs and their pinned rule edition.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct TimeZones {
	pub timezone_database_version: String,
	pub timezones: Option<Vec<String>>,
	#[serde(alias = "at")]
	pub datetime: Option<String>,
	pub zones: Option<Vec<TimeZoneEntry>>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct Timezone {
	pub location: Option<TimeLocation>,
	pub timezone: Option<String>,
	pub abbreviation: Option<String>,
	pub offset: Option<String>,
	pub dst: Option<bool>,
	pub latitude: Option<f64>,
	pub longitude: Option<f64>,
	#[serde(alias = "at")]
	pub datetime: Option<String>,
	pub unix: Option<i64>,
	#[serde(default, deserialize_with = "time_destinations")]
	pub to: Option<Vec<TimezoneConversionTarget>>,
	pub targets: Option<Vec<TimezoneConversionTarget>>,
	pub standard_offset: Option<String>,
	pub standard_offset_seconds: Option<i32>,
	pub dst_offset_seconds: Option<i32>,
	pub season: Option<TimeSeason>,
	pub timezone_database_version: Option<String>,
	pub resolution: Option<TimeResolution>,
	pub name: Option<String>,
	pub offset_seconds: Option<i32>,
	pub offset_minutes: Option<i32>,
	pub next_dst: Option<TimezoneNextDst>,
}

/// Calendar facts for a date. Calendar fields are None when valid is false.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct DateInfo {
	pub date: String,
	pub valid: bool,
	pub unix: Option<i64>,
	pub to: Option<String>,
	pub days: Option<i32>,
	pub year: Option<i32>,
	pub month: Option<i32>,
	pub month_name: Option<String>,
	pub day: Option<i32>,
	pub weekday: Option<i32>,
	pub weekday_name: Option<String>,
	pub week: Option<i32>,
	pub week_year: Option<i32>,
	pub day_of_year: Option<i32>,
	pub quarter: Option<i32>,
	pub leap: Option<bool>,
	pub days_in_month: Option<i32>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct Holiday {
	pub date: String,
	pub name: String,
	pub name_local: Option<String>,
	/// "public" for an official day off, "observance" for cultural days.
	#[serde(rename = "type")]
	pub kind: String,
	pub regions: Option<Vec<String>>,
	pub substitute: bool,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct HolidayYear {
	pub country: String,
	pub year: i32,
	#[serde(default, deserialize_with = "null_default")]
	pub holidays: Vec<Holiday>,
	pub month: Option<i32>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct HolidayDate {
	pub country: String,
	pub date: String,
	pub holiday: Option<Holiday>,
	pub holidays: Vec<Holiday>,
	pub completeness: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct Elevation {
	pub latitude: f64,
	pub longitude: f64,
	pub elevation: Option<f64>,
	pub elevation_ft: Option<f64>,
	pub resolution: Option<f64>,
}

/// The supported electoral district at the requested point.
#[derive(Debug, Clone, Default, Deserialize)]
#[non_exhaustive]
pub struct PointElectoral {
	/// Electoral district code string; preserves leading zeros.
	pub code: String,
	pub name: Option<String>,
	pub congress: Option<i32>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct PointDeep {
	#[serde(alias = "city")]
	pub nearest: Option<PointCity>,
	pub elevation: Option<f64>,
	/// None for unsupported points and older responses.
	pub electoral: Option<PointElectoral>,
	pub elevation_ft: Option<f64>,
	pub resolution: Option<f64>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct Point {
	#[serde(alias = "city")]
	pub nearest: Option<PointCity>,
	pub latitude: f64,
	pub longitude: f64,
	pub country: Option<String>,
	pub country_name: Option<String>,
	pub state: Option<String>,
	pub state_name: Option<String>,
	#[serde(alias = "district")]
	pub county: Option<String>,
	#[serde(alias = "district_name")]
	pub county_name: Option<String>,

	pub timezone: Option<String>,
	pub elevation: Option<f64>,
	pub electoral: Option<PointElectoral>,
	pub elevation_ft: Option<f64>,
	pub resolution: Option<f64>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct WeatherForecastPeriod {
	pub name: String,
	pub start: Option<String>,
	pub end: Option<String>,
	pub daytime: Option<bool>,
	pub temperature: Option<f64>,
	pub temperature_f: Option<f64>,
	pub precipitation_chance: Option<f64>,
	pub wind_speed: Option<f64>,
	pub wind_speed_mph: Option<f64>,
	pub wind_direction: Option<f64>,
	pub condition: Option<String>,
	pub condition_name: Option<String>,
	pub condition_emoji: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct WeatherAlert {
	pub event: String,
	pub severity: Option<String>,
	pub urgency: Option<String>,
	pub headline: Option<String>,
	pub onset: Option<String>,
	pub expires: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct WeatherHour {
	pub at: Option<String>,
	pub daytime: Option<bool>,
	pub temperature: Option<f64>,
	pub temperature_f: Option<f64>,
	pub humidity: Option<f64>,
	pub precipitation_chance: Option<f64>,
	pub wind_speed: Option<f64>,
	pub wind_speed_mph: Option<f64>,
	pub wind_direction: Option<f64>,
	pub condition: Option<String>,
	pub condition_name: Option<String>,
	pub condition_emoji: Option<String>,
	pub feels_like: Option<f64>,
	pub feels_like_f: Option<f64>,
	pub wind_gust: Option<f64>,
	pub wind_gust_mph: Option<f64>,
}

#[derive(Debug, Clone, Default)]
#[non_exhaustive]
pub struct WeatherMinute {
	pub at: Option<String>,
	pub precipitation_rate: Option<f64>,
	pub precipitation_rate_in: Option<f64>,
	pub precipitation_type: Option<String>,
}

impl<'de> Deserialize<'de> for WeatherMinute {
	fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
		// Missing canonical keys can read older payloads; explicit null stays unknown.
		fn present_rate<'de, D: serde::Deserializer<'de>>(deserializer: D) -> Result<Option<Option<f64>>, D::Error> {
			Option::<f64>::deserialize(deserializer).map(Some)
		}
		#[derive(Default, Deserialize)]
		#[serde(default)]
		struct Wire {
			at: Option<String>,
			#[serde(deserialize_with = "present_rate")]
			precipitation_rate: Option<Option<f64>>,
			#[serde(deserialize_with = "present_rate")]
			precipitation_rate_in: Option<Option<f64>>,
			precipitation: Option<f64>,
			precipitation_in: Option<f64>,
			#[serde(rename = "type")]
			precipitation_type: Option<String>,
		}
		let wire = Wire::deserialize(deserializer)?;
		Ok(Self {
			at: wire.at,
			precipitation_rate: wire.precipitation_rate.unwrap_or(wire.precipitation),
			precipitation_rate_in: wire.precipitation_rate_in.unwrap_or(wire.precipitation_in),
			precipitation_type: wire.precipitation_type,
		})
	}
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct WeatherDay {
	pub date: Option<String>,
	pub high: Option<f64>,
	pub high_f: Option<f64>,
	pub low: Option<f64>,
	pub low_f: Option<f64>,
	pub precipitation_chance: Option<f64>,
	pub condition: Option<String>,
	pub condition_name: Option<String>,
	pub condition_emoji: Option<String>,
	pub sunrise: Option<String>,
	pub sunset: Option<String>,
	pub moon_phase: Option<String>,
	pub moon_phase_name: Option<String>,
	pub moon_phase_emoji: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct WeatherDeep {
	/// None means unavailable or absent; Some(empty) is a known empty result.
	pub forecast: Option<Vec<WeatherForecastPeriod>>,
	/// None means unavailable or absent; Some(empty) is a known empty result.
	pub alerts: Option<Vec<WeatherAlert>>,
	/// None means unavailable or absent; Some(empty) is a known empty result.
	pub minutes: Option<Vec<WeatherMinute>>,
	/// None means unavailable or absent; Some(empty) is a known empty result.
	pub hours: Option<Vec<WeatherHour>>,
	/// None means unavailable or absent; Some(empty) is a known empty result.
	pub days: Option<Vec<WeatherDay>>,
	pub air: Option<WeatherAir>,
	pub history: Option<WeatherHistory>,
	pub current: Option<WeatherCurrentDeep>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct WeatherCurrent {
	pub temperature: Option<f64>,
	pub temperature_f: Option<f64>,
	pub feels_like: Option<f64>,
	pub feels_like_f: Option<f64>,
	pub humidity: Option<f64>,
	pub wind_speed: Option<f64>,
	pub wind_speed_mph: Option<f64>,
	pub wind_direction: Option<f64>,
	pub condition: Option<String>,
	pub condition_name: Option<String>,
	pub condition_emoji: Option<String>,
	pub observed_at: Option<String>,
	pub dewpoint: Option<f64>,
	pub dewpoint_f: Option<f64>,
	pub wind_gust: Option<f64>,
	pub wind_gust_mph: Option<f64>,
	pub pressure: Option<f64>,
	pub pressure_inhg: Option<f64>,
	pub visibility: Option<f64>,
	pub visibility_mi: Option<f64>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct WeatherStation {
	pub id: String,
	pub name: Option<String>,
	pub distance: Option<f64>,
	pub distance_mi: Option<f64>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct Weather {
	pub latitude: f64,
	pub longitude: f64,
	pub current: WeatherCurrent,
	pub station: Option<WeatherStation>,
	pub forecast: Option<Vec<WeatherForecastPeriod>>,
	pub alerts: Option<Vec<WeatherAlert>>,
	pub minutes: Option<Vec<WeatherMinute>>,
	pub hours: Option<Vec<WeatherHour>>,
	pub days: Option<Vec<WeatherDay>>,
	pub air: Option<WeatherAir>,
	pub history: Option<WeatherHistory>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct EmojiSkin {
	pub emoji: String,
	pub tone: String,
	pub unicode: Option<String>,
	pub hex: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct Emoji {
	pub emoji: String,
	pub name: Option<String>,
	#[serde(default, deserialize_with = "null_default")]
	pub shortcodes: Vec<String>,
	pub category: Option<String>,
	pub artwork: Option<std::collections::HashMap<String, EmojiArtwork>>,
	pub subcategory: Option<String>,
	pub base: Option<String>,
	pub variants: Option<Vec<EmojiVariant>>,
	pub codepoints: Option<Vec<String>>,
	pub hex: Option<String>,
	pub status: Option<String>,
	pub version: Option<String>,
	pub keywords: Option<Vec<String>>,
	pub skins: Option<Vec<EmojiSkin>>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct EmojiSearch {
	pub total: Option<u32>,
	pub next_offset: Option<u32>,
	pub q: String,
	#[serde(default, deserialize_with = "null_default")]
	pub emojis: Vec<Emoji>,
	pub next: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct TimezoneConversionTarget {
	pub timezone: String,
	pub abbreviation: Option<String>,
	pub offset: String,
	pub dst: bool,
	#[serde(alias = "at")]
	pub datetime: String,
	pub unix: Option<i64>,
	pub name: Option<String>,
	pub offset_seconds: Option<i32>,
	pub offset_minutes: Option<i32>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct WeatherAir {
	pub aqi: Option<f64>,
	pub aqi_name: Option<String>,
	pub pm2_5: Option<f64>,
	pub pm10: Option<f64>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct WeatherHistory {
	pub date: String,
	pub high: Option<f64>,
	pub high_f: Option<f64>,
	pub low: Option<f64>,
	pub low_f: Option<f64>,
	pub precipitation: Option<f64>,
	pub precipitation_in: Option<f64>,
	pub wind_max: Option<f64>,
	pub wind_max_mph: Option<f64>,
	pub sunrise: Option<String>,
	pub sunset: Option<String>,
	pub moon_phase: Option<String>,
	pub moon_phase_name: Option<String>,
	pub moon_phase_emoji: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct Address {
	pub city_name: Option<String>,
	pub address: Option<String>,
	pub valid: bool,
	pub registered: Option<bool>,
	pub number: Option<String>,
	pub street: Option<String>,
	pub unit: Option<String>,
	pub city: Option<String>,
	#[serde(alias = "district")]
	pub county: Option<String>,
	#[serde(alias = "district_name")]
	pub county_name: Option<String>,
	pub state: Option<String>,
	pub state_name: Option<String>,
	pub postal: Option<String>,
	pub country: Option<String>,
	pub country_name: Option<String>,
	pub latitude: Option<f64>,
	pub longitude: Option<f64>,
	pub electoral: Option<PointElectoral>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct AddressSuggestion {
	pub city_name: Option<String>,
	pub address: String,
	pub number: Option<String>,
	pub street: Option<String>,
	pub unit: Option<String>,
	pub city: Option<String>,
	pub state: Option<String>,
	pub postal: Option<String>,
	pub latitude: Option<f64>,
	pub longitude: Option<f64>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct AddressSearch {
	pub city_name: Option<String>,
	pub q: String,
	pub postal: Option<String>,
	pub city: Option<String>,
	pub state: Option<String>,
	pub country: Option<String>,
	#[serde(default, deserialize_with = "null_default")]
	pub addresses: Vec<AddressSuggestion>,
	/// Why suggestions are empty: more_input, missing_context or no_matches. Null with suggestions. Open to future values. Operational failures are errors.
	pub reason: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct CompanyCountry {
	pub name: Option<String>,
	#[serde(default, deserialize_with = "null_default")]
	pub blocs: Vec<String>,
	/// Levy name, such as VAT, GST or sales tax. Null when unknown or not applicable.
	pub tax: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct CompanyDeep {
	pub activity: Option<String>,
	pub state_name: Option<String>,
	pub country_name: Option<String>,
	pub vat: Option<String>,
	pub gst: Option<bool>,
	pub acn: Option<String>,
	pub siren: Option<String>,
	pub siege: Option<bool>,
	pub kind: Option<String>,
	pub invoice: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct Company {
	pub company: Option<String>,
	pub valid: bool,
	pub registered: Option<bool>,
	pub country: Option<String>,
	pub r#type: Option<String>,
	pub name: Option<String>,
	pub active: Option<bool>,
	pub address: Option<String>,
	pub city: Option<String>,
	pub state: Option<String>,
	pub postal: Option<String>,
	pub activity: Option<String>,
	pub state_name: Option<String>,
	pub country_name: Option<String>,
	pub vat: Option<String>,
	pub gst: Option<bool>,
	pub acn: Option<String>,
	pub siren: Option<String>,
	pub siege: Option<bool>,
	pub kind: Option<String>,
	pub invoice: Option<String>,
}


#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct NaicsChild {
	pub naics: String,
	pub name: String,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct NaicsExclusion {
	pub description: String,
	/// Generic exclusions can have no linked codes.
	#[serde(default, deserialize_with = "null_default")]
	pub codes: Vec<NaicsChild>,
}

/// A query token corrected only during typo fallback.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct NaicsCorrection {
	pub from: String,
	pub to: String,
}

/// The actual title, activity term or code that matched a search.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct NaicsMatch {
	/// Currently name, term or naics. Future fields remain decodable.
	pub field: String,
	pub text: String,
	/// Empty for exact, plural and prefix matches.
	#[serde(default, deserialize_with = "null_default")]
	pub corrections: Vec<NaicsCorrection>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct Naics {
	pub naics: String,
	pub name: String,
	pub level: u32,
	pub parent: Option<String>,
	pub parent_name: Option<String>,
	/// Search evidence, absent on direct lookup and older responses.
	pub r#match: Option<NaicsMatch>,
	pub year: u32,
	pub country: String,
	pub description: Option<String>,
	pub children: Option<Vec<NaicsChild>>,
	pub exclusions: Option<Vec<NaicsExclusion>>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct NaicsSearch {
	pub q: String,
	pub year: u32,
	pub country: String,
	#[serde(default, deserialize_with = "null_default")]
	pub results: Vec<NaicsSearchResult>,
	pub industries: Vec<NaicsSearchResult>,
}


#[derive(Debug, Clone, Default)]
#[non_exhaustive]
pub struct CountryDeep {
	/// Latest available GDP in current US dollars.
	pub gdp: Option<f64>,
	/// Latest available GDP per person in current US dollars.
	pub gdp_per_capita: Option<f64>,
	/// Annual percent change; negative values indicate decline.
	pub population_growth: Option<f64>,
	/// Share of population, from 0 to 100.
	pub urban_population: Option<f64>,
	/// Share of population using the internet, from 0 to 100.
	pub internet_users: Option<f64>,
	pub iso3: Option<String>,
	pub numeric: Option<i32>,
	pub full_name: Option<String>,
	pub demonym: Option<String>,
	pub capital: Option<String>,
	pub capital_lat: Option<f64>,
	pub capital_lon: Option<f64>,
	pub region: Option<String>,
	pub subregion: Option<String>,
	pub population: Option<i64>,
	/// Retained for source compatibility. No longer returned or decoded.
	#[deprecated(note = "Population observation periods are no longer returned")]
	pub population_period: Option<String>,
	pub area: Option<f64>,
	/// Land area in km2.
	pub land_area: Option<f64>,
	/// Water area in km2.
	pub water_area: Option<f64>,
	/// Coastline length in km. Zero is a known landlocked coastline.
	pub coastline: Option<f64>,
	/// Mean elevation in metres above sea level.
	pub elevation: Option<f64>,
	pub lowest_point: Option<CountryElevationPoint>,
	pub highest_point: Option<CountryElevationPoint>,
	pub tld: Option<String>,
	pub borders: Option<Vec<String>>,
	pub blocs: Option<Vec<String>>,
	/// Country tax reference; individual unknown facts remain null.
	pub tax: Option<CountryTax>,
	/// Standard country reference rate in percent (19 means 19%). Null is unknown, zero is known zero.
	pub tax_rate: Option<f64>,
	/// Tax registration number mask (9 is a digit, A is a letter). Describes format only.
	pub tax_id_format: Option<String>,
	/// Anchored tax registration number format regex. A match does not establish registration.
	pub tax_id_regex: Option<String>,
	pub week_start: Option<String>,
	pub units: Option<String>,
	pub driving_side: Option<String>,
	pub plugs: Option<Vec<String>>,
	pub voltage: Option<i32>,
	pub frequency: Option<i32>,
	pub emergency: Option<CountryEmergency>,
	pub postal_format: Option<String>,
	pub postal_regex: Option<String>,
	pub ioc: Option<String>,
	pub fifa: Option<String>,
	pub plate: Option<String>,
	pub gdp_usd: Option<f64>,
	pub gdp_per_capita_usd: Option<f64>,
	pub population_growth_percent: Option<f64>,
	pub urban_population_percent: Option<f64>,
	pub internet_users_percent: Option<f64>,
	/// Average terrain elevation in meters above sea level.
	pub elevation_average: Option<f64>,
}

#[derive(Default,Deserialize)]
#[serde(default)]
struct CountryDeepWire {
 gdp: Option<f64>,
 gdp_per_capita: Option<f64>,
 population_growth: Option<f64>,
 urban_population: Option<f64>,
 internet_users: Option<f64>,
 #[serde(rename = "iso_alpha3")]
 iso3: Option<String>,
 #[serde(rename = "iso_numeric")]
 numeric: Option<i32>,
 full_name: Option<String>,
 demonym: Option<String>,
 capital: Option<String>,
 capital_lat: Option<f64>,
 capital_lon: Option<f64>,
 region: Option<String>,
 subregion: Option<String>,
 population: Option<i64>,
 area: Option<f64>,
 land_area: Option<f64>,
 water_area: Option<f64>,
 coastline: Option<f64>,
 elevation: Option<f64>,
 lowest_point: Option<CountryElevationPoint>,
 highest_point: Option<CountryElevationPoint>,
 tld: Option<String>,
 borders: Option<Vec<String>>,
 blocs: Option<Vec<String>>,
 tax: Option<CountryTax>,
 tax_id_format: Option<String>,
 tax_id_regex: Option<String>,
 week_start: Option<String>,
 units: Option<String>,
 driving_side: Option<String>,
 plugs: Option<Vec<String>>,
 voltage: Option<i32>,
 frequency: Option<i32>,
 emergency: Option<CountryEmergency>,
 postal_format: Option<String>,
 postal_regex: Option<String>,
 ioc: Option<String>,
 fifa: Option<String>,
 plate: Option<String>,
 gdp_usd: Option<f64>,
 gdp_per_capita_usd: Option<f64>,
 population_growth_percent: Option<f64>,
 urban_population_percent: Option<f64>,
 internet_users_percent: Option<f64>,
 elevation_average: Option<f64>,
}
impl<'de> Deserialize<'de> for CountryDeep {
 fn deserialize<D:serde::Deserializer<'de>>(decoder:D)->Result<Self,D::Error>{
  let mut value=serde_json::Value::deserialize(decoder)?;
  country_shape_alias(&mut value,"iso_alpha3","iso3");
  country_shape_alias(&mut value,"iso_numeric","numeric");
  let legacy_tax = !value.get("tax").is_some_and(serde_json::Value::is_object);
  if !legacy_tax {if let Some(row)=value.as_object_mut(){row.remove("tax_id_format");row.remove("tax_id_regex");}}
  country_tax_shape(&mut value);
  let wire:CountryDeepWire=serde_json::from_value(value).map_err(serde::de::Error::custom)?;
  let tax_rate=wire.tax.as_ref().and_then(|t|t.rate);
  let tax_id_format=if legacy_tax {wire.tax_id_format.clone()} else {None};
  let tax_id_regex=if legacy_tax {wire.tax_id_regex.clone()} else {None};
  #[allow(deprecated)]
  Ok(Self{
   gdp: wire.gdp,
   gdp_per_capita: wire.gdp_per_capita,
   population_growth: wire.population_growth,
   urban_population: wire.urban_population,
   internet_users: wire.internet_users,
   iso3: wire.iso3,
   numeric: wire.numeric,
   full_name: wire.full_name,
   demonym: wire.demonym,
   capital: wire.capital,
   capital_lat: wire.capital_lat,
   capital_lon: wire.capital_lon,
   region: wire.region,
   subregion: wire.subregion,
   population: wire.population,
   population_period: None,
   area: wire.area,
   land_area: wire.land_area,
   water_area: wire.water_area,
   coastline: wire.coastline,
   elevation: wire.elevation,
   lowest_point: wire.lowest_point,
   highest_point: wire.highest_point,
   tld: wire.tld,
   borders: wire.borders,
   blocs: wire.blocs,
   tax: wire.tax,
   tax_rate: tax_rate,
   tax_id_format: tax_id_format,
   tax_id_regex: tax_id_regex,
   week_start: wire.week_start,
   units: wire.units,
   driving_side: wire.driving_side,
   plugs: wire.plugs,
   voltage: wire.voltage,
   frequency: wire.frequency,
   emergency: wire.emergency,
   postal_format: wire.postal_format,
   postal_regex: wire.postal_regex,
   ioc: wire.ioc,
   fifa: wire.fifa,
   plate: wire.plate,
   gdp_usd: wire.gdp_usd,
   gdp_per_capita_usd: wire.gdp_per_capita_usd,
   population_growth_percent: wire.population_growth_percent,
   urban_population_percent: wire.urban_population_percent,
   internet_users_percent: wire.internet_users_percent,
   elevation_average: wire.elevation_average,
  })
 }
}

#[derive(Debug, Clone, Deserialize)]
#[non_exhaustive]
pub struct CountryElevationPoint {
	pub name: Option<String>,
	/// Elevation in metres above sea level. Values below sea level are negative.
	pub elevation: f64,
}


#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct StateTax {
	pub name: Option<String>,
	/// Reference rate in percent.
	pub rate: Option<f64>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct PostalTax {
	pub name: Option<String>,
	/// Combined ZIP rate and its components, in percent.
	pub rate: Option<f64>,
	pub rate_state: Option<f64>,
	pub rate_county: Option<f64>,
	pub rate_city: Option<f64>,
	pub rate_special: Option<f64>,
}

#[derive(Debug, Clone, Default)]
#[non_exhaustive]
pub struct StateDeep {
 pub population:Option<i64>,
 #[deprecated(note="Population observation periods are no longer returned")]
 pub population_period:Option<String>,
 pub area:Option<f64>,
 pub tax:Option<StateTax>,
 /// Historical Deep read members are retained for existing source consumers.
 pub fips:Option<String>, pub capital:Option<String>, pub area_codes:Option<Vec<String>>, pub tax_rate:Option<f64>,
}
impl<'de> Deserialize<'de> for StateDeep {
 #[allow(deprecated)]
 fn deserialize<D:serde::Deserializer<'de>>(decoder:D)->Result<Self,D::Error> {
  #[derive(Default,Deserialize)] #[serde(default)]
  struct Wire { population:Option<i64>,area:Option<f64>,tax:Option<StateTax>,fips:Option<String>,capital:Option<String>,area_codes:Option<Vec<String>>,tax_rate:Option<f64> }
  let mut value=serde_json::Value::deserialize(decoder)?;
  country_tax_shape(&mut value);
  let wire:Wire=serde_json::from_value(value).map_err(serde::de::Error::custom)?;
  let tax_rate=wire.tax.as_ref().map(|tax|tax.rate).unwrap_or(wire.tax_rate);
  Ok(Self{population:wire.population,population_period:None,area:wire.area,tax:wire.tax,fips:wire.fips,capital:wire.capital,area_codes:wire.area_codes,tax_rate})
 }
}



#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct CountyDeep {
	pub population: Option<i64>,
	/// Retained for source compatibility. No longer returned or decoded.
	#[deprecated(note = "Population observation periods are no longer returned")]
	#[serde(skip)]
	pub population_period: Option<String>,
	/// Total area in km2 (land + water, or the official total).
	pub area: Option<f64>,
	/// Land area in km2. None when the source publishes total only.
	pub land_area: Option<f64>,
	/// Water area in km2. None when the source publishes total only.
	pub water_area: Option<f64>,
	pub seat: Option<CountySeat>,
	/// Median annual property tax payable on owner-occupied homes in this statistical area. Null when unsupported, missing or censored.
	pub property_tax: Option<PropertyTax>,
}


#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct CityDeep {
	/// What this city is the capital of: country, state, or none.
	pub capital_of: Option<String>,
	pub elevation: Option<f64>,
	pub elevation_ft: Option<f64>,
	pub population: Option<i64>,
	/// Retained for source compatibility. No longer returned or decoded.
	#[deprecated(note = "Population observation periods are no longer returned")]
	#[serde(skip)]
	pub population_period: Option<String>,
	/// Official observation date and basis; absent or null means unknown.
	pub population_observed_on: Option<String>,
	pub population_basis: Option<String>,
	/// Total area in km2 (land + water, or the official total).
	pub area: Option<f64>,
	/// Land area in km2. None when the source publishes total only.
	pub land_area: Option<f64>,
	/// Water area in km2. None when the source publishes total only.
	pub water_area: Option<f64>,
}


#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct PostalDeep {
	pub elevation: Option<f64>,
	pub elevation_ft: Option<f64>,
	pub population: Option<i64>,
	/// Retained for source compatibility. No longer returned or decoded.
	#[deprecated(note = "Population observation periods are no longer returned")]
	#[serde(skip)]
	pub population_period: Option<String>,
	/// Total area in km2. None when the source has no water split.
	pub area: Option<f64>,
	/// Land area in km2, where the source has it.
	pub land_area: Option<f64>,
	/// Water area in km2, where the source has it.
	pub water_area: Option<f64>,
	pub currency: Option<String>,
	/// Same-country postal codes, preserving leading zeros and source order.
	pub neighbors: Option<Vec<String>>,
	/// None is unknown; Some(empty) is observed outside all covered areas.
	pub metros: Option<Vec<PostalMetro>>,
	pub tax: Option<PostalTax>,
	/// Median annual property tax payable on owner-occupied homes in this statistical area. Null when unsupported, missing or censored.
	pub property_tax: Option<PostalPropertyTax>,
}





#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct PhoneDeep {
	/// NPA-derived state code (US/CA).
	pub state: Option<String>,
	pub state_name: Option<String>,
	/// Numbering-plan IANA zone. None when the prefix covers more than one zone.
	pub timezone: Option<String>,
}


#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct CarrierDeep {
	/// Issuing rate-center city.
	pub city: Option<String>,
	pub state: Option<String>,
	pub state_name: Option<String>,
}


#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct HlrDeep {
	/// Network diagnostics available from the last check. None when unconfirmed.
	pub roaming: Option<bool>,
	pub roaming_network: Option<String>,
	/// ISO2, uppercase.
	pub roaming_country: Option<String>,
	/// Serving network name at the last check.
	pub network: Option<String>,
	pub original_network: Option<String>,
	pub mcc: Option<String>,
	pub mnc: Option<String>,
}


#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct NaicsDeep {
	pub description: Option<String>,

	pub children: Option<Vec<NaicsChild>>,
	/// Classification exclusions. None for omitted/null older responses.
	pub exclusions: Option<Vec<NaicsExclusion>>,
}


#[derive(Debug, Clone, Default)]
#[non_exhaustive]
pub struct LanguageDeep {
 /// Historical Deep read adapter; current canonical responses keep this fact in Core.
 pub iso3: Option<String>,
 pub countries: Option<Vec<String>>,
}
impl<'de> Deserialize<'de> for LanguageDeep {
 fn deserialize<D:serde::Deserializer<'de>>(decoder:D)->Result<Self,D::Error> {
  #[derive(Default,Deserialize)] #[serde(default)]
  struct Wire { #[serde(rename="iso_alpha3")] iso3:Option<String>, countries:Option<Vec<String>> }
  let mut value=serde_json::Value::deserialize(decoder)?;
  country_shape_alias(&mut value,"iso_alpha3","iso3");
  let wire:Wire=serde_json::from_value(value).map_err(serde::de::Error::custom)?;
  Ok(Self{iso3:wire.iso3,countries:wire.countries})
 }
}



#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct NameDeep {
	pub gender: Option<String>,
	pub short: Option<String>,
	pub directory: Option<String>,
	pub initials: Option<String>,
}


#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct TimezoneDeep {
	pub standard_offset: Option<String>,
	pub standard_offset_seconds: Option<i32>,
	pub dst_offset_seconds: Option<i32>,
	pub season: Option<TimeSeason>,
	pub timezone_database_version: Option<String>,
	pub resolution: Option<TimeResolution>,
	pub name: Option<String>,
	pub offset_seconds: Option<i32>,
	pub offset_minutes: Option<i32>,
	pub next_dst: Option<TimezoneNextDst>,
}


#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct TimezoneConversionTargetDeep {
	pub name: Option<String>,
	pub offset_seconds: Option<i32>,
	pub offset_minutes: Option<i32>,
}


#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct DateInfoDeep {
	pub year: Option<i32>,
	pub month: Option<i32>,
	pub month_name: Option<String>,
	pub day: Option<i32>,
	pub weekday: Option<i32>,
	pub weekday_name: Option<String>,
	pub week: Option<i32>,
	pub week_year: Option<i32>,
	pub day_of_year: Option<i32>,
	pub quarter: Option<i32>,
	pub leap: Option<bool>,
	pub days_in_month: Option<i32>,
}


#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct EmojiDeep {
	pub artwork: Option<std::collections::HashMap<String, EmojiArtwork>>,
	pub subcategory: Option<String>,
	pub base: Option<String>,
	pub variants: Option<Vec<EmojiVariant>>,

	pub codepoints: Option<Vec<String>>,
	pub hex: Option<String>,
	pub status: Option<String>,
	pub version: Option<String>,

	pub keywords: Option<Vec<String>>,

	pub skins: Option<Vec<EmojiSkin>>,
}


#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct WeatherCurrentDeep {
	pub dewpoint: Option<f64>,
	pub dewpoint_f: Option<f64>,
	pub wind_gust: Option<f64>,
	pub wind_gust_mph: Option<f64>,
	pub pressure: Option<f64>,
	pub pressure_inhg: Option<f64>,
	pub visibility: Option<f64>,
	pub visibility_mi: Option<f64>,
}


#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct PointCity {
	#[serde(alias = "id")]
	pub city: Option<String>,
	#[serde(rename = "type")]
	pub city_type: Option<String>,
	pub name: Option<String>,
	pub name_local: Option<String>,
	pub state: Option<String>,
	pub state_name: Option<String>,
	pub country: Option<String>,
	pub country_name: Option<String>,
	pub latitude: Option<f64>,
	pub longitude: Option<f64>,
	/// Minted parse id (`city_` + 12 chars). Stable pin via `/city/id/{id}`.
	pub distance: Option<f64>,
	pub distance_mi: Option<f64>,
}


#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct PostalMetroDeep {
	pub metros: Option<Vec<PostalMetro>>,
}


#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct StateCountyItemDeep {
	pub population: Option<i64>,
	/// Retained for source compatibility. No longer returned or decoded.
	#[deprecated(note = "Population observation periods are no longer returned")]
	#[serde(skip)]
	pub population_period: Option<String>,

}


#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct CountryEmergency {
	pub police: Option<String>,
	pub ambulance: Option<String>,
	pub fire: Option<String>,
}


#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct NaicsSearchResult {
	pub naics: String,
	pub name: String,
	pub level: u32,
	pub parent: Option<String>,
	pub parent_name: Option<String>,
	/// Search evidence, absent on direct lookup and older responses.
	pub r#match: Option<NaicsMatch>,
	pub description: Option<String>,
	pub children: Option<Vec<NaicsChild>>,
	pub exclusions: Option<Vec<NaicsExclusion>>,
}

/// Compact Postal property-tax estimate. Currency is supplied by PostalDeep.currency.
#[derive(Debug, Clone, Default, Deserialize, serde::Serialize)]
#[non_exhaustive]
pub struct PostalPropertyTax {
	/// Median annual tax payable, not a rate or an individual property bill.
	pub annual_median: f64,
	/// Legacy richer responses only; absent in the current compact record.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub currency: Option<String>,
	/// Legacy reporting period; missing values remain unknown.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub period: Option<String>,
}

/// Property-tax estimate for an area, not a specific property.
#[derive(Debug, Clone, Default, Deserialize)]
#[non_exhaustive]
pub struct PropertyTax {
	/// Median annual tax payable, in currency units adjusted to the final year of period. Not a tax rate or an individual property bill.
	pub annual_median: f64,
	/// ISO 4217 currency code, currently USD.
	pub currency: String,
	/// Reporting period, YYYY-YYYY. Monetary amounts use the final year of this period.
	pub period: String,
}

// Company directory responses. National Company and CompanyDeep remain separate.

/// An address with its recorded role; role does not imply mailing validity or headquarters.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct CompanyProfileAddress {
	pub city_name: Option<String>,
	pub r#type: String,
	pub street: Option<String>,
	pub city: Option<String>,
	pub state: Option<String>,
	pub postal: Option<String>,
	pub country: Option<String>,
}

/// A reported exchange/symbol pair. No listings does not establish private ownership.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct CompanyProfileListing {
	pub exchange: String,
	pub symbol: String,
}

/// Recorded registration jurisdiction, separate from address or operating location.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct CompanyProfileJurisdiction {
	pub country: String,
	pub state: Option<String>,
}

/// Another associated hostname and its recorded URL, when known.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct CompanyProfileWebsite {
	pub domain: String,
	pub url: Option<String>,
}

/// An authority-scoped identifier; values preserve leading zeros.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct CompanyProfileIdentifier {
	pub r#type: String,
	pub authority: String,
	pub value: String,
}

/// A reported classification; type is an open scheme string.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct CompanyProfileIndustry {
	pub r#type: String,
	pub code: String,
	pub name: Option<String>,
}

/// Reported founding value and precision (year, month or day), distinct from incorporation.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct CompanyProfileFounding {
	pub value: String,
	/// Open string; currently year, month or day. Preserve the source value without padding.
	pub precision: String,
}

/// Reported workforce count at its explicit measurement date.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct CompanyProfileEmployees {
	pub count: u64,
	pub as_of: String,
	/// Open string: headcount, full_time or full_time_equivalent. None on older responses.
	pub basis: Option<String>,
	/// Open string, currently legal_entity or consolidated_group.
	pub scope: String,
	/// Open string, currently reported.
	pub method: String,
	pub approximate: bool,
}

/// Legal form recorded by a register; codes remain open strings.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct CompanyProfileRegistrationLegalForm {
	pub code: String,
	pub name: String,
}

/// Recorded principal-address components, not inferred ISO codes or headquarters.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct CompanyProfileRegistrationAddress {
	pub kind: String,
	pub line1: Option<String>,
	pub line2: Option<String>,
	pub city: Option<String>,
	pub state: Option<String>,
	pub postal: Option<String>,
	pub country_raw: Option<String>,
}

/// Registry-scoped legal facts, not an operation or tax-exemption verdict.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct CompanyProfileRegistration {
	pub authority: String,
	pub number: String,
	pub jurisdiction: CompanyProfileJurisdiction,
	pub role: String,
	pub legal_form: CompanyProfileRegistrationLegalForm,
	pub status: String,
	/// This register's reported entity-form date, not universal incorporation or founding.
	pub formation_date: Option<String>,
	pub address: Option<CompanyProfileRegistrationAddress>,
}

/// Attribution only for the named selected enrichment fields; observation is not a source update.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct CompanyProfileSource {
	pub r#type: String,
	pub url: String,
	#[serde(default, deserialize_with = "null_default")]
	pub fields: Vec<String>,
	/// Artifact observation timestamp.
	pub observed_at: String,
	/// Explicit source update timestamp, or null. Measurement dates belong to employees.as_of.
	pub updated_at: Option<String>,
}

/// Selected public business number, not a reachability verdict.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct CompanyProfilePhone {
	pub number: String,
	pub kind: Option<String>,
}

/// Selected public business email, not a delivery verdict.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct CompanyProfileEmail {
	pub address: String,
	pub kind: Option<String>,
}

/// An associated domain and its recorded URL.
pub type CompanyProfileDomain = CompanyProfileWebsite;

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct CompanySocialProfile {
 pub platform: Option<String>,
 pub url: String,
 pub handle: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct CompanyPhoneNumber {
 pub number: String,
 pub r#type: Option<String>,
 pub country: Option<String>,
 pub e164: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct CompanyEmailAddress {
 pub address: String,
 pub r#type: Option<String>,
}

/// Optional directory detail. Every member may be missing or null; existing releases may omit enrichment fields.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct CompanyProfileDeep {
 pub domains: Option<Vec<CompanyProfileDomain>>,
 pub social_profiles: Option<Vec<CompanySocialProfile>>,
 pub phone_numbers: Option<Vec<CompanyPhoneNumber>>,
 pub email_addresses: Option<Vec<CompanyEmailAddress>>,
	pub legal_name: Option<String>,
	pub aliases: Option<Vec<String>>,
	pub jurisdiction: Option<CompanyProfileJurisdiction>,
	/// Recorded legal status; not an operating or compliance verdict.
	pub status: Option<String>,
	pub websites: Option<Vec<CompanyProfileWebsite>>,
	pub identifiers: Option<Vec<CompanyProfileIdentifier>>,
	pub incorporated: Option<String>,
	pub addresses: Option<Vec<CompanyProfileAddress>>,
	pub industries: Option<Vec<CompanyProfileIndustry>>,
	pub parent: Option<String>,
	pub description: Option<String>,
	/// Reported asset URL; the client does not fetch or license the asset.
	pub logo: Option<String>,
	/// Selected company account URLs; an empty array does not prove no accounts exist.
	pub socials: Option<Vec<String>>,
	pub phones: Option<Vec<CompanyProfilePhone>>,
	pub emails: Option<Vec<CompanyProfileEmail>>,
	pub founded: Option<i32>,
	pub employees: Option<CompanyProfileEmployees>,
	pub registrations: Option<Vec<CompanyProfileRegistration>>,
	/// Attribution for projected enrichment fields only, not the entire legal profile.
	pub sources: Option<Vec<CompanyProfileSource>>,
}

/// Search match evidence. Open strings permit future fields and identifier/listing namespaces.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct CompanyMatch {
	pub field: Option<String>,
	pub value: Option<String>,
	pub r#type: Option<String>,
	pub authority: Option<String>,
	pub exchange: Option<String>,
}

/// A directory profile, distinct from national company-number validation.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct CompanyProfile {
	#[serde(alias = "id")]
	pub company: Option<String>,
	pub name: String,
	pub country: Option<String>,
	pub website: Option<String>,
	#[serde(default, deserialize_with = "null_default")]
	pub listings: Vec<CompanyProfileListing>,
	pub address: Option<CompanyProfileAddress>,
	pub domains: Option<Vec<CompanyProfileDomain>>,
	pub social_profiles: Option<Vec<CompanySocialProfile>>,
	pub phone_numbers: Option<Vec<CompanyPhoneNumber>>,
	pub email_addresses: Option<Vec<CompanyEmailAddress>>,
	pub legal_name: Option<String>,
	pub aliases: Option<Vec<String>>,
	pub jurisdiction: Option<CompanyProfileJurisdiction>,
	pub status: Option<String>,
	pub websites: Option<Vec<CompanyProfileWebsite>>,
	pub identifiers: Option<Vec<CompanyProfileIdentifier>>,
	pub incorporated: Option<String>,
	pub addresses: Option<Vec<CompanyProfileAddress>>,
	pub industries: Option<Vec<CompanyProfileIndustry>>,
	pub parent: Option<CompanyReference>,
	pub description: Option<String>,
	pub logo: Option<String>,
	pub socials: Option<Vec<String>>,
	pub phones: Option<Vec<CompanyProfilePhone>>,
	pub emails: Option<Vec<CompanyProfileEmail>>,
	pub founded: Option<i32>,
	pub employees: Option<CompanyProfileEmployees>,
	pub registrations: Option<Vec<CompanyProfileRegistration>>,
	pub sources: Option<Vec<CompanyProfileSource>>,
}

/// A directory search profile with match evidence; a match is not proof of legal identity.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct CompanyCandidate {
	#[serde(alias = "id")]
	pub company: Option<String>,
	pub name: String,
	pub country: Option<String>,
	pub website: Option<String>,
	#[serde(default, deserialize_with = "null_default")]
	pub listings: Vec<CompanyProfileListing>,
	pub address: Option<CompanyProfileAddress>,

	pub r#match: CompanyMatch,
	pub domains: Option<Vec<CompanyProfileDomain>>,
	pub social_profiles: Option<Vec<CompanySocialProfile>>,
	pub phone_numbers: Option<Vec<CompanyPhoneNumber>>,
	pub email_addresses: Option<Vec<CompanyEmailAddress>>,
	pub legal_name: Option<String>,
	pub aliases: Option<Vec<String>>,
	pub jurisdiction: Option<CompanyProfileJurisdiction>,
	pub status: Option<String>,
	pub websites: Option<Vec<CompanyProfileWebsite>>,
	pub identifiers: Option<Vec<CompanyProfileIdentifier>>,
	pub incorporated: Option<String>,
	pub addresses: Option<Vec<CompanyProfileAddress>>,
	pub industries: Option<Vec<CompanyProfileIndustry>>,
	pub parent: Option<CompanyReference>,
	pub description: Option<String>,
	pub logo: Option<String>,
	pub socials: Option<Vec<String>>,
	pub phones: Option<Vec<CompanyProfilePhone>>,
	pub emails: Option<Vec<CompanyProfileEmail>>,
	pub founded: Option<i32>,
	pub employees: Option<CompanyProfileEmployees>,
	pub registrations: Option<Vec<CompanyProfileRegistration>>,
	pub sources: Option<Vec<CompanyProfileSource>>,
}

/// One page of company candidates. Reuse next with the same selector, filters and limit.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct CompanySearch {
	#[serde(default, deserialize_with = "null_default")]
	pub companies: Vec<CompanyCandidate>,
	pub next: Option<String>,
}


/// Source wall-time resolution. Missing observations remain unknown.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct TimeResolution {
	pub kind: Option<String>,
	pub policy: Option<String>,
	pub adjustment_seconds: Option<i32>,
	pub alternatives: Option<Vec<TimeResolutionAlternative>>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct TimeResolutionAlternative {
	#[serde(alias = "at")]
	pub datetime: Option<String>,
	pub unix: Option<i64>,
	pub offset: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct TimeZoneEntry {
	pub timezone: String,
	#[serde(deserialize_with = "null_default")]
	pub countries: Vec<String>,
	pub area: Option<String>,
	pub abbreviation: Option<String>,
	pub offset: String,
	pub offset_seconds: i32,
	pub dst: bool,
	pub observes_dst: bool,
}
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct TimeTransitionState {
	#[serde(alias = "at")]
	pub datetime: Option<String>,
	pub offset: Option<String>,
	pub offset_seconds: Option<i32>,
	pub abbreviation: Option<String>,
	pub dst: Option<bool>,
}
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct TimeTransition {
	#[serde(alias = "at")]
	pub datetime: Option<String>,
	pub before: Option<TimeTransitionState>,
	pub after: Option<TimeTransitionState>,
	pub change_seconds: Option<i32>,
}
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct TimeSeason {
	pub start: Option<TimeTransition>,
	pub end: Option<TimeTransition>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct TimeLocationInput {
	pub r#type: String,
	pub value: String,
}
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct TimeLocationCandidate {
	#[serde(alias = "id")]
	pub city: Option<String>,
	pub name: Option<String>,
	pub country: Option<String>,
	pub state: Option<String>,
	pub timezone: Option<String>,
	pub latitude: Option<f64>,
	pub longitude: Option<f64>,
}
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct TimeLocation {
	#[serde(alias = "id")]
	pub city: Option<String>,
	pub name: Option<String>,
	pub country: Option<String>,
	pub state: Option<String>,
	pub latitude: Option<f64>,
	pub longitude: Option<f64>,
	pub input: TimeLocationInput,
	pub status: String,
	#[serde(deserialize_with = "null_default")]
	pub candidates: Vec<TimeLocationCandidate>,
	pub truncated: bool,
	pub source: String,
}

// Industry names for the existing US NAICS response contract.
pub type Industry = Naics;
pub type IndustryChild = NaicsChild;
pub type IndustryCorrection = NaicsCorrection;
pub type IndustryDeep = NaicsDeep;
pub type IndustryExclusion = NaicsExclusion;
pub type IndustryMatch = NaicsMatch;
pub type IndustrySearch = NaicsSearch;
pub type IndustrySearchResult = NaicsSearchResult;



















#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct EmojiBrowse {
	pub total: u32,
	pub next_offset: Option<u32>,
	#[serde(default, deserialize_with = "null_default")]
	pub emojis: Vec<Emoji>,
	pub next: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct EmojiVariant {
	pub emoji: String,
	#[serde(default, deserialize_with = "null_default")]
	pub tones: Vec<String>,
	pub unicode: Option<String>,
	pub hex: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct EmojiCategory {
	pub category: String,
	#[serde(default, deserialize_with = "null_default")]
	pub subcategories: Vec<String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct EmojiCategories {
	#[serde(default, deserialize_with = "null_default")]
	pub categories: Vec<EmojiCategory>,
}

/// UTF-16 code-unit positions. End is exclusive.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct EmojiPosition { pub start: u32, pub end: u32 }

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct EmojiParseItem {
	pub emoji: String,
	pub name: Option<String>,
	pub category: Option<String>,

	#[serde(default, deserialize_with = "null_default")]
	pub shortcodes: Vec<String>,
	#[serde(default, deserialize_with = "null_default")]
	pub positions: Vec<EmojiPosition>,
	pub artwork: Option<std::collections::HashMap<String, EmojiArtwork>>,
	pub subcategory: Option<String>,
	pub base: Option<String>,
	pub variants: Option<Vec<EmojiVariant>>,
	pub codepoints: Option<Vec<String>>,
	pub hex: Option<String>,
	pub status: Option<String>,
	pub version: Option<String>,
	pub keywords: Option<Vec<String>>,
	pub skins: Option<Vec<EmojiSkin>>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct EmojiParse {
	#[serde(default, deserialize_with = "null_default")]
	pub emojis: Vec<EmojiParseItem>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct EmojiArtwork {
	pub license: Option<String>,
	pub license_url: Option<String>,
	pub attribution: Option<String>,
	pub svg: Option<String>,
	#[serde(default, deserialize_with = "null_default")]
	pub png: std::collections::HashMap<String, String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct EmojiCompleteness {
 pub complete: Option<bool>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct EmojiSource {
	pub id: String,
	pub version: Option<String>,
	pub source_url: String,
	pub license: String,
	pub license_url: String,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct EmojiNotice {
	pub id: String,
	pub license: String,
	pub notice: String,
}



#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct EmojiArtworkCoverage {
	pub svg: u32,
	pub png: u32,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct EmojiFlagLicense {
	pub license: Option<String>,
	pub license_url: Option<String>,
	pub description: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct EmojiArtworkSource {
	pub style: String,
	pub version: Option<String>,
	pub unicode_version: Option<String>,
	pub source_url: String,
	pub license: String,
	pub license_url: String,
	pub attribution: String,
	pub loaded_coverage: Option<EmojiArtworkCoverage>,
	pub flag_license: Option<EmojiFlagLicense>,
	pub notices: Vec<String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct EmojiMetadata {
	pub edition: String,
	pub max_version: Option<String>,
	pub source_version: String,
	pub total: u32,
	pub completeness: EmojiCompleteness,
	#[serde(default, deserialize_with = "null_default")]
	pub sources: Vec<EmojiSource>,
	#[serde(default, deserialize_with = "null_default")]
	pub artwork_sources: Vec<EmojiArtworkSource>,
	#[serde(default, deserialize_with = "null_default")]
	pub notices: Vec<EmojiNotice>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct EmojiCatalog {
 pub localization: Option<EmojiCatalogLocalization>,
	pub scope: Option<EmojiCatalogScope>,
	pub search: Option<EmojiCatalogSearchFacts>,
	pub metadata: EmojiMetadata,
	pub total: u32,
	#[serde(default, deserialize_with = "null_default")]
	pub emojis: Vec<Emoji>,
	pub forms: std::collections::HashMap<String, String>,
	pub shortcodes: std::collections::HashMap<String, std::collections::HashMap<String, Vec<String>>>,
	pub legacy: std::collections::HashMap<String, String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct EmojiCatalogScope {
	pub filters: std::collections::HashMap<String,String>,
	pub complete_inventory: bool,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct EmojiNativeSearchFacts {
 pub order: Option<u32>,
	pub name: Option<String>,
	#[serde(default, deserialize_with = "null_default")]
	pub keywords: Vec<String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct EmojiCatalogSearchFacts {
 pub localized_keywords: Option<Vec<String>>,
	pub native: std::collections::HashMap<String, EmojiNativeSearchFacts>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct EmojiUnresolved {
	pub emoji: Option<String>,
	pub shortcode: Option<String>,
	pub start: u32,
	pub end: u32,
	pub reason: String,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct EmojiConversion {
	pub text: String,
	pub unresolved: Vec<EmojiUnresolved>,
}

























































#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct EmojiCatalogLocalization {
 pub requested_locale: Option<String>, pub resolved_locale: Option<String>,
 pub translated_names: u32, pub translated_keywords: u32, pub fallback_names: u32, pub fallback_keywords: u32,
}
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct EmojiShortcodeSourceMetadata {
 pub records: u32, pub missing_records: u32, pub ambiguous_aliases: u32,
}


/// A reviewed immediate parent with nullable display and native names.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct CityParent {
	#[serde(alias = "id")]
	pub city: Option<String>,
	pub name: Option<String>,
	pub name_local: Option<String>,
	pub country: String,
	pub state: Option<String>,
	#[serde(rename = "type")]
	pub kind: Option<String>,
	pub grain: Option<String>,
	pub level: Option<String>,
}

/// A page from the curated City collection.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct CityList {



	pub q: Option<String>,
	pub country: Option<String>,
	pub state: Option<String>,
	#[serde(rename = "type")]
	pub kind: Option<String>,
	pub grain: Option<String>,
	#[serde(default, deserialize_with = "null_default")]
	pub cities: Vec<City>,
	pub next_cursor: Option<String>,
	pub next: Option<String>,
	pub level: Option<String>,
}

/// A page of cities around the supplied coordinate.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct CityNearbyCoords {



	pub latitude: f64,
	pub longitude: f64,
	pub radius: f64,
	pub unit: String,
	#[serde(default, deserialize_with = "null_default")]
	pub nearby: Vec<CityNearest>,
	pub next_cursor: Option<String>,
	pub next: Option<String>,
}

/// Complete City Core facts. Unknown facts remain null; requested detail is optional.
#[derive(Debug,Clone,Deserialize)]
#[non_exhaustive]
pub struct CityResource {
	#[serde(alias = "id")]
	pub city: Option<String>,
	pub name_romanized: Option<String>,
	pub romanization_language: Option<String>,
 pub r#match: Option<CityMatch>,
 pub object:String, pub name:Option<String>, pub name_local:Option<String>, pub country:Option<String>, pub country_name:Option<String>, pub state:Option<String>, pub state_name:Option<String>, #[serde(alias = "district")]
	pub county:Option<String>, #[serde(alias = "district_name")]
	pub county_name:Option<String>,
 #[serde(rename="type")] pub kind:Option<String>,
 pub grain:Option<String>, pub latitude:Option<f64>, pub longitude:Option<f64>, pub timezone:Option<String>, pub distance:Option<f64>, pub distance_mi:Option<f64>, pub parent:Option<CityParent>, 
pub capital_of: Option<String>,
pub elevation: Option<f64>,
pub elevation_ft: Option<f64>,
pub population: Option<i64>,
#[serde(skip)]
	pub population_period: Option<String>,
pub population_observed_on: Option<String>,
pub population_basis: Option<String>,
pub area: Option<f64>,
pub land_area: Option<f64>,
pub water_area: Option<f64>,

	pub level: Option<String>,
}

/// Bounded safe identities on HTTP409 ambiguous_city. No Deep fields.
#[derive(Debug,Clone,Deserialize)]
#[non_exhaustive]
pub struct CityAmbiguityCandidate {
 pub id:String, pub object:String, pub name:Option<String>, pub name_local:Option<String>, pub country:Option<String>, pub country_name:Option<String>, pub state:Option<String>, pub state_name:Option<String>,
 #[serde(rename="type")] pub kind:Option<String>,
}

#[derive(Debug,Clone,Deserialize)]
#[non_exhaustive]
pub struct CityRelations {
	#[serde(alias = "parent_id")]
	pub parent: Option<CityReference>,
	#[serde(alias = "city_id")]
	pub city: Option<String>,
 #[serde(default)] pub object:Option<String>, #[serde(default)] pub data:Vec<CityResource>, pub has_more:Option<bool>, pub url:Option<String>, pub next_cursor:Option<String>, pub relationship:String, pub coverage:String,
	pub next: Option<String>,
	#[serde(default)] pub cities: Vec<City>,
}

#[derive(Debug,Clone,Deserialize)]
#[non_exhaustive]
pub struct CityDistance {
 pub object:Option<String>, pub from:String, pub to:String, pub distance:Option<f64>, pub distance_mi:Option<f64>, pub method:String,
}



#[derive(Debug,Clone,Deserialize)]
#[non_exhaustive]
pub struct CityMatch { pub r#type:String, #[serde(default)] pub source:String, pub value:String, pub language:Option<String>, pub edit_distance:Option<u8> }


#[derive(Debug, Clone, Default)]
#[non_exhaustive]
pub struct Currency {
	pub currency: Option<String>,
	pub iso_numeric: Option<i32>,
	pub name: Option<String>,
	pub name_plural: Option<String>,
	pub symbol: Option<String>,
	pub symbol_native: Option<String>,
	pub digits: Option<i32>,
	pub countries: Option<Vec<String>>,
	
}
impl<'de> Deserialize<'de> for Currency {
 fn deserialize<D: serde::Deserializer<'de>>(decoder: D) -> Result<Self, D::Error> {
  #[derive(Default, Deserialize)]
  #[serde(default)]
  struct Wire {
	currency: Option<String>,
	iso_numeric: Option<i32>,
	name: Option<String>,
	name_plural: Option<String>,
	symbol: Option<String>,
	symbol_native: Option<String>,
	digits: Option<i32>,
	countries: Option<Vec<String>>,
	
  }
  let mut value = serde_json::Value::deserialize(decoder)?;
  country_shape_alias(&mut value,"iso_numeric","numeric");
  let wire: Wire = serde_json::from_value(value).map_err(serde::de::Error::custom)?;
  Ok(Self {currency: wire.currency, iso_numeric: wire.iso_numeric, name: wire.name, name_plural: wire.name_plural, symbol: wire.symbol, symbol_native: wire.symbol_native, digits: wire.digits, countries: wire.countries})
 }
}



#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct CurrencyRate {
	pub base: String,
	pub quote: String,
	pub rate: f64,
	pub date: Option<String>,
	pub amount: Option<f64>,
	pub converted: Option<f64>,
	pub source: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct CurrencyDeep {}



/// Legacy type spelling; use `StateCountyItem`. Model fields follow the selected County contract.
pub type StateDistrictItem = StateCountyItem;

/// Legacy type spelling; use `StateCounties`. Model fields follow the selected County contract.
pub type StateDistricts = StateCounties;

/// Legacy type spelling; use `County`. Model fields follow the selected County contract.
pub type District = County;

/// Legacy type spelling; use `CountyDeep`. Model fields follow the selected County contract.
pub type DistrictDeep = CountyDeep;

/// Legacy type spelling; use `StateCountyItemDeep`. Model fields follow the selected County contract.
pub type StateDistrictItemDeep = StateCountyItemDeep;

fn ip_asn<'de,D:serde::Deserializer<'de>>(d:D)->Result<Option<u32>,D::Error>{
 #[derive(Deserialize)] #[serde(untagged)] enum Asn { Number(u32), Legacy(String) }
 Option::<Asn>::deserialize(d)?.map(|value|match value {
 Asn::Number(n)=>Ok(n),
 Asn::Legacy(s)=>s.strip_prefix("AS").unwrap_or(&s).parse().map_err(serde::de::Error::custom),
 }).transpose()
}

fn time_destinations<'de,D:serde::Deserializer<'de>>(d:D)->Result<Option<Vec<TimezoneConversionTarget>>,D::Error>{
 #[derive(Deserialize)] #[serde(untagged)] enum Destinations { Many(Vec<TimezoneConversionTarget>), One(TimezoneConversionTarget) }
 Ok(Option::<Destinations>::deserialize(d)?.map(|v|match v {Destinations::Many(m)=>m,Destinations::One(c)=>vec![c]}))
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(from = "CityReferenceWire")]
pub struct CityReference { pub city: String }
#[derive(Deserialize)]
#[serde(untagged)]
enum CityReferenceWire { Key(String), Record { city: String } }
impl From<CityReferenceWire> for CityReference {
    fn from(value: CityReferenceWire) -> Self {
        match value {
            CityReferenceWire::Key(city) | CityReferenceWire::Record { city } => Self { city },
        }
    }
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(from = "CompanyWire")]
pub struct CompanyReference { pub company: String }
#[derive(Deserialize)]
#[serde(untagged)]
enum CompanyWire { Key(String), Record { company: String } }
impl From<CompanyWire> for CompanyReference {
 fn from(wire: CompanyWire) -> Self {
  match wire { CompanyWire::Key(company) | CompanyWire::Record { company } => Self { company } }
 }
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(from = "SeatWire")]
pub struct CountySeat { pub city: Option<String>, pub name: String }
#[derive(Deserialize)]
#[serde(untagged)]
enum SeatWire { Label(String), Record { city: Option<String>, name: String } }
impl From<SeatWire> for CountySeat {
 fn from(wire: SeatWire) -> Self {
  match wire { SeatWire::Label(name) => Self { city: None, name }, SeatWire::Record { city, name } => Self { city, name } }
 }
}

impl std::ops::Deref for CityNearest {
    type Target = City;
    fn deref(&self) -> &City { &self.place }
}
