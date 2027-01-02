//! Places of Kuwait from OpenStreetMap: everything with a name and a kind, with phone, hours, website and the area it lies in.
//! osmium cuts the country out of the Gulf's file and turns it into lines of JSON; the cut is kept for the map.
use crate::{
    fetch::{self, run},
    list::{Collected, Recipe, Work},
};
use regex::Regex;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{
    collections::{BTreeMap, HashMap},
    path::Path,
    sync::LazyLock,
};
use vanta_core::api::{
    Millis,
    search::{SearchKind, Spot},
};
use vanta_search::{index::Document, places, words};

#[derive(Debug, Clone, Deserialize)]
pub struct Osm {
    /// The file to cut from.
    url: String,
    /// ISO 3166 of the country, as its border is tagged.
    country: String,
}

pub const CODE: &str = include_str!("osm.rs");

/// Kind of place, as OpenStreetMap tags it: English, Arabic, and how likely it is what was meant. The first that fits counts.
#[rustfmt::skip]
const KINDS: &[(&str, &str, &str, &str, f64)] = &[
    ("amenity", "pharmacy", "pharmacy", "صيدلية", 0.5), ("amenity", "hospital", "hospital", "مستشفى", 0.62), ("amenity", "clinic", "clinic", "عيادة", 0.5),
    ("amenity", "doctors", "doctor's practice", "عيادة طبيب", 0.42), ("amenity", "dentist", "dentist", "طبيب أسنان", 0.45), ("amenity", "veterinary", "vet", "عيادة بيطرية", 0.42),
    ("amenity", "restaurant", "restaurant", "مطعم", 0.5), ("amenity", "fast_food", "fast food", "مطعم وجبات سريعة", 0.47), ("amenity", "cafe", "café", "مقهى", 0.48),
    ("amenity", "ice_cream", "ice cream shop", "محل آيس كريم", 0.42), ("amenity", "food_court", "food court", "ردهة مطاعم", 0.42), ("amenity", "place_of_worship", "place of worship", "دار عبادة", 0.45),
    ("amenity", "school", "school", "مدرسة", 0.48), ("amenity", "kindergarten", "kindergarten", "روضة أطفال", 0.42), ("amenity", "university", "university", "جامعة", 0.62),
    ("amenity", "college", "college", "كلية", 0.52), ("amenity", "language_school", "language school", "معهد لغات", 0.42), ("amenity", "driving_school", "driving school", "مدرسة قيادة", 0.42),
    ("amenity", "library", "library", "مكتبة عامة", 0.5), ("amenity", "bank", "bank", "بنك", 0.5), ("amenity", "atm", "cash machine", "صراف آلي", 0.38), ("amenity", "bureau_de_change", "money exchange", "محل صرافة", 0.45),
    ("amenity", "fuel", "petrol station", "محطة وقود", 0.45), ("amenity", "charging_station", "charging station", "محطة شحن سيارات كهربائية", 0.42), ("amenity", "car_wash", "car wash", "غسيل سيارات", 0.4),
    ("amenity", "car_rental", "car rental", "تأجير سيارات", 0.45), ("amenity", "parking", "car park", "موقف سيارات", 0.4), ("amenity", "bus_station", "bus station", "محطة حافلات", 0.5), ("amenity", "taxi", "taxi stand", "موقف سيارات أجرة", 0.42),
    ("amenity", "police", "police station", "مخفر شرطة", 0.52), ("amenity", "fire_station", "fire station", "مركز إطفاء", 0.5), ("amenity", "post_office", "post office", "مكتب بريد", 0.5),
    ("amenity", "embassy", "embassy", "سفارة", 0.58), ("office", "diplomatic", "embassy", "سفارة", 0.58), ("diplomatic", "embassy", "embassy", "سفارة", 0.58), ("amenity", "courthouse", "court", "محكمة", 0.52), ("amenity", "townhall", "municipality", "بلدية", 0.5),
    ("amenity", "community_centre", "community centre", "مركز اجتماعي", 0.45), ("amenity", "theatre", "theatre", "مسرح", 0.5), ("amenity", "cinema", "cinema", "سينما", 0.52), ("amenity", "marketplace", "market", "سوق", 0.52),
    ("amenity", "gym", "gym", "نادي رياضي", 0.45), ("amenity", "events_venue", "event hall", "قاعة مناسبات", 0.42), ("amenity", "social_facility", "social facility", "مركز رعاية", 0.42), ("healthcare", "laboratory", "medical laboratory", "مختبر طبي", 0.42),
    ("healthcare", "*", "health centre", "مركز صحي", 0.48), ("shop", "mall", "shopping centre", "مجمع تجاري", 0.64), ("shop", "supermarket", "supermarket", "سوبرماركت", 0.5), ("shop", "convenience", "grocery", "بقالة", 0.42),
    ("shop", "department_store", "department store", "متجر متعدد الأقسام", 0.48), ("shop", "bakery", "bakery", "مخبز", 0.45), ("shop", "pastry", "sweet shop", "محل حلويات", 0.43), ("shop", "confectionery", "sweet shop", "محل حلويات", 0.43),
    ("shop", "butcher", "butcher", "ملحمة", 0.42), ("shop", "seafood", "fishmonger", "محل أسماك", 0.42), ("shop", "greengrocer", "greengrocer", "محل خضار وفواكه", 0.42), ("shop", "coffee", "coffee shop", "محل قهوة", 0.43),
    ("shop", "clothes", "clothes shop", "محل ملابس", 0.42), ("shop", "shoes", "shoe shop", "محل أحذية", 0.42), ("shop", "tailor", "tailor", "خياط", 0.42), ("shop", "jewelry", "jeweller", "محل مجوهرات", 0.43), ("shop", "perfumery", "perfume shop", "محل عطور", 0.43),
    ("shop", "cosmetics", "cosmetics shop", "محل مستحضرات تجميل", 0.42), ("shop", "hairdresser", "hairdresser", "صالون حلاقة", 0.42), ("shop", "beauty", "beauty salon", "صالون تجميل", 0.42), ("shop", "optician", "optician", "محل نظارات", 0.43),
    ("shop", "mobile_phone", "mobile phone shop", "محل هواتف", 0.43), ("shop", "electronics", "electronics shop", "محل إلكترونيات", 0.45), ("shop", "computer", "computer shop", "محل كمبيوتر", 0.43), ("shop", "books", "bookshop", "مكتبة", 0.45),
    ("shop", "stationery", "stationery shop", "قرطاسية", 0.42), ("shop", "furniture", "furniture shop", "محل أثاث", 0.43), ("shop", "hardware", "hardware shop", "محل أدوات", 0.42), ("shop", "doityourself", "hardware shop", "محل أدوات", 0.42), ("shop", "florist", "florist", "محل زهور", 0.43),
    ("shop", "toys", "toy shop", "محل ألعاب", 0.42), ("shop", "sports", "sports shop", "محل رياضة", 0.42), ("shop", "car", "car dealer", "معرض سيارات", 0.45), ("shop", "car_repair", "car repair", "كراج تصليح سيارات", 0.43), ("shop", "car_parts", "car parts shop", "قطع غيار سيارات", 0.42),
    ("shop", "tyres", "tyre shop", "محل إطارات", 0.42), ("shop", "laundry", "laundry", "مغسلة", 0.4), ("shop", "dry_cleaning", "laundry", "مغسلة", 0.4), ("shop", "travel_agency", "travel agency", "مكتب سفريات", 0.43), ("shop", "gift", "gift shop", "محل هدايا", 0.42),
    ("shop", "*", "shop", "محل", 0.4), ("tourism", "hotel", "hotel", "فندق", 0.55), ("tourism", "apartment", "holiday flats", "شقق فندقية", 0.43), ("tourism", "hostel", "hostel", "نزل", 0.43), ("tourism", "museum", "museum", "متحف", 0.6),
    ("tourism", "gallery", "art gallery", "معرض فني", 0.48), ("tourism", "attraction", "sight", "معلم سياحي", 0.58), ("tourism", "viewpoint", "viewpoint", "مطل", 0.42), ("tourism", "zoo", "zoo", "حديقة حيوان", 0.55), ("tourism", "theme_park", "theme park", "مدينة ترفيهية", 0.55), ("tourism", "aquarium", "aquarium", "حوض أسماك", 0.55),
    ("leisure", "park", "park", "حديقة", 0.5), ("leisure", "garden", "garden", "حديقة", 0.42), ("leisure", "playground", "playground", "ملعب أطفال", 0.38), ("leisure", "stadium", "stadium", "استاد", 0.55), ("leisure", "sports_centre", "sports club", "نادي رياضي", 0.47), ("leisure", "sports_hall", "sports hall", "صالة رياضية", 0.44),
    ("leisure", "fitness_centre", "gym", "نادي لياقة", 0.45), ("leisure", "swimming_pool", "swimming pool", "مسبح", 0.4), ("leisure", "marina", "marina", "مرسى", 0.48), ("leisure", "beach_resort", "beach resort", "منتجع شاطئي", 0.48), ("leisure", "golf_course", "golf course", "ملعب غولف", 0.48), ("leisure", "nature_reserve", "nature reserve", "محمية طبيعية", 0.5), ("leisure", "pitch", "sports ground", "ملعب", 0.36),
    ("office", "government", "government office", "جهة حكومية", 0.58), ("government", "*", "government office", "جهة حكومية", 0.58), ("office", "telecommunication", "telephone company", "شركة اتصالات", 0.46), ("office", "insurance", "insurance company", "شركة تأمين", 0.43), ("office", "lawyer", "lawyer", "مكتب محاماة", 0.4), ("office", "estate_agent", "estate agent", "مكتب عقار", 0.4),
    ("office", "ngo", "organisation", "جمعية", 0.44), ("office", "*", "office", "مكتب", 0.4), ("craft", "*", "workshop", "ورشة", 0.38), ("historic", "*", "historic place", "موقع تاريخي", 0.5), ("aeroway", "aerodrome", "airport", "مطار", 0.7), ("aeroway", "terminal", "airport terminal", "مبنى ركاب", 0.55),
    ("railway", "station", "railway station", "محطة قطار", 0.5), ("highway", "bus_stop", "bus stop", "موقف حافلات", 0.33), ("amenity", "ferry_terminal", "ferry terminal", "محطة عبّارات", 0.5), ("natural", "beach", "beach", "شاطئ", 0.5), ("natural", "bay", "bay", "خليج", 0.45), ("place", "island", "island", "جزيرة", 0.6), ("place", "islet", "small island", "جزيرة صغيرة", 0.45),
    ("man_made", "tower", "tower", "برج", 0.5), ("building", "mosque", "mosque", "مسجد", 0.45), ("building", "commercial", "business building", "مبنى تجاري", 0.4), ("building", "office", "office building", "مبنى مكاتب", 0.4), ("building", "hotel", "hotel", "فندق", 0.5), ("building", "government", "government building", "مبنى حكومي", 0.48), ("building", "public", "public building", "مبنى عام", 0.44),
    ("place", "city", "city", "مدينة", 0.72), ("place", "town", "town", "مدينة", 0.68), ("place", "suburb", "area", "منطقة", 0.66), ("place", "neighbourhood", "neighbourhood", "حي", 0.56), ("place", "quarter", "area", "منطقة", 0.58), ("place", "village", "village", "قرية", 0.55), ("place", "hamlet", "settlement", "تجمع سكني", 0.42),
];

