
County migration: this SDK selects HTTP API `2.5.0`. Use County methods and the `county`, `county_name`, `county_name_local`, `counties` and State `iso_code` fields. This is a breaking field-read migration. Earlier published packages retain their documented contract and saved account defaults stay unchanged.
```bash
cargo add parseapi@=2.9.0
cargo add tokio --features macros,rt-multi-thread
```

```rust
#[tokio::main]
async fn main() -> Result<(), parseapi::Error> {
    let parse = parseapi::Client::new("your-api-key")?;
    let country = parse.country("US").await?;
    println!("{}", country.name);
    Ok(())
}
```

Get a key at [parseapi.com](https://parseapi.com). `Client::from_env()` reads `PARSEAPI_KEY`. An empty explicit key also uses that environment variable.

## Follow an IP to its city

In HTTP 2.5.0, an IP result with city detail includes `city_name` for display and `city` for lookup. Pass a non-null `city` directly to the City lookup. The City response returns the same key in `city` and the display name in `name`. When only the name is known, `city` is null. Free keyed IP lookups omit both fields. HTTP 2.4.0 callers continue to receive the IP label in `city` and the City key in `id`.

In 2.5, Address, Carrier and company addresses also use `city_name` for display and `city` for lookup. Carrier describes the number’s rate center. A null key means there is no verified link. Point uses `nearest.city`, Time uses `location.city`, and capitals and county seats use `capital.city` and `seat.city`. City lists use `city` and `parent.city`. Company profiles, search results and lookup choices use `company`. Follow `parent.company` for the parent profile. Earlier clients keep their existing fields.

The decoder reads older IDs into these same properties. When upgrading, replace reads of `id` with `city` or `company`, `parent_id` with `parent.city`, and `point.city.id` with `point.nearest.city`. Check optional values before following a link.

Postal 2.5 uses the same City key. For example, `/postal/1011AB?country=NL` returns `city: "city_9zs9vgmwsdqp"` and `city_name: "Amsterdam"`. Display `city_name` or its native form, `city_name_local`. A null key means the locality has no verified City link. Nearby results, distance endpoints and Australian locality options also use `city` and `city_name`. In 2.4, Postal uses `city` for the label and `city_local` for its native form.


## API versions

State and County use `iso_code` for the full ISO 3166-2 code of the exact returned place, including County items in State lists. A null means unassigned or unknown. National `state` and `county` identifiers are unchanged. Earlier State ISO wire spellings and existing native `iso` / `iso_3166_2` read adapters remain available. Read `iso_code` in new code. The County field migration described above remains breaking.

This SDK sends `X-API-Version: 2.5.0` on lookups and retries. Existing installations keep the version their installed SDK selects.

Use `level` to filter cities, `datetime` to select a time, and `to` for one or more destination zones. City returns `next` automatically. The timezone catalog returns `zones` on every lookup. Earlier SDK spellings remain accepted for compatibility.

When upgrading to 2.4, read Company’s `founded` as a year, Domain’s `registered` as true, false or unknown, and Time’s `to` as an array of destinations. Company, City and Emoji pagination return the next request path in `next`. A null path ends the results.

The team setting in [Dashboard API version](https://parseapi.com/dashboard/versions) is the default for requests without a version header. This SDK's header takes precedence without changing that saved default. Existing published packages keep their documented behavior.

Test the new SDK dependency in staging, then deploy the same locked dependency with your application code and existing production key. Future major SDK upgrades can deliberately select a newer API contract, so review their migration notes before upgrading. Rolling back the code and dependency restores the contract selected by that SDK release. If the older SDK does not send a version header, its requests use the team default, which must stay unchanged through that rollback window.

Keep the package version locked in your dependency configuration or lockfile. Each published SDK version selects its documented API contract. Review the migration notes before upgrading. See [API versions and migration](https://parseapi.com/docs/versioning).

## Weather from a postal code

Start with the postal code, then pass its coordinates to weather. Reuse the client from the example above.

```rust
let place = parse.postal(
    "28202", parseapi::PostalOptions::default().country("US"),
).await?;
if let (Some(lat), Some(lon)) = (place.latitude, place.longitude) {
    let weather = parse.weather(lat, lon, None).await?;
    println!("{weather:?}");
}
```

The coordinates represent the postal area. Weather is for that point. Missing coordinates skip the weather lookup. This composition performs two ordinary lookups when coordinates are available, with the retry policy below.

Place this inside the async `main` above, before `Ok(())`.

## Supply the context you know

Pass `country` when a postal code or national phone number needs disambiguation. A complete international phone number already carries its country context. For a numeric date such as `03/04/2026`, supply the intended `format`. Defaults resolve what the input establishes. Ambiguous input needs your context.

Results are plain data. Pass a returned code or coordinate to another operation when the task needs it. Check nullable values before composing the next call.

Name includes flat `short`, `directory`, and `initials` fields beside `gender`. `name_locale` selects CLDR formatting rules and defaults to `en`. It changes formatting only. Country remains gender context, and unavailable formatting is null. Older responses may omit these fields.

## Display language

This source candidate accepts an optional language for supported display fields.
It requires the matching API localization release and data.

```rust
let country = parse
    .country("DE", Some(parseapi::CountryOptions::default().lang("fr")))
    .await?;
println!("{}", country.name); // Allemagne
```

`lang` applies to this request. The next call uses its usual default unless it
also supplies a language. Codes, native names, numeric facts and response
structure stay unchanged. Missing translations keep the API's documented
fallback. Existing `deep` rules still apply; Date `format` retains its parsing meaning.

## Calls

Choose the operation and pass what you have. Related operations are separate direct calls, and results are plain typed data.

```rust
let country = parse.country("US").await?;
let states = parse.country_states("US").await?;
let postal = parse.postal("28202", parseapi::PostalOptions::default().country("US")).await?;
let phone = parse.phone("+14155552671", None).await?;
```

`None` uses the defaults. Every operation with optional query inputs has its own options type. Start with `default()` and use its setters. Options and response structs are non-exhaustive so fields can be added without changing existing calls. Methods with no optional inputs keep their short signatures. Future options for those methods require an additive operation or builder, preserving the original method and argument count.

```rust
use parseapi::*;

parse.ip("8.8.8.8", IpOptions::default()).await?;
parse.email_verify("hello@example.com").await?;
parse.card("424242").await?;
parse.asn("AS13335").await?;
parse.name("Andrea").await?;
parse.name_with_options("Andrea", NameOptions::default().country("IT")).await?;
parse.name_with_options("Robert James Smith", NameOptions::default().name_locale("en")).await?;
parse.carrier("+14155552671", None).await?;
parse.caller("+18004633339", None).await?;
parse.hlr("+447712345678", None).await?;
parse.dns("example.com", None).await?;
parse.dns("_dmarc.example.com", DnsOptions::default().r#type("TXT")).await?;
parse.stack("example.com").await?;
parse.industry("541511").await?;
parse.industry_search("coffee shop", IndustrySearchOptions::default().limit(5)).await?;
parse.address("123 Main St", AddressOptions::default().country("US")).await?;
parse.address_search("123 Main", AddressSearchOptions::default().country("US").state("NC")).await?;
parse.get_company("co_xw3f22es6cjq").await?;
parse.date("03/04/2026", DateOptions::default().format("mdy")).await?;
parse.date_today(DateTodayOptions::default().to("2026-12-25")).await?;
parse.time("", None).await?; // UTC now
parse.time("America/New_York", TimeOptions::default().datetime("2026-09-05T15:00:00").to("Asia/Tokyo")).await?;
parse.time_at(40.7128, -74.006, None).await?;
parse.weather(40.7128, -74.006, WeatherOptions::default().date("2026-09-01")).await?;
```

Paid Industry `deep` includes full definitions, child categories and classification `exclusions`, each with a description and linked codes. Generic exclusions can have no linked codes. Omitted or null exclusions in older responses remain unknown. Search results keep `country` and `year` on the envelope and optional depth on each result. They also include core `match`: the matched `field` (`name`, `term` or `naics`) and `text`, plus `corrections` with `from` and `to` tokens for typo fallback. Corrections are empty for exact, plural and prefix matches. Direct code lookups omit `match`. Older responses may omit it.

Nullable values use `Option`. Unknown JSON fields are accepted. An omitted `deep` is `None`, and a requested empty `deep` is `Some` with empty fields. Optional deep arrays preserve unknown versus an empty result. Existing core collections retain their documented null-to-empty normalization. API fields named `type` use `r#type` where a separate `kind` field also exists.

DNS uses pooled requests on every plan. Omit `type` to check A, AAAA, CNAME, MX, NS, TXT, SOA, CAA, SRV and PTR. Records contain `name`, `type`, `ttl` in seconds and a DNS presentation `value`. TXT values retain quoting and chunk boundaries. A selected question can include its CNAME chain. Empty records mean no records. Lookup failures remain errors.

## Company directory

`get_company` and `company_search` retrieve directory profiles and search candidates. Use at most one of query (sent as `q`), domain, ticker or identifier, or discover by country or exact industry; country filters the candidates, exchange narrows a ticker and authority narrows an identifier. The API validates combinations. Each call makes one request and does not automatically resolve candidates or fetch linked assets.

```rust
let page = parse.company_search(CompanySearchOptions::default().domain("cloudflare.com")).await?;
if let Some(candidate) = page.companies.first() {
    let profile = parse.get_company_with_options(candidate.company.as_deref().expect("company key"), CompanyIdOptions::default()).await?;
    // Optional detail fields are on profile; each field is optional.
}

// Continue a name search with the same selector, filters and limit.
let first = parse.company_search(CompanySearchOptions::default().query("Example").country("US").limit(10)).await?;
if let Some(next) = first.next { println!("{next}"); }
```

Directory `deep` adds detail to each profile on paid plans in the same pooled request. Existing accounts retain their current Deep access. Omitted deep, empty deep and partial detail remain distinct; description, logo, social_profiles, phone_numbers, email_addresses, domains, founded, employees, registrations and sources may be absent on older server releases. Sources attribute only their listed selected enrichment fields. When the founding year is known, `founded` is an integer. The API omits it when unknown. Missing listings do not establish private ownership, and a domain match does not prove legal identity. Coverage describes the returned edition, not every company worldwide.

National company-number lookup is retired. Search the directory and use the selected company ID for future lookups.

Company directory social profiles include `platform` and `url`. Known handles are included when available; unknown handles may be omitted or returned as null by older servers. Phone and email records use `type` for the source-reported purpose. Earlier response fields remain readable by the client.

Discovery example: `parse.company_search(CompanySearchOptions::default().country("US").industry("0700").industry_type("sic")).await?;`

Supply `industry` and `industry_type` together. The supported namespace is `sic`, with an exact four-digit string such as `0700`; leading zeros are meaningful. Country-only discovery is also supported. Filters intersect and may narrow an existing selector. Country matches the profile country, not a headquarters or operating-presence claim. Unknown values do not match a requested filter. Filter-only candidates use `match.field: "filters"` and `match.value: null`; reuse the same filters and limit with a returned cursor.


## Time

Time returns the local ISO `datetime` with its UTC offset and Unix seconds in `unix`. Omit `datetime` for now. With `to`, an offsetless input is local wall time in the source zone. Supply an offset to select a particular instant.

For an offsetless `datetime` with `to`, choose how to handle a clock change with `disambiguation`. It applies to named-zone and coordinate Time calls.

| Value | Repeated time | Skipped time |
| --- | --- | --- |
| `compatible` (default) | Earlier occurrence | Shift forward by the clock change |
| `earlier` | Earlier occurrence | Shift backward by the clock change |
| `later` | Later occurrence | Shift forward by the clock change |
| `reject` | `400 ambiguous_time` | `400 nonexistent_time` |

An explicit UTC offset selects an instant directly. For example, `2026-11-01T01:30:00-04:00` and `2026-11-01T01:30:00-05:00` identify the two New York occurrences. A valid `disambiguation` value has no effect on explicit instants, current-time requests or lookups without `to`. For user-entered appointment times, start with `reject`. Handle `ambiguous_time` or `nonexistent_time` by collecting an explicit offset or an earlier/later choice from the user. Other malformed input still uses `invalid_request`.

```rust
let result = parse.time("America/New_York", TimeOptions::default()
    .datetime("2026-11-01T01:30:00").to("UTC").disambiguation("later")).await?;
if let Some(target) = result.to.as_ref().and_then(|zones| zones.first()) { println!("{}", target.datetime); } // 2026-11-01T06:30:00+00:00
```

Time details include the pinned rule edition in `timezone_database_version` and source-wall resolution in `resolution`. Resolution records `kind` (`unique`, `overlap` or `gap`), the selected policy, signed `adjustment_seconds`, and chronological alternatives with exact `at`, Unix seconds and UTC offset. Unique times have an empty alternatives list. Explicit instants, current time and lookups without conversion omit resolution. Destination detail stays compact.

Search IANA zone IDs by city or region. The catalog returns one `datetime` and a `zones` array. An empty array means no zones matched.

A conversion returns the destination clocks in `to`, in request order. One destination produces a one-item array. An unresolved source can return `to: null`.

```rust
let zones = parse.time_zones("New York").await?;
let result = parse.time("UTC", TimeOptions::default()
    .datetime("2026-09-24T12:00:00Z").to("America/New_York,Asia/Tokyo")).await?;
println!("{:?}", zones.zones);
if let Some(targets) = result.to {
    for target in targets { println!("{} {}", target.timezone, target.datetime); }
}
```

### Location inputs and timezone filters

`parse.time("", TimeOptions::default().iata("JFK")).await?` and `parse.time_zones_with_options("", TimeZonesOptions::default().country("US").dst(false).observes_dst(true)).await?`.

Choose one explicit location input: IP, exact city name or stable city ID, country, IATA airport, ICAO airport, port UN/LOCODE, or address. Country and state can narrow a city or address. State requires country. Address lookup requires US country context and a strict address-point match. Port lookup covers the reviewed port subset, not every assigned UN/LOCODE. IP lookup always uses the supplied IP.

A successful location lookup returns the resolved clock. Check `location.status` before reading the clock. For an ambiguous location, choose a place from `location.candidates`. A country with multiple timezones does not silently choose one. Named-zone and coordinate calls retain their existing signatures.

Filter zones by country, IANA area, offset, abbreviation, or DST. Use `datetime` to evaluate them at a specific instant. Read the matching rows from `zones`.

Source-zone details include `standard_offset`, `standard_offset_seconds`, signed `dst_offset_seconds` and `season`. Seasonal adjustments can be negative. `season` describes the current DST-flag interval, or the next within 400 days, with actual before/after transition facts and signed `change_seconds`. Unknown boundaries remain null. These fields are optional and nullable, and each destination has its own details.

## Place statistics and optional detail

When the postal register identifies several places for a postcode, `localities` can return the choices (`city_name`, `state`, `state_name`) and a nullable `city` lookup key per choice on every plan. Null or an omitted field means unknown, while `[]` means the reviewed reference has no eligible choices. `city` stays null when the source is ambiguous, even if there is only one eligible choice. Let the user choose their locality or enter it manually. These are geographic choices, not mailing-address verification. [G-NAF source, adaptations and licence](https://parseapi.com/legal/attribution#postal-au).

Postal paid Deep includes `currency`, `neighbors`, grouped `tax` and `property_tax: { annual_median }`. Property-tax amounts use `currency`. Tax contains `name`, `rate` and the `rate_state`, `rate_county`, `rate_city` and `rate_special` components in percent. Core provides the postal location answer.

County paid profiles include `property_tax` where supported. It contains `annual_median`, `currency` and `period`: median annual property tax payable on owner-occupied homes in the statistical area. The amount is adjusted to the final year of the reporting period (`YYYY-YYYY`). This is an area statistic, not a rate or an individual property bill. Unsupported, missing and censored estimates are null.

```rust
let place = parse.postal("28202", PostalOptions::default().country("US")).await?;
let property_tax = place.as_ref().and_then(|deep| property_tax.as_ref());
```

Read `population` as the source’s count for that place boundary. Keep missing or null values unknown and preserve a known zero. State district lists include each district’s population. Postal nearby and distance detail remains metropolitan associations only. Continent population stays in core.

Point returns the timezone ID with the core location. Its optional Deep adds terrain, compact nearest-city context and supported electoral detail on paid plans. Existing accounts retain their current Deep access. A nearest city is null when none is within 200 km.

Weather returns current conditions by default. Paid deep adds specialist current measurements, forecasts and related detail. On a paid plan, a past `date` adds history for that UTC day alongside current conditions in API 2.1. Earlier contracts require an explicit detail request.

```rust
parse.weather(40.7128, -74.006, WeatherOptions::default().date("2026-08-15")).await?;
```


Address search uses context from the form: prefer postal, or city and state. An optional end-user `ip` is a locality hint for server-side calls. An empty result explains itself with `reason`: `more_input`, `missing_context` or `no_matches`. With suggestions, reason is null. Older responses may omit it, and future reasons remain strings. Catalog and lookup failures use the existing API errors.

HLR reports two facts from the last check. `assigned` tells you whether the number was assigned. `reachable` tells you whether it could be reached. Either can be true, false or null. Null means the check could not confirm that fact. Results may be cached.

## Included fields

HTTP 2.4 returns the fields included for the lookup automatically. Use the explicit Email verification method when you want a metered mailbox check. The older Email deep argument still requests that same check.

Country includes `postal_format` and `postal_regex` on every plan without requesting Deep. `postal_format` is an input hint based on one example, not a complete mask. `postal_regex` checks syntax, not whether a code exists or receives mail. Unavailable values are null.

| Operation | Included data and explicit checks |
|---|---|
| IP | Richer IP fields included with a paid plan. No separate check meter. |
| Domain | Registration dates, registrar, status and DNSSEC, included with a paid plan. Use `dns` for DNS records and `mx` for mail routing. |
| Email | Basic validation is separate. Call the explicit verification method for a metered mailbox check. |
| Country, State, City, County, Postal | Reference profiles included with a paid plan; place identity and coordinates stay core. |
| Industry | Definition, named children and exclusions on paid plans. The immediate parent stays in Core. |
| Name, Weather | Paid name context or weather detail; parsing and current conditions stay core. |
| Phone | Numbering-plan state and timezone on paid plans in the same pooled request. Existing accounts retain their current Deep access. |
| Time, Date, Emoji, Point | Optional detail on paid plans in the same pooled request. Existing accounts retain their current Deep access. |
| Language | The lookup includes the language facts. |
| Carrier, HLR | Available place or network detail from the same metered core unit, including Free included units. |

Explicit Email verification includes mailbox status and the reason for the result, plus a suggested first name, no-reply flag, plus-address tag and mail service. The suggested name is not a verified identity. Unavailable details are null.

Reasons include `accepted`, `invalid_format`, `invalid_domain`, `no_mail_server`, `mailbox_not_found`, `mailbox_disabled`, `mailbox_full`, `catchall`, `disposable`, `temporary_failure`, `rejected` and `unconfirmed`.

Carrier, caller, and HLR are separate metered operations. Choose them explicitly when you need their answers. Ordinary lookups retry twice by default. Metered checks use one attempt by default. Setting retries explicitly can repeat paid usage.

Read available fields directly from the resource. A returned null means unknown. False and zero are values.

## Errors

Every non-2xx response returns `Error::Api` with `status`, `code`, `message`, `docs`, and `request_id`, plus nullable `retry_after` header metadata. Branch on `code`.

```rust
match parse.city("atlantis", None).await {
    Err(err) if err.code() == Some("not_found") => { /* No matching city. */ }
    other => { /* Handle the result. */ }
}
```

Transport or response-decoding failures return `Error::Transport`. Construction failures return `Error::Config`.

## Requests and retries

Create one client and share it across tasks. Clones share the connection pool. Dropping a request future cancels its work, including any retry wait. The timeout defaults to 35 seconds for Stack and 10 seconds for other operations. Use `tokio::time::timeout` to bound the whole call.

Ordinary lookups retry twice on network failures, 429, 500, 502, 503, and 504. Carrier, caller, and HLR calls use one attempt by default. Deep email and address calls also use one attempt, reserving that behavior for address verification. Address detail is returned only when supported. An explicit retry setting applies to every call, including metered operations. Additional attempts can be billed.

```rust
let parse = parseapi::Client::builder()
    .api_key("your-api-key")
    .timeout(std::time::Duration::from_secs(5))
    .retries(0)
    .build()?;
```

`.retries(0)` disables all automatic retries. Numeric and HTTP-date `Retry-After` values up to five seconds are honored. Longer server waits return the API error immediately, with the raw header in `retry_after`, so the application can schedule a later attempt. Missing or invalid headers use ordinary backoff. Redirects return an API error and are never followed.

Requires Rust 1.88 or later and a Tokio runtime with time and I/O enabled. CI tests both the minimum and stable compiler, including a separate application's fresh dependency resolution.

[Full endpoint and field reference](https://parseapi.com/docs)

## Card

Send 2–11 leading digits as a string. Core returns `bin`, `brand`, `brand_name`
and a CDN SVG `logo`. Brand detection uses reviewed network rules independently
of issuer records. Unknown or ambiguous prefixes return null brand fields and a
generic logo; a known network without reviewed artwork also uses the generic logo.

Optional Deep adds `prefix`, `issuer`, `country`, `type` and `prepaid` on paid plans
in the same pooled request. Existing accounts retain their current Deep access.
Requested but locked Deep is `{}`. Six or more digits enable directory
matching. With Deep access, fewer digits return all-null Deep fields. Compare `prefix` with
`bin`: equal is an exact recorded match; shorter is broader; null is no match.
The longest row wins, including null fields. `prepaid: null` means unknown, not
false. This is partial reference data, not card validity or payment acceptance.

```rust
let card = parse.card("51").await?;
println!("{}", card.logo);
let details = parse.card_with_options("43737400", parseapi::CardOptions::default()).await?;
if let Some(prefix) = details.prefix { println!("{:?}", prefix); }
```

Leading zeros are preserved. Only ASCII spaces, tabs, CR, LF and hyphens are
removed; raw input is limited to 64 characters. Invalid prefixes are rejected
before dispatch, accepted input is forwarded unchanged. Never send a full card number.

## Domain registration

Use `domain` when deciding whether a domain is registered.

```rust
let result = parse.domain("example.com", DomainOptions::default()).await?;
match result.registered {
    Some(true) => println!("Registered"),
    Some(false) => println!("Unregistered"),
    None => println!("Registration could not be determined"),
}
```

This makes one ordinary Domain lookup with the same options, authentication and retry policy. Missing or null DNSSEC stays `None`. `Some(false)` is a known unsigned observation. Registration status retains the SDK's existing list decoding.

The ordinary `Domain` model uses `Option<bool>` for registration and DNSSEC. The existing `domain_result` method and model remain available.

## Stack

```rust
let result = parse.stack("example.com").await?;
```

Pass a public hostname without a scheme, path, port or IP address. Stack returns the homepage URL and `checked_at` time, then eight technology arrays: `cms`, `servers`, `frameworks`, `ecommerce`, `analytics`, `chat`, `payments` and `hosting`. Each entry contains a `technology` code, name and nullable version. Multiple CMSs or servers remain separate entries. Empty arrays mean no matches on the checked homepage. An unsuccessful check returns null arrays and a null `checked_at`.

Stack checks static homepage HTML and response headers. Detections describe the checked homepage.

The complete technology result is included in the core response. Successful checks may be reused for up to 24 hours. `pretty` optionally formats the wire JSON. Each lookup uses one request and API version 2.4.0 selected by this client.

Stack defaults to 35 seconds per attempt so a first scan has time to finish. Other lookups retain their 10-second default. An explicit client timeout takes precedence.


## Emoji catalog additions

Resolve Unicode emoji or a named shortcode, search or browse a bounded catalog,
parse emoji positions in text, and convert between Unicode and a selected shortcode source.
The ordinary lookup remains four fields:

```http
GET /emoji/rocket
```

```json
{"emoji":"🚀","name":"Rocket","shortcodes":[":rocket:","rocket"],"category":"Travel & Places"}
```

Read Unicode facts, keywords, tone families and available artwork from the Emoji result.
Artwork is keyed by style: `artwork.openmoji.svg` is the SVG URL, and
`artwork.openmoji.png["72"]` is the 72×72 PNG URL (use your language’s map
access syntax). The same shape applies to `noto` and `twemoji`. Missing styles
and formats are omitted. URLs pin immutable artwork editions and retain their bytes.
Core values stay unchanged. Text parsing returns `emojis` with UTF-16 `positions`;
conversion returns `text` and unresolved tokens with positions and reasons.

The compact JSON catalog contains offline identity, qualification-form and
shortcode indexes. Use `lang` for localized names and keywords. Metadata and
shared source notices are included in the catalog. Read an individual emoji
with Deep for its artwork links. Artwork supports Google Noto, Twemoji
and OpenMoji, with real SVG/PNG availability and immutable first-party URLs.
A device's emoji font remains the ordinary display.

These additions are a local release candidate until the matching SDK and
backend are published. Existing lookup and search contracts are preserved.


## City collections

```rust
let page = parse.city_list(parseapi::CityListOptions::default()
    .country("JP").min_population(100000).sort("population").limit(20)).await?;
let nearby = parse.city_nearby_coords(34.57, 135.48,
    parseapi::CityNearbyCoordsOptions::default().radius(20.0).unit("km").country("JP")).await?;
let search = parse.city_search("Sak", parseapi::CitySearchOptions::default()).await?;
```

Browse the City catalog or list cities around a coordinate. A paginated response gives the relative path of the following page in `next`, or `null` at the end.

Collection options include minimum and maximum population, an exact IANA timezone, and `bbox` in `west,south,east,north` order. A west bound greater than east crosses the dateline. Population filtering and sorting use the same count as paid Deep: an admitted observation when available, otherwise the stored count. Missing counts do not match a population range and sort last; legacy counts keep unknown dates. Coverage and observation dates vary by place.

Collections support `name`, `population`, `country` and `elevation`; search also supports `relevance`, and nearby supports `distance`. Combine up to three signed terms, for example `sort=-population,name`. A signed multi-key sort does not also take `order`. Population defaults to descending order; other sorts default to ascending. Set `order` to `asc` or `desc`, except relevance only supports ascending. Named nearby uses country and state to select the anchor; population, timezone and bounding box filter the returned neighbors. Coordinate nearby applies country and state to its returned cities.


## Canonical City operations

City search and browse return `cities`. Nearby returns `nearby`. Follow the complete `next` path on the same API origin to continue a page.

```rust
let page = parse.city_search_list("Viena",
    CitySearchOptions::default().match_mode("fuzzy").max_distance(1)).await?;
let children = parse.city_children("city_7aj899nvwyku", None).await?;
let distance = parse.city_distance("city_7aj899nvwyku", "city_7aj899nvwyku").await?;
```

Explicit resource and search-list/nearby-list methods return City records with the stable key in `city`. Existing classic methods keep their published return types. Country inclusion/exclusion sets, timezone sets, inclusive population and meter-elevation bounds, stored-center `bbox` and signed multi-key sorting are available for collections. Unknown numeric facts do not match range filters.

Search defaults to prefix matching. Exact and fuzzy matching are explicit; fuzzy accepts maximum edit distance 1 or 2 and returns `match` evidence (`type`, `source`, `value`, `language`, `edit_distance`). Review a fuzzy choice before storing its ID.

Reviewed children, ancestors and siblings use canonical lists with partial relationship coverage. Empty data does not prove there are no geographic relatives. Children/siblings accept page controls; ancestors do not. Distance reports great-circle kilometers and miles between stored centers: zero is known zero, null is unknown, and it does not imply travel time or containment.

Strict `ambiguity=error` can return HTTP 409 `ambiguous_city` with up to two safe candidate identities. The existing error constructor and unrelated error metadata are preserved; candidates are retained only for that status/code and never contain Deep. GeoJSON is available through HTTP; these typed City list methods do not return GeoJSON.


Reviewed name forms:

```rust
let city = parse.get_city("city_7aj899nvwyku").await?;
```

Coverage by country and available fields is described at https://parseapi.com/city#coverage.

Read reviewed official name forms from `name_romanized` and `romanization_language` (camelCase in Swift/Kotlin). Current reviewed forms cover 20 Japanese whole-city aliases in ja-Latn. Missing or conflicting forms stay null; ASCII folding is not substituted for an official form.


Conditional `If-None-Match` reads and GeoJSON currently use HTTP directly. A matching City ETag returns 304 without a body; ordinary billing and rate limits apply. These JSON client methods do not supply conditional-cache handling.

## ISO code fields

ISO representations use explicit JSON names. Primary codes remain `country`,
`state`, `language` and `currency`. Existing native members keep their source
compatibility through these wire mappings:

| Fact | JSON field | Native member |
| --- | --- | --- |
| Country or Language three-letter code | `iso_alpha3` | `iso3` |
| Country numeric code | `iso_numeric` | `numeric` |
| Full subdivision code, such as `US-CA` | `iso_code` | `iso_code` |
| Currency numeric code | `iso_numeric` | `iso_numeric` |

Response decoders accept the current and earlier wire spellings. An explicit
current null keeps its meaning when an earlier spelling also appears.

IP paid Deep includes supported approximate location, `state_name`, `postal`, `latitude`, `longitude`, `timezone`, routed `network`, `asn_type` and public `proxy` status. Missing facts remain null. Coordinates describe range geography, not device GPS. `asn_type` classifies the origin network, not subscriber connection technology. Proxy/VPN false means unlisted. Optional fields are omitted without the requested detail or access.

## Capital coordinate migration

Country and State capital coordinates use `latitude` and `longitude`. Update
`capital.lat` and `capital.lon` reads to `capital.latitude` and
`capital.longitude` when adopting this release.

## API 2.1 upgrade

API 2.1 Time returns the clock first and the matched place in `location`. Read that place directly; `location.candidates` is for unresolved choices. Unused `resolution` is absent. City matches keep the match kind, text and language without the source category or spelling score. Holiday JSON keeps scope and completeness without calendar hashes; explicitly selected work-profile pins remain.

API 2.1 moved optional detail onto each resource. Read `population` instead of `deep.population`. In 2.4 eligible detail is automatic. A returned null still means unknown. UserAgent returns `client`, `device` and `os`. Each is an object or null. Postal tax is one `tax` object. Specialist Weather measurements live in `current`. Metered Carrier and HLR return the complete purchased result. In 2.4 HLR, read `assigned` for the former `live` field and `reachable` for `connected`.

Use `client.email_verify(email).await` for mailbox verification. It uses GET `/email/verify?email=person%40example.com` by default, with no automatic retries. The SDK chooses POST before dispatch for inputs that cannot safely fit in a URL; existing POST requests remain supported. The earlier Email deep argument is accepted only as a migration alias for that same operation. App keys receive `permission_denied`. Bulk exports retain their existing column names and saved-job recovery.

The 2.0 API is a temporary migration bridge for older installed clients. There is one maintained SDK line using the 2.1 structure.

## Upgrade to API 2.1

When upgrading from API 2.0, update existing `.deep` property reads to the fields at their natural homes, such as `country.population`. User-Agent identities are objects; Postal tax and Weather observations keep their documented object homes. Paid plans include their profile detail automatically in API 2.1. Free keeps its complete routine answer, and existing explicit `deep` options remain supported. Mailbox verification stays explicit.

**This minor version changes existing field reads.** Upgrade the SDK and your application reads together. Existing factories remain. Email verification is explicit and includes basic validation; Carrier/HLR need no extra detail request. Preserve missing values, `null`, `false` and `0`.

## More lookups in 2.5

- `continents`, `countries`, `account` list continents, list countries and read account usage.
- `company_domain`, `company_ticker`, `company_cik` return a Company profile. Keep CIK as text to preserve leading zeros. Supply an exchange for ambiguous tickers.
- `language_detect` sends short text by GET and switches to a JSON POST for long URLs.
- `holiday_calendar`, `holiday_range`, `holiday_workdays`, `holiday_business_date` return JSON. Supply a year for calendars, ISO dates for ranges and an explicit weekend such as `0,6` for workdays and business dates.
- `preflight`, `task_create`, `task_get`, `task_cancel`, `task_lookup` estimate, create, inspect, cancel and use a bounded task. Preflight reserves nothing. Obtain approval for paid work. Use a new request ID per creation or lookup and reuse it only for identical retries.
