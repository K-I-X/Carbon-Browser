//! Places of Kuwait from Overture Maps, to fill what OpenStreetMap lacks. Overture's own tool fetches them; each record says where
//! it comes from, and only sources whose licence we know go in. Documents stay apart from OpenStreetMap's: nothing is mixed.
use crate::{
    fetch::run,
    list::{Collected, Recipe, Work},
    osm::{Areas, metres},
};
use serde::Deserialize;
use serde_json::Value;
use std::collections::{BTreeMap, HashMap, HashSet};
use vanta_core::api::{
    Millis,
    search::{SearchKind, Spot},
};
use vanta_search::{index::Document, words};

#[derive(Debug, Clone, Deserialize)]
pub struct Overture {
    /// West, south, east, north.
    r#box: String,
    /// ISO 3166 of the country.
    country: String,
    /// How sure Overture has to be that a place exists, 0 to 1.
    sure: f64,
    /// Collections whose places aren't said twice.
    pub besides: Vec<String>,
}

pub const CODE: &str = concat!(include_str!("overture.rs"), include_str!("osm.rs"));

/// Overture's plain category, then English, Arabic, and how likely it is what was meant. What isn't here stays out:
/// services without a door to walk through, and what people do at home.
#[rustfmt::skip]
const KINDS: &[(&str, &str, &str, f64)] = &[
    ("pharmacy", "pharmacy", "صيدلية", 0.48), ("drugstore", "pharmacy", "صيدلية", 0.48), ("hospital", "hospital", "مستشفى", 0.58), ("clinic", "clinic", "عيادة", 0.47), ("medical_center", "medical centre", "مركز طبي", 0.47), ("doctor", "doctor's practice", "عيادة طبيب", 0.4),
    ("dentist", "dentist", "طبيب أسنان", 0.43), ("dental_clinic", "dentist", "طبيب أسنان", 0.43), ("veterinarian", "vet", "عيادة بيطرية", 0.4), ("optician", "optician", "محل نظارات", 0.41), ("eyewear_store", "optician", "محل نظارات", 0.41),
    ("restaurant", "restaurant", "مطعم", 0.47), ("fast_food_restaurant", "fast food", "مطعم وجبات سريعة", 0.45), ("casual_eatery", "restaurant", "مطعم", 0.45), ("cafe", "café", "مقهى", 0.46), ("coffee_shop", "café", "مقهى", 0.46), ("bakery", "bakery", "مخبز", 0.43), ("dessert_shop", "sweet shop", "محل حلويات", 0.42), ("ice_cream_shop", "ice cream shop", "محل آيس كريم", 0.41), ("juice_bar", "juice shop", "محل عصائر", 0.41),
    ("hotel", "hotel", "فندق", 0.52), ("resort", "beach resort", "منتجع", 0.48), ("museum", "museum", "متحف", 0.56), ("art_gallery", "art gallery", "معرض فني", 0.45), ("cinema", "cinema", "سينما", 0.5), ("movie_theater", "cinema", "سينما", 0.5), ("theatre", "theatre", "مسرح", 0.46), ("amusement_park", "theme park", "مدينة ترفيهية", 0.5), ("park", "park", "حديقة", 0.46), ("beach", "beach", "شاطئ", 0.46), ("aquarium", "aquarium", "حوض أسماك", 0.5), ("historic_site", "historic place", "موقع تاريخي", 0.48), ("monument", "sight", "معلم سياحي", 0.48), ("stadium_arena", "stadium", "استاد", 0.5),
    ("bank", "bank", "بنك", 0.47), ("bank_credit_union", "bank", "بنك", 0.47), ("atm", "cash machine", "صراف آلي", 0.36), ("currency_exchange", "money exchange", "محل صرافة", 0.43), ("gas_station", "petrol station", "محطة وقود", 0.43), ("car_dealer", "car dealer", "معرض سيارات", 0.43), ("auto_repair", "car repair", "كراج تصليح سيارات", 0.41), ("automotive_repair", "car repair", "كراج تصليح سيارات", 0.41), ("car_wash", "car wash", "غسيل سيارات", 0.39), ("car_rental", "car rental", "تأجير سيارات", 0.43), ("car_rental_agency", "car rental", "تأجير سيارات", 0.43), ("auto_parts_store", "car parts shop", "قطع غيار سيارات", 0.4), ("tire_shop", "tyre shop", "محل إطارات", 0.4),
    ("supermarket", "supermarket", "سوبرماركت", 0.47), ("grocery_store", "supermarket", "سوبرماركت", 0.45), ("convenience_store", "grocery", "بقالة", 0.41), ("shopping_mall", "shopping centre", "مجمع تجاري", 0.58), ("department_store", "department store", "متجر متعدد الأقسام", 0.46), ("clothing_store", "clothes shop", "محل ملابس", 0.4), ("fashion_and_apparel_store", "clothes shop", "محل ملابس", 0.4), ("shoe_store", "shoe shop", "محل أحذية", 0.4), ("jewelry_store", "jeweller", "محل مجوهرات", 0.41), ("electronics_store", "electronics shop", "محل إلكترونيات", 0.43), ("mobile_phone_store", "mobile phone shop", "محل هواتف", 0.41), ("computer_store", "computer shop", "محل كمبيوتر", 0.41), ("furniture_store", "furniture shop", "محل أثاث", 0.41), ("bookstore", "bookshop", "مكتبة", 0.43), ("hardware_store", "hardware shop", "محل أدوات", 0.4), ("cosmetics_store", "cosmetics shop", "محل مستحضرات تجميل", 0.4), ("perfume_store", "perfume shop", "محل عطور", 0.41), ("toy_store", "toy shop", "محل ألعاب", 0.4), ("sporting_goods_store", "sports shop", "محل رياضة", 0.4), ("flower_shop", "florist", "محل زهور", 0.41), ("florist", "florist", "محل زهور", 0.41), ("gift_shop", "gift shop", "محل هدايا", 0.4), ("pet_store", "pet shop", "محل حيوانات أليفة", 0.41), ("butcher_shop", "butcher", "ملحمة", 0.4),
    ("gym", "gym", "نادي رياضي", 0.44), ("fitness_center", "gym", "نادي رياضي", 0.44), ("sports_club", "sports club", "نادي رياضي", 0.43), ("beauty_salon", "beauty salon", "صالون تجميل", 0.4), ("hair_salon", "hairdresser", "صالون حلاقة", 0.4), ("barber", "hairdresser", "صالون حلاقة", 0.4), ("spa", "spa", "سبا", 0.41), ("laundry", "laundry", "مغسلة", 0.38), ("dry_cleaner", "laundry", "مغسلة", 0.38), ("tailor", "tailor", "خياط", 0.39),
    ("school", "school", "مدرسة", 0.46), ("elementary_school", "school", "مدرسة", 0.46), ("high_school", "school", "مدرسة", 0.46), ("preschool", "kindergarten", "روضة أطفال", 0.41), ("college_university", "university", "جامعة", 0.52), ("library", "library", "مكتبة عامة", 0.46), ("mosque", "mosque", "مسجد", 0.43), ("church", "church", "كنيسة", 0.43), ("embassy", "embassy", "سفارة", 0.54), ("government_office", "government office", "جهة حكومية", 0.5), ("police_station", "police station", "مخفر شرطة", 0.48), ("fire_station", "fire station", "مركز إطفاء", 0.46), ("post_office", "post office", "مكتب بريد", 0.46), ("airport", "airport", "مطار", 0.6), ("travel_agency", "travel agency", "مكتب سفريات", 0.41),
    // Overture's wider words, which it uses when it knows no more.
    ("bank_or_credit_union", "bank", "بنك", 0.47), ("financial_service", "financial services", "خدمات مالية", 0.39), ("pharmacy_and_drug_store", "pharmacy", "صيدلية", 0.48), ("outpatient_care_facility", "clinic", "عيادة", 0.45), ("health_care", "clinic", "عيادة", 0.44), ("diagnostics_imaging_or_lab_service", "medical laboratory", "مختبر طبي", 0.44), ("wellness_service", "wellness centre", "مركز صحة وعافية", 0.39),
    ("food_and_beverage_store", "food shop", "محل مواد غذائية", 0.41), ("smoothie_juice_bar", "juice shop", "محل عصائر", 0.42), ("food_and_drink", "restaurant", "مطعم", 0.42), ("lounge", "lounge", "لاونج", 0.41), ("lodging", "place to stay", "مكان إقامة", 0.46), ("private_lodging", "holiday flats", "شقق فندقية", 0.41), ("arcade", "games arcade", "صالة ألعاب", 0.42), ("arts_and_entertainment", "entertainment", "ترفيه", 0.4), ("event_venue", "event hall", "قاعة مناسبات", 0.41), ("event_or_party_service", "event service", "خدمات مناسبات", 0.39),
    ("automotive_service", "car service", "خدمة سيارات", 0.41), ("auto_dealer", "car dealer", "معرض سيارات", 0.43), ("vehicle_parts_store", "car parts shop", "قطع غيار سيارات", 0.4), ("shopping", "shop", "محل", 0.38), ("specialty_store", "shop", "محل", 0.38), ("hardware_home_and_garden_store", "home and hardware shop", "محل أدوات ومستلزمات منزلية", 0.41), ("personal_care_and_beauty_store", "cosmetics shop", "محل مستحضرات تجميل", 0.4), ("flowers_and_gifts_store", "flower and gift shop", "محل زهور وهدايا", 0.41), ("books_music_and_video_store", "bookshop", "مكتبة", 0.42), ("arts_crafts_and_hobby_store", "craft and hobby shop", "محل هوايات", 0.4),
    ("personal_or_beauty_service", "beauty and care", "عناية وتجميل", 0.39), ("animal_or_pet_service", "pet service", "خدمات حيوانات أليفة", 0.4), ("home_service", "home service", "خدمات منزلية", 0.39), ("printing_service", "print shop", "مطبعة", 0.4), ("rental_service", "rental", "تأجير", 0.38), ("real_estate_service", "estate agent", "مكتب عقارات", 0.39), ("travel_service", "travel agency", "مكتب سفريات", 0.41), ("telecommunications_service", "telephone company", "شركة اتصالات", 0.42), ("attorney_or_law_firm", "lawyer", "مكتب محاماة", 0.41),
    ("sport_or_fitness_facility", "sports centre", "مركز رياضي", 0.43), ("sport_league", "sports club", "نادي رياضي", 0.41), ("place_of_learning", "training centre", "مركز تعليمي", 0.41), ("specialty_school", "training centre", "مركز تعليمي", 0.41), ("education", "training centre", "مركز تعليمي", 0.4), ("campus_building", "university building", "مبنى جامعي", 0.38), ("muslim_place_of_worship", "mosque", "مسجد", 0.43), ("christian_place_of_worship", "church", "كنيسة", 0.43), ("social_or_community_service", "organisation", "جمعية", 0.4), ("community_and_government", "government office", "جهة حكومية", 0.42),
    ("corporate_or_business_office", "office", "مكتب", 0.37), ("professional_service", "office", "مكتب", 0.37), ("b2b_service", "office", "مكتب", 0.37), ("building_or_construction_service", "building company", "شركة مقاولات", 0.38),
];