const WORSHIP: [(&str, &str, &str); 3] = [("muslim", "mosque", "مسجد"), ("christian", "church", "كنيسة"), ("hindu", "temple", "معبد")];

/// The parts of a town, from OpenStreetMap's own borders and points.
#[derive(Default, Serialize, Deserialize)]
pub struct Areas {
    /// English and Arabic name, the border, and its size.
    borders: Vec<(Named, Border, f64)>,
    governorates: Vec<(Named, Border, f64)>,
    /// Areas are divided into numbered blocks, which people write into addresses.
    #[serde(default)]
    blocks: Vec<(String, Border)>,
    points: Vec<(Named, [f64; 2])>,
}

/// English and Arabic.
type Named = (String, String);
/// Rings of longitude and latitude. A point inside an odd number of them is inside.
type Border = Vec<Vec<[f64; 2]>>;

pub fn collect(recipe: &Recipe, osm: &Osm, mark: &str, work: &Work) -> Result<Option<Collected>, String> {
    let at = |name: &str| work.folder.join(name).to_string_lossy().into_owned();
    let (all, border, cut, named, lines) = (at("gulf.osm.pbf"), at("border.osm.pbf"), at("kuwait.osm.pbf"), at("named.osm.pbf"), at("places.jsonl"));
    let Some(changed) = fetch::renew(&osm.url, Path::new(&all), if Path::new(&cut).exists() { mark } else { "" }, fetch::LARGE)? else { return Ok(None) };
    run("osmium", &["tags-filter", "--overwrite", "-o", &border, &all, &format!("r/ISO3166-1={}", osm.country)])?;
    run("osmium", &["extract", "--overwrite", "--strategy=smart", "-p", &border, "-o", &cut, &all])?;
    run("osmium", &["tags-filter", "--overwrite", "-o", &named, &cut, "nwr/name", "nwr/name:en", "nwr/name:ar", "nwr/brand", "nwr/operator"])?;
    run("osmium", &["export", "--overwrite", "--output-format=geojsonseq", "--format-option=print_record_separator=false", "--add-unique-id=type_id", "--attributes=timestamp", "-o", &lines, &named])?;
    let text = std::fs::read_to_string(&lines).map_err(|e| format!("{lines}: {e}"))?;
    for file in [&all, &border, &named, &lines] {
        _ = std::fs::remove_file(file);
    }
    let things: Vec<Value> = text.lines().filter_map(|l| serde_json::from_str(l).ok()).collect();
    let areas = Areas::read(&things);
    std::fs::write(work.folder.join("areas.json"), serde_json::to_vec(&areas).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
    let documents = read(recipe, &osm.country, &things, &areas, work.now);
    if documents.len() < 1000 {
        return Err(format!("Only {} places came out of {} things, so something is wrong", documents.len(), things.len()));
    }
    // What has a name but no kind here, to see what is missing in `KINDS`.
    let mut strange: BTreeMap<String, usize> = BTreeMap::new();
    for thing in things.iter().filter(|t| kind(t).is_none()) {
        let name = ["amenity", "shop", "tourism", "leisure", "office", "healthcare", "craft", "place", "boundary", "highway", "landuse", "natural", "man_made", "building"].iter().find(|n| !tag(thing, n).is_empty());
        *strange.entry(name.map_or("?".into(), |n| format!("{n}={}", tag(thing, n)))).or_default() += 1;
    }
    let mut strange: Vec<(String, usize)> = strange.into_iter().collect();
    strange.sort_by_key(|(_, n)| std::cmp::Reverse(*n));
    println!("  kinds left out: {:?}", strange.iter().take(40).collect::<Vec<_>>());
    let with = |has: fn(&Document) -> bool| documents.iter().filter(|d| has(d)).count();
    println!(
        "  {} things; of {} places {} have an area, {} a phone, {} hours, {} a website, {} both languages",
        things.len(),
        documents.len(),
        with(|d| d.place.as_ref().is_some_and(|p| !p.address.is_empty())),
        with(|d| d.place.as_ref().is_some_and(|p| !p.phone.is_empty())),
        with(|d| d.place.as_ref().is_some_and(|p| !p.hours.is_empty())),
        with(|d| !d.website.is_empty()),
        with(|d| !d.names.is_empty())
    );
    Ok(Some(Collected { documents, mark: changed, left: None }))
}

fn read(recipe: &Recipe, country: &str, things: &[Value], areas: &Areas, now: Millis) -> Vec<Document> {
    let mut out: Vec<Document> = things.iter().filter_map(|t| place(recipe, country, t, areas, now)).collect();
    out.extend(streets(recipe, country, things, areas, now));
    // A shop is often there twice, as a point and as the outline of its house.
    let mut had: HashMap<(String, String), Vec<[f64; 2]>> = HashMap::new();
    out.sort_by_key(|d| std::cmp::Reverse(d.text.len() + d.website.len() + d.names.len()));
    out.retain(|d| {
        let Some(spot) = &d.place else { return true };
        let at = [spot.longitude, spot.latitude];
        let same = had.entry((words::key(&d.title), spot.kind.clone())).or_default();
        let new = same.iter().all(|other| metres(*other, at) > 120.0);
        if new {
            same.push(at);
        }
        new
    });
    out.sort_by(|a, b| a.url.cmp(&b.url));
    out
}

fn tag<'a>(thing: &'a Value, name: &str) -> &'a str {
    thing["properties"][name].as_str().unwrap_or_default().trim()
}

fn first<'a>(thing: &'a Value, names: &[&str]) -> &'a str {
    names.iter().map(|n| tag(thing, n)).find(|t| !t.is_empty()).unwrap_or_default()
}

fn is_arabic(text: &str) -> bool {
    text.chars().any(|c| ('\u{600}'..='\u{6ff}').contains(&c))
}

/// English and Arabic name, each empty when it isn't known. `name` is in either, or in both with a dash or slash between.
fn names(thing: &Value) -> Named {
    let (mut english, mut arabic) = (first(thing, &["name:en", "int_name", "brand:en", "operator:en"]).to_string(), first(thing, &["name:ar", "brand:ar", "operator:ar"]).to_string());
    for part in first(thing, &["name", "brand", "operator"]).split([';', '/', '|']).flat_map(|p| p.split(" - ")).map(str::trim).filter(|p| !p.is_empty()) {
        let into = if is_arabic(part) { &mut arabic } else { &mut english };
        if into.is_empty() {
            *into = part.to_string();
        }
    }
    (english, arabic)
}

/// The middle of a thing: of its points, which is near enough for a pin.
fn middle(thing: &Value) -> Option<[f64; 2]> {
    let (mut sum, mut count) = ([0.0, 0.0], 0.0);
    each_point(&thing["geometry"]["coordinates"], &mut |[x, y]| {
        sum[0] += x;
        sum[1] += y;
        count += 1.0;
    });
    (count > 0.0).then(|| [sum[0] / count, sum[1] / count])
}