/// Where a record comes from, and its licence, as docs.overturemaps.org/attribution says.
const SOURCES: [(&str, &str); 4] = [("meta", "CDLA-Permissive-2.0"), ("microsoft", "CDLA-Permissive-2.0"), ("foursquare", "Apache-2.0"), ("alltheplaces", "CC0-1.0")];

pub fn collect(recipe: &Recipe, overture: &Overture, mark: &str, known: &[Document], work: &Work) -> Result<Option<Collected>, String> {
    let release = String::from_utf8_lossy(&run("overturemaps", &["releases", "latest"])?).trim().to_string();
    if release == mark {
        return Ok(None);
    }
    let file = work.folder.join("overture.jsonl").to_string_lossy().into_owned();
    run("overturemaps", &["download", &format!("--bbox={}", overture.r#box), "-f", "geojsonseq", "--type=place", "-o", &file])?;
    let text = std::fs::read_to_string(&file).map_err(|e| format!("{file}: {e}"))?;
    _ = std::fs::remove_file(&file);
    let things: Vec<Value> = text.lines().filter_map(|l| serde_json::from_str(l.trim_start_matches('\u{1e}')).ok()).collect();
    let documents = read(recipe, overture, &things, &Areas::load(&work.folder)?, known, work.now);
    if documents.len() < 1000 {
        return Err(format!("Only {} places came out of {} things, so something is wrong", documents.len(), things.len()));
    }
    Ok(Some(Collected { documents, mark: release, left: None }))
}

fn read(recipe: &Recipe, overture: &Overture, things: &[Value], areas: &Areas, known: &[Document], now: Millis) -> Vec<Document> {
    let mut out: Vec<Document> = vec![];
    let mut near = Near::default();
    known.iter().for_each(|d| near.add(d));
    let mut why: BTreeMap<&str, usize> = BTreeMap::new();
    let mut strange: BTreeMap<String, usize> = BTreeMap::new();
    let mut unknown: BTreeMap<&str, usize> = BTreeMap::new();
    let mut things: Vec<&Value> = things.iter().collect();
    things.sort_by(|a, b| b["properties"]["confidence"].as_f64().unwrap_or(0.0).total_cmp(&a["properties"]["confidence"].as_f64().unwrap_or(0.0)));
    for thing in things {
        match place(recipe, overture, thing, areas, now) {
            Ok(found) if near.has(&found) => *why.entry("known already").or_default() += 1,
            Ok(found) => {
                near.add(&found);
                out.push(found);
            }
            Err(reason) => {
                if reason == "another kind" {
                    *strange.entry(thing["properties"]["basic_category"].as_str().unwrap_or("?").to_string()).or_default() += 1;
                }
                if reason == "a source we don't know" {
                    *unknown.entry(thing["properties"]["sources"][0]["dataset"].as_str().unwrap_or("?")).or_default() += 1;
                }
                *why.entry(reason).or_default() += 1;
            }
        }
    }
    let mut strange: Vec<(String, usize)> = strange.into_iter().collect();
    strange.sort_by_key(|(_, n)| std::cmp::Reverse(*n));
    let with = |has: fn(&Spot) -> bool| out.iter().filter(|d| d.place.as_ref().is_some_and(has)).count();
    println!("  left out: {why:?}; sources: {unknown:?}\n  kinds left out: {:?}", strange.iter().take(40).collect::<Vec<_>>());
    println!("  of {} places {} have a phone, {} a website", out.len(), with(|p| !p.phone.is_empty()), out.iter().filter(|d| !d.website.is_empty()).count());
    out.sort_by(|a, b| a.url.cmp(&b.url));
    out
}

fn place(recipe: &Recipe, overture: &Overture, thing: &Value, areas: &Areas, now: Millis) -> Result<Document, &'static str> {
    let about = &thing["properties"];
    if about["addresses"][0]["country"] != overture.country.as_str() {
        return Err("another country");
    }
    if about["confidence"].as_f64().unwrap_or(0.0) < overture.sure || about["operating_status"].as_str().is_some_and(|s| s != "open") {
        return Err("closed or unsure");
    }
    let source = about["sources"].as_array().into_iter().flatten().find(|s| s["property"].as_str().unwrap_or_default().is_empty()).ok_or("no source")?;
    let dataset = source["dataset"].as_str().unwrap_or_default().to_lowercase();
    let (_, licence) = SOURCES.iter().find(|(name, _)| dataset.starts_with(name)).ok_or("a source we don't know")?;
    let category = about["basic_category"].as_str().unwrap_or_default();
    let (_, kind, kind_arabic, standing) = *KINDS.iter().find(|(name, ..)| *name == category).ok_or("another kind")?;
    let (Some(longitude), Some(latitude)) = (thing["geometry"]["coordinates"][0].as_f64(), thing["geometry"]["coordinates"][1].as_f64()) else { return Err("no position") };
    let title = about["names"]["primary"].as_str().unwrap_or_default().split_whitespace().collect::<Vec<_>>().join(" ");
    if !(2..=90).contains(&title.chars().count()) {
        return Err("no name");
    }
    let mut had = HashSet::from([words::key(&title)]);
    let common = ["en", "ar"].iter().filter_map(|l| about["names"]["common"][*l].as_str());
    let names: Vec<String> = common.chain(about["brand"]["names"]["primary"].as_str()).filter(|n| !n.trim().is_empty() && had.insert(words::key(n))).map(str::to_string).collect();
    let ((area, area_arabic), (governorate, governorate_arabic)) = areas.of([longitude, latitude]);
    let list = |parts: [&str; 3], between: &str| parts.iter().filter(|p| !p.is_empty()).copied().collect::<Vec<_>>().join(between);
    let text = format!(
        "{}{} in {}.\n{kind_arabic} في {}.",
        kind[..1].to_uppercase(),
        &kind[1..],
        list([&area, &governorate, "Kuwait"], ", "),
        list([&area_arabic, &governorate_arabic, "الكويت"], "، ")
    );
    let first = |field: &str| about[field][0].as_str().unwrap_or_default().trim().to_string();
    let website = Some(first("websites")).filter(|w| (w.starts_with("https://") || w.starts_with("http://")) && !w.contains(char::is_whitespace)).unwrap_or_default();
    let (latitude, longitude) = ((latitude * 1e6).round() / 1e6, (longitude * 1e6).round() / 1e6);
    let block = areas.block([longitude, latitude]);
    let address = if block.is_empty() || area.is_empty() { area.clone() } else { format!("{area}, Block {block}") };
    Ok(Document {
        // Overture has no page for a place, so the address is the spot on OpenStreetMap's map.
        url: format!("https://www.openstreetmap.org/?mlat={latitude}&mlon={longitude}"),
        title,
        names,
        text,
        short: format!("{kind} in {}", if area.is_empty() { "Kuwait" } else { &area }),
        region: Some(overture.country.clone()),
        date: source["update_time"].as_str().and_then(|t| t.parse::<jiff::Timestamp>().ok()).map(|t| t.as_millisecond() as Millis),
        seen: now,
        kind: SearchKind::Maps,
        collection: recipe.id.clone(),
        licence: licence.to_string(),
        site: "Overture Maps".into(),
        standing: standing + if website.is_empty() { 0.0 } else { 0.03 },
        adult: Some(false),
        website,
        place: Some(Spot { latitude, longitude, address, kind: kind.to_string(), phone: first("phones"), ..Default::default() }),
        ..Default::default()
    })
}

/// Places by where they are, to find out whether one is there already under nearly the same name.
#[derive(Default)]
struct Near(HashMap<(i32, i32), Vec<Known>>);

type Known = ([f64; 2], Names);

/// The telling words of each name, the title's first.
type Names = Vec<HashSet<String>>;

impl Near {
    fn cell(at: [f64; 2]) -> (i32, i32) {
        ((at[0] * 400.0).floor() as i32, (at[1] * 400.0).floor() as i32)
    }

    /// The words that tell a place from others: `Al Dawa Pharmacy` is `dawa`.
    fn names(document: &Document) -> Names {
        let kind = document.place.as_ref().map(|p| words::key(&p.kind)).unwrap_or_default();
        let plain = ["the", "al", "el", "restaurant", "cafe", "coffee", "shop", "store", "pharmacy", "hospital", "clinic", "center", "centre", "co", "company", "kuwait", "مطعم", "مقهي", "مقهى", "صيدليه", "صيدلية", "مسجد", "الكويت", "شركه", "شركة", "محل", "مركز"];
        let whole = |name: &String| words::key(name).split(' ').filter(|w| !w.is_empty() && !plain.contains(w) && !kind.split(' ').any(|k| k == *w)).map(str::to_string).collect::<HashSet<_>>();
        [&document.title].into_iter().chain(&document.names).map(whole).collect()
    }

    fn add(&mut self, document: &Document) {
        if let Some(spot) = &document.place {
            let at = [spot.longitude, spot.latitude];
            self.0.entry(Self::cell(at)).or_default().push((at, Self::names(document)));
        }
    }

    fn has(&self, document: &Document) -> bool {
        let Some(spot) = &document.place else { return false };
        let at = [spot.longitude, spot.latitude];
        let (x, y) = Self::cell(at);
        let names = Self::names(document);
        let same = |a: &HashSet<String>, b: &HashSet<String>| !a.is_empty() && !b.is_empty() && (a.is_subset(b) || b.is_subset(a));
        // `Coffee Shop` can't be told from others, and it says nothing either.
        names[0].is_empty()
            || (x - 1..=x + 1).flat_map(|x| (y - 1..=y + 1).map(move |y| (x, y))).filter_map(|c| self.0.get(&c)).flatten().any(|(there, known)| {
                metres(*there, at) < 200.0 && names.iter().any(|a| known.iter().any(|b| same(a, b)))
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn only_what_is_there_open_licensed_and_new_goes_in() {
        let recipe = crate::list::read().unwrap().into_iter().find(|r| r.id == "kuwait-more-places").unwrap();
        let crate::list::From::Overture(overture) = &recipe.from else { panic!("another source") };
        let thing = |name: &str, x: f64| {
            json!({"type": "Feature", "geometry": {"type": "Point", "coordinates": [x, 29.33]}, "properties": {"names": {"primary": name, "common": {"ar": "قهوة"}}, "basic_category": "coffee_shop",
                "confidence": 0.95, "operating_status": "open", "addresses": [{"country": "KW"}], "phones": ["+96511"], "websites": ["https://bean.example"], "sources": [{"property": "", "dataset": "meta", "update_time": "2026-12-01T00:00:00Z"}]}})
        };
        let with = |path: &str, value: Value| {
            let mut other = thing("Somewhere Else", 48.05);
            *other.pointer_mut(path).unwrap() = value;
            other
        };
        let things = [
            thing("Bean House Cafe", 48.07),
            thing("The Bean House", 48.0701),
            thing("Known Roasters", 48.08),
            thing("Coffee Shop", 48.06),
            with("/properties/confidence", json!(0.3)),
            with("/properties/operating_status", json!("permanently_closed")),
            with("/properties/addresses/0/country", json!("IQ")),
            with("/properties/sources/0/dataset", json!("somebody")),
            with("/properties/basic_category", json!("bridge")),
        ];
        let known = Document { title: "Known Roasters Coffee".into(), place: Some(Spot { latitude: 29.3302, longitude: 48.0801, kind: "café".into(), ..Default::default() }), ..Default::default() };
        let found = read(&recipe, overture, &things, &Areas::default(), &[known], 1.0);
        assert_eq!(found.iter().map(|d| d.title.as_str()).collect::<Vec<_>>(), ["Bean House Cafe"]);
        let spot = found[0].place.clone().unwrap();
        assert_eq!((spot.kind.as_str(), spot.phone.as_str(), found[0].licence.as_str()), ("café", "+96511", "CDLA-Permissive-2.0"));
        assert_eq!(found[0].text, "Café in Kuwait.\nمقهى في الكويت.");
    }
}