fn each_point(value: &Value, give: &mut impl FnMut([f64; 2])) {
    let Some(list) = value.as_array() else { return };
    if let (Some(x), Some(y)) = (list.first().and_then(Value::as_f64), list.get(1).and_then(Value::as_f64)) {
        give([x, y]);
    } else {
        list.iter().for_each(|v| each_point(v, give));
    }
}

pub fn metres(a: [f64; 2], b: [f64; 2]) -> f64 {
    let x = (a[0] - b[0]) * 111_320.0 * a[1].to_radians().cos();
    let y = (a[1] - b[1]) * 110_570.0;
    x.hypot(y)
}

fn inside(border: &Border, [x, y]: [f64; 2]) -> bool {
    border.iter().filter(|ring| ring.iter().zip(ring.iter().cycle().skip(1)).filter(|(a, b)| (a[1] > y) != (b[1] > y) && x < (b[0] - a[0]) * (y - a[1]) / (b[1] - a[1]) + a[0]).count() % 2 == 1).count() % 2 == 1
}

fn border(thing: &Value) -> Option<(Border, f64)> {
    let coordinates = &thing["geometry"]["coordinates"];
    let rings: Vec<&Value> = match thing["geometry"]["type"].as_str()? {
        "Polygon" => coordinates.as_array()?.iter().collect(),
        "MultiPolygon" => coordinates.as_array()?.iter().flat_map(|p| p.as_array().into_iter().flatten()).collect(),
        _ => return None,
    };
    let rings: Border = rings
        .into_iter()
        .map(|ring| {
            let mut out = vec![];
            each_point(ring, &mut |p| out.push(p));
            out
        })
        .collect();
    let size = |ring: &Vec<[f64; 2]>| ring.iter().zip(ring.iter().skip(1)).map(|(a, b)| a[0] * b[1] - b[0] * a[1]).sum::<f64>().abs();
    let size = rings.iter().map(size).sum();
    Some((rings, size))
}

/// `Salmiya - Block 2` is block 2 of Salmiya, `Block 2` one of whatever lies around it.
fn apart((english, arabic): Named) -> (Named, Option<String>) {
    static BLOCK: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)^(.*?)[\s,،–-]*\b(?:block|قطعة|قطعه|ق)\s*\(?(\d+\s?[a-zأ-ي]?)\)?$").expect("a rule of our own"));
    let cut = |name: &str| BLOCK.captures(name).map(|c| (c[1].trim().to_string(), c[2].to_string()));
    match (cut(&english), cut(&arabic)) {
        (None, None) => ((english, arabic), None),
        (one, two) => {
            let number = one.as_ref().or(two.as_ref()).map(|c| c.1.clone());
            ((one.map_or(english, |c| c.0), two.map_or(arabic, |c| c.0)), number)
        }
    }
}

/// One spelling for an area: the one the engine knows, when it knows it.
fn known((english, arabic): Named) -> Named {
    match places::find(&english).or_else(|| places::find(&arabic)).filter(|p| p.country == "KW" && p.size == places::Size::Area) {
        Some(place) => (place.name.to_string(), place.arabic.to_string()),
        None => (english, arabic),
    }
}

impl Areas {
    /// As the last look at OpenStreetMap left them, for other collections of places.
    pub fn load(folder: &Path) -> Result<Areas, String> {
        let file = folder.join("areas.json");
        serde_json::from_slice(&std::fs::read(&file).map_err(|e| format!("{}: {e}", file.display()))?).map_err(|e| e.to_string())
    }

    fn read(things: &[Value]) -> Areas {
        let mut areas = Areas::default();
        for thing in things {
            let level: u8 = tag(thing, "admin_level").parse().unwrap_or(0);
            let is_place = matches!(tag(thing, "place"), "suburb" | "town" | "quarter" | "neighbourhood" | "village" | "city");
            if !is_place && !(4..=10).contains(&level) || names(thing) == Named::default() {
                continue;
            }
            let (name, block) = apart(names(thing));
            match border(thing) {
                Some((border, size)) if level == 4 => areas.governorates.push((names(thing), border, size)),
                Some((border, size)) => {
                    areas.blocks.extend(block.map(|b| (b, border.clone())));
                    if name != Named::default() {
                        areas.borders.push((known(name), border, size));
                    }
                }
                None if is_place && tag(thing, "place") != "city" && name != Named::default() => areas.points.extend(middle(thing).map(|m| (known(name), m))),
                None => {}
            }
        }
        areas.borders.sort_by(|a, b| a.2.total_cmp(&b.2));
        areas
    }

    /// The number of the block a point lies in.
    pub fn block(&self, at: [f64; 2]) -> &str {
        self.blocks.iter().find(|(_, border)| inside(border, at)).map_or("", |(number, _)| number)
    }

    /// The area a point lies in and its governorate, each in both languages, as far as known.
    pub fn of(&self, at: [f64; 2]) -> (Named, Named) {
        let within = |list: &[(Named, Border, f64)]| list.iter().find(|(_, border, _)| inside(border, at)).map(|(name, ..)| name.clone());
        let near = || self.points.iter().map(|(name, p)| (name, metres(*p, at))).filter(|(_, m)| *m < 2500.0).min_by(|a, b| a.1.total_cmp(&b.1)).map(|(name, _)| name.clone());
        (within(&self.borders).or_else(near).unwrap_or_default(), within(&self.governorates).unwrap_or_default())
    }
}

fn kind(thing: &Value) -> Option<(&'static str, &'static str, f64)> {
    let (_, _, english, arabic, standing) = *KINDS.iter().find(|(name, value, ..)| {
        let has = tag(thing, name);
        !has.is_empty() && has != "no" && (*value == "*" && has != "vacant" || has == *value)
    })?;
    if english == "place of worship" {
        let (_, english, arabic) = WORSHIP.iter().find(|(religion, ..)| tag(thing, "religion") == *religion)?;
        return Some((english, arabic, standing));
    }
    Some((english, arabic, standing))
}

/// `a12` is the area of way 6, `a13` of relation 6.
fn address(thing: &Value) -> Option<String> {
    let id = thing["id"].as_str()?;
    let (sort, number) = (id.get(..1)?, id.get(1..)?.parse::<u64>().ok()?);
    let (sort, number) = match sort {
        "n" => ("node", number),
        "w" => ("way", number),
        "r" => ("relation", number),
        "a" if number % 2 == 0 => ("way", number / 2),
        "a" => ("relation", number / 2),
        _ => return None,
    };
    Some(format!("https://www.openstreetmap.org/{sort}/{number}"))
}

fn place(recipe: &Recipe, country: &str, thing: &Value, areas: &Areas, now: Millis) -> Option<Document> {
    let (kind_english, kind_arabic, standing) = kind(thing)?;
    // What the armed forces use and what people live in isn't for a search.
    if !tag(thing, "military").is_empty() || tag(thing, "landuse") == "military" || tag(thing, "access") == "private" && kind_english == "car park" {
        return None;
    }
    let at = middle(thing)?;
    let (mut english, arabic) = names(thing);
    if english.is_empty() && arabic.is_empty() {
        return None;
    }
    let is_area = matches!(tag(thing, "place"), "city" | "town" | "suburb" | "neighbourhood" | "quarter" | "village");
    let mut more = vec![arabic.clone()];
    if is_area {
        let (one, _) = known((english.clone(), arabic.clone()));
        if words::key(&one) != words::key(&english) {
            more.push(std::mem::replace(&mut english, one));
        }
    }
    for other in ["alt_name", "alt_name:en", "alt_name:ar", "old_name", "short_name", "official_name", "brand", "brand:ar"] {
        more.extend(tag(thing, other).split(';').map(|n| n.trim().to_string()));
    }
    let title = if english.is_empty() { arabic.clone() } else { english };
    let mut had = vec![words::key(&title)];
    more.retain(|n| {
        let key = words::key(n);
        let new = !key.is_empty() && !had.contains(&key);
        had.push(key);
        new
    });
    let (area, governorate) = areas.of(at);
    let list = |parts: &[&str], between: &str| parts.iter().filter(|p| !p.is_empty()).copied().collect::<Vec<_>>().join(between);
    let mut lines = vec![];
    let in_english = list(&[if is_area { "" } else { &area.0 }, &governorate.0, "Kuwait"], ", ");
    let in_arabic = list(&[if is_area { "" } else { &area.1 }, &governorate.1, "الكويت"], "، ");
    let big = kind_english[..1].to_uppercase() + &kind_english[1..];
    lines.push(format!("{big} in {in_english}."));
    lines.push(format!("{kind_arabic} في {in_arabic}."));
    let cuisine = tag(thing, "cuisine").replace('_', " ").replace(';', ", ");
    if !cuisine.is_empty() {
        lines.push(format!("Cuisine: {cuisine}."));
    }
    let about = first(thing, &["description:en", "description", "description:ar"]);
    lines.push(crate::marks::sentence(about, 300).to_string());
    lines.retain(|l| !l.is_empty());
    let block = Some(tag(thing, "addr:block")).filter(|b| !b.is_empty()).unwrap_or_else(|| areas.block(at));
    let street = first(thing, &["addr:street:en", "addr:street"]);
    let place_address = list(
        &[&area.0, &if block.is_empty() { String::new() } else { format!("Block {block}") }, street, &if tag(thing, "addr:housenumber").is_empty() { String::new() } else { format!("No. {}", tag(thing, "addr:housenumber")) }],
        ", ",
    );
    let website = first(thing, &["website", "contact:website", "url"]);
    let website = if website.is_empty() || website.contains("://") { website.to_string() } else { format!("https://{website}") };
    Some(Document {
        url: address(thing)?,
        title,
        names: more.into_iter().take(8).collect(),
        text: lines.join("\n"),
        short: if area.0.is_empty() || is_area { format!("{kind_english} in Kuwait") } else { format!("{kind_english} in {}", area.0) },
        region: Some(country.to_string()),
        date: changed(thing),
        seen: now,
        kind: SearchKind::Maps,
        collection: recipe.id.clone(),
        site: "OpenStreetMap".into(),
        // Somewhere people wrote more about is better known.
        standing: (standing + if tag(thing, "wikidata").is_empty() { 0.0 } else { 0.12 } + if website.is_empty() { 0.0 } else { 0.03 }).min(0.9),
        adult: Some(false),
        website: Some(website).filter(|w| (w.starts_with("https://") || w.starts_with("http://")) && !w.contains(char::is_whitespace)).unwrap_or_default(),
        place: Some(Spot {
            latitude: (at[1] * 1e6).round() / 1e6,
            longitude: (at[0] * 1e6).round() / 1e6,
            address: place_address,
            kind: kind_english.to_string(),
            phone: first(thing, &["phone", "contact:phone", "contact:mobile"]).to_string(),
            hours: tag(thing, "opening_hours").to_string(),
        }),
        ..Default::default()
    })
}

/// When somebody last changed it, as osmium gives it: seconds since 1970, or written out.
fn changed(thing: &Value) -> Option<Millis> {
    let at = &thing["properties"]["@timestamp"];
    at.as_f64().map(|s| s * 1000.0).or_else(|| at.as_str()?.parse::<jiff::Timestamp>().ok().map(|t| t.as_millisecond() as Millis)).filter(|t| *t > 0.0)
}

/// A street is many pieces. In each area its pieces are one document, at the piece in the middle.
fn streets(recipe: &Recipe, country: &str, things: &[Value], areas: &Areas, now: Millis) -> Vec<Document> {
    type Pieces<'a> = Vec<(&'a Value, [f64; 2])>;
    let mut all: BTreeMap<(Named, String), (Named, Pieces)> = BTreeMap::new();
    for thing in things {
        if !matches!(tag(thing, "highway"), "motorway" | "trunk" | "primary" | "secondary" | "tertiary" | "residential" | "unclassified" | "living_street" | "pedestrian") || thing["geometry"]["type"] != "LineString" {
            continue;
        }
        let name = names(thing);
        // `Street 5` is in every block of the country.
        let plain = |n: &str| words::split(n).iter().all(|w| w.exact.chars().all(|c| c.is_numeric()) || matches!(w.exact.as_str(), "street" | "st" | "road" | "block" | "lane" | "avenue" | "شارع" | "طريق" | "قطعه" | "قطعة" | "جاده" | "جادة") || w.exact.chars().count() == 1);
        if plain(&name.0) && plain(&name.1) {
            continue;
        }
        let Some(at) = middle(thing) else { continue };
        let (area, _) = areas.of(at);
        all.entry((name, area.0.clone())).or_insert_with(|| (area, vec![])).1.push((thing, at));
    }
    all.into_iter()
        .filter_map(|(((english, arabic), _), (area, pieces))| {
            let (thing, at) = &pieces[pieces.len() / 2];
            let title = if english.is_empty() { arabic.clone() } else { english.clone() };
            let (here, here_arabic) = (if area.0.is_empty() { "Kuwait".to_string() } else { format!("{}, Kuwait", area.0) }, if area.1.is_empty() { "الكويت".to_string() } else { format!("{}، الكويت", area.1) });
            Some(Document {
                url: address(thing)?,
                names: Some(arabic).filter(|a| !a.is_empty() && *a != title).into_iter().collect(),
                title,
                text: format!("Street in {here}.\nشارع في {here_arabic}."),
                short: format!("street in {}", if area.0.is_empty() { "Kuwait" } else { &area.0 }),
                region: Some(country.to_string()),
                date: changed(thing),
                seen: now,
                kind: SearchKind::Maps,
                collection: recipe.id.clone(),
                site: "OpenStreetMap".into(),
                standing: if matches!(tag(thing, "highway"), "motorway" | "trunk" | "primary") { 0.5 } else { 0.38 },
                adult: Some(false),
                place: Some(Spot { latitude: (at[1] * 1e6).round() / 1e6, longitude: (at[0] * 1e6).round() / 1e6, address: area.0, kind: "street".into(), ..Default::default() }),
                ..Default::default()
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn point(id: &str, at: [f64; 2], tags: Value) -> Value {
        json!({"type": "Feature", "id": id, "geometry": {"type": "Point", "coordinates": at}, "properties": tags})
    }

    fn square(id: &str, from: [f64; 2], size: f64, tags: Value) -> Value {
        let [x, y] = from;
        json!({"type": "Feature", "id": id, "geometry": {"type": "MultiPolygon", "coordinates": [[[[x, y], [x + size, y], [x + size, y + size], [x, y + size], [x, y]]]]}, "properties": tags})
    }

    #[test]
    fn a_place_has_both_names_its_area_and_what_one_needs_to_go_there() {
        let recipe = crate::list::read().unwrap().into_iter().find(|r| r.id == "kuwait-places").unwrap();
        let street = |id: &str, x: f64| json!({"id": id, "geometry": {"type": "LineString", "coordinates": [[x, 29.335], [x + 0.001, 29.335]]}, "properties": {"highway": "secondary", "name": "شارع سالم المبارك", "name:en": "Salem Al Mubarak Street"}});
        let things = [
            square("a3", [47.9, 29.2], 0.3, json!({"admin_level": "4", "boundary": "administrative", "name": "محافظة حولي", "name:en": "Hawalli Governorate"})),
            square("a12", [48.05, 29.32], 0.04, json!({"place": "suburb", "name": "السالمية", "name:en": "As Sālimīyah"})),
            square("a16", [48.051, 29.325], 0.01, json!({"admin_level": "10", "name:en": "Salmiya - Block 2", "name:ar": "السالمية - قطعة 2"})),
            square("a18", [48.065, 29.325], 0.008, json!({"admin_level": "10", "name": "قطعة 3"})),
            point("n7", [48.07, 29.33], json!({"amenity": "pharmacy", "name": "صيدلية الدواء - Dawa Pharmacy", "phone": "+965 1", "opening_hours": "24/7", "website": "dawa.example", "addr:block": "4", "@timestamp": 1_700_000_000})),
            square("a14", [48.0700, 29.3300], 0.0001, json!({"amenity": "pharmacy", "name:en": "Dawa Pharmacy"})),
            point("n8", [48.07, 29.33], json!({"amenity": "place_of_worship", "religion": "muslim", "name": "مسجد"})),
            point("n9", [48.07, 29.33], json!({"amenity": "bench", "name": "Bench"})),
            point("n10", [48.07, 29.33], json!({"military": "base", "office": "government", "name": "Base"})),
            street("w1", 48.06),
            street("w2", 48.061),
            json!({"id": "w3", "geometry": {"type": "LineString", "coordinates": [[48.06, 29.33], [48.061, 29.33]]}, "properties": {"highway": "residential", "name": "شارع 5", "name:en": "Street 5"}}),
        ];
        let found = read(&recipe, "KW", &things, &Areas::read(&things), 9.0);
        let at = |url: &str| found.iter().find(|d| d.url.ends_with(url)).unwrap();
        assert_eq!(found.len(), 4, "{:?}", found.iter().map(|d| &d.title).collect::<Vec<_>>());
        let pharmacy = at("node/7");
        assert_eq!((pharmacy.title.as_str(), pharmacy.names.as_slice()), ("Dawa Pharmacy", &["صيدلية الدواء".to_string()][..]));
        assert_eq!(pharmacy.text, "Pharmacy in Salmiya, Hawalli Governorate, Kuwait.\nصيدلية في السالمية، محافظة حولي، الكويت.");
        let spot = pharmacy.place.clone().unwrap();
        assert_eq!((spot.address.as_str(), spot.phone.as_str(), spot.hours.as_str(), spot.kind.as_str()), ("Salmiya, Block 4", "+965 1", "24/7", "pharmacy"));
        assert_eq!((pharmacy.website.as_str(), pharmacy.date), ("https://dawa.example", Some(1_700_000_000_000.0)));
        let mosque = at("node/8").place.clone().unwrap();
        // A block alone is no area: the one around it counts.
        assert_eq!((mosque.kind.as_str(), mosque.address.as_str()), ("mosque", "Salmiya, Block 3"));
        let area = at("way/6");
        assert_eq!((area.title.as_str(), area.names.as_slice()), ("Salmiya", &["السالمية".to_string(), "As Sālimīyah".into()][..]));
        assert!(found.iter().any(|d| d.title == "Salem Al Mubarak Street" && d.short == "street in Salmiya"));
    }

    #[test]
    fn a_block_is_taken_from_the_name_of_its_area() {
        let named = |a: &str, b: &str| (a.to_string(), b.to_string());
        for (name, area, block) in [
            (named("Salmiya - Block 2", "السالمية - قطعة 2"), named("Salmiya", "السالمية"), Some("2")),
            (named("Block 12A", ""), named("", ""), Some("12A")),
            (named("", "قطعة ٣ب"), named("", ""), Some("٣ب")),
            (named("Ahmadi", "الأحمدي"), named("Ahmadi", "الأحمدي"), None),
            (named("Blockbuster 5", ""), named("Blockbuster 5", ""), None),
        ] {
            assert_eq!(apart(name), (area, block.map(str::to_string)));
        }
    }

    #[test]
    fn inside_a_border_and_not_in_its_hole() {
        let ring = |x: f64, s: f64| vec![[x, x], [x + s, x], [x + s, x + s], [x, x + s], [x, x]];
        let border = vec![ring(0.0, 10.0), ring(4.0, 2.0)];
        assert!(inside(&border, [1.0, 1.0]) && !inside(&border, [5.0, 5.0]) && !inside(&border, [11.0, 1.0]));
        assert!(metres([48.0, 29.0], [48.0, 29.001]) > 110.0 && metres([48.0, 29.0], [48.001, 29.0]) < 98.0);
    }
}
