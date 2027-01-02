//! Countries, big cities and the areas of Kuwait, in English and Arabic: for `loc:`, for what is near, and for the time
//! somewhere. No coordinates: those come from the places in the index and in the sources.
use crate::words;
use std::{collections::HashMap, sync::LazyLock};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Size {
    Country,
    City,
    /// A part of a city.
    Area,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Place {
    pub size: Size,
    /// As it is shown, in English and in Arabic.
    pub name: &'static str,
    pub arabic: &'static str,
    /// ISO 3166
    pub country: &'static str,
    /// Its time zone. Empty for a country that has several.
    pub zone: &'static str,
}

/// Code, zone, names: English ones first, then Arabic ones after the `/`.
const COUNTRIES: &[(&str, &str, &str)] = &[
    ("KW", "Asia/Kuwait", "Kuwait|State of Kuwait/الكويت|دولة الكويت|كويت"),
    ("SA", "Asia/Riyadh", "Saudi Arabia|KSA|Saudi/السعودية|المملكة العربية السعودية"),
    ("AE", "Asia/Dubai", "United Arab Emirates|UAE|Emirates/الإمارات|الإمارات العربية المتحدة"),
    ("QA", "Asia/Qatar", "Qatar/قطر"),
    ("BH", "Asia/Bahrain", "Bahrain/البحرين"),
    ("OM", "Asia/Muscat", "Oman/عمان|سلطنة عمان"),
    ("YE", "Asia/Aden", "Yemen/اليمن"),
    ("IQ", "Asia/Baghdad", "Iraq/العراق"),
    ("IR", "Asia/Tehran", "Iran/إيران"),
    ("JO", "Asia/Amman", "Jordan/الأردن"),
    ("LB", "Asia/Beirut", "Lebanon/لبنان"),
    ("SY", "Asia/Damascus", "Syria/سوريا|سورية"),
    ("PS", "Asia/Hebron", "Palestine/فلسطين"),
    ("IL", "Asia/Jerusalem", "Israel/إسرائيل"),
    ("EG", "Africa/Cairo", "Egypt/مصر"),
    ("SD", "Africa/Khartoum", "Sudan/السودان"),
    ("LY", "Africa/Tripoli", "Libya/ليبيا"),
    ("TN", "Africa/Tunis", "Tunisia/تونس"),
    ("DZ", "Africa/Algiers", "Algeria/الجزائر"),
    ("MA", "Africa/Casablanca", "Morocco/المغرب"),
    ("TR", "Europe/Istanbul", "Turkey|Türkiye/تركيا"),
    ("IN", "Asia/Kolkata", "India/الهند"),
    ("PK", "Asia/Karachi", "Pakistan/باكستان"),
    ("BD", "Asia/Dhaka", "Bangladesh/بنغلاديش|بنجلاديش"),
    ("LK", "Asia/Colombo", "Sri Lanka/سريلانكا"),
    ("NP", "Asia/Kathmandu", "Nepal/نيبال"),
    ("PH", "Asia/Manila", "Philippines/الفلبين"),
    ("TH", "Asia/Bangkok", "Thailand/تايلاند|تايلند"),
    ("MY", "Asia/Kuala_Lumpur", "Malaysia/ماليزيا"),
    ("SG", "Asia/Singapore", "Singapore/سنغافورة"),
    ("ID", "", "Indonesia/إندونيسيا"),
    ("VN", "Asia/Ho_Chi_Minh", "Vietnam/فيتنام"),
    ("CN", "Asia/Shanghai", "China/الصين"),
    ("HK", "Asia/Hong_Kong", "Hong Kong/هونغ كونغ|هونج كونج"),
    ("TW", "Asia/Taipei", "Taiwan/تايوان"),
    ("JP", "Asia/Tokyo", "Japan/اليابان"),
    ("KR", "Asia/Seoul", "South Korea|Korea/كوريا الجنوبية|كوريا"),
    ("GB", "Europe/London", "United Kingdom|UK|Great Britain|Britain|England/المملكة المتحدة|بريطانيا|إنجلترا"),
    ("IE", "Europe/Dublin", "Ireland/أيرلندا|إيرلندا"),
    ("FR", "Europe/Paris", "France/فرنسا"),
    ("DE", "Europe/Berlin", "Germany/ألمانيا"),
    ("AT", "Europe/Vienna", "Austria/النمسا"),
    ("CH", "Europe/Zurich", "Switzerland/سويسرا"),
    ("IT", "Europe/Rome", "Italy/إيطاليا"),
    ("ES", "Europe/Madrid", "Spain/إسبانيا|اسبانيا"),
    ("PT", "Europe/Lisbon", "Portugal/البرتغال"),
    ("NL", "Europe/Amsterdam", "Netherlands|Holland/هولندا"),
    ("BE", "Europe/Brussels", "Belgium/بلجيكا"),
    ("SE", "Europe/Stockholm", "Sweden/السويد"),
    ("NO", "Europe/Oslo", "Norway/النرويج"),
    ("DK", "Europe/Copenhagen", "Denmark/الدنمارك"),
    ("FI", "Europe/Helsinki", "Finland/فنلندا"),
    ("PL", "Europe/Warsaw", "Poland/بولندا"),
    ("CZ", "Europe/Prague", "Czechia|Czech Republic/التشيك"),
    ("HU", "Europe/Budapest", "Hungary/المجر|هنغاريا"),
    ("RO", "Europe/Bucharest", "Romania/رومانيا"),
    ("BG", "Europe/Sofia", "Bulgaria/بلغاريا"),
    ("GR", "Europe/Athens", "Greece/اليونان"),
    ("CY", "Asia/Nicosia", "Cyprus/قبرص"),
    ("RS", "Europe/Belgrade", "Serbia/صربيا"),
    ("BA", "Europe/Sarajevo", "Bosnia|Bosnia and Herzegovina/البوسنة|البوسنة والهرسك"),
    ("HR", "Europe/Zagreb", "Croatia/كرواتيا"),
    ("UA", "Europe/Kyiv", "Ukraine/أوكرانيا"),
    ("RU", "", "Russia/روسيا"),
    ("GE", "Asia/Tbilisi", "Georgia/جورجيا"),
    ("AM", "Asia/Yerevan", "Armenia/أرمينيا"),
    ("AZ", "Asia/Baku", "Azerbaijan/أذربيجان"),
    ("KZ", "", "Kazakhstan/كازاخستان"),
    ("UZ", "Asia/Tashkent", "Uzbekistan/أوزبكستان"),
    ("AF", "Asia/Kabul", "Afghanistan/أفغانستان"),
    ("MV", "Indian/Maldives", "Maldives/المالديف"),
    ("US", "", "United States|USA|United States of America|America/أمريكا|الولايات المتحدة|الولايات المتحدة الأمريكية|امريكا"),
    ("CA", "", "Canada/كندا"),
    ("MX", "", "Mexico/المكسيك"),
    ("BR", "", "Brazil/البرازيل"),
    ("AR", "America/Argentina/Buenos_Aires", "Argentina/الأرجنتين"),
    ("CL", "", "Chile/تشيلي"),
    ("CO", "America/Bogota", "Colombia/كولومبيا"),
    ("PE", "America/Lima", "Peru/بيرو"),
    ("AU", "", "Australia/أستراليا"),
    ("NZ", "", "New Zealand/نيوزيلندا|نيوزيلاندا"),
    ("ZA", "Africa/Johannesburg", "South Africa/جنوب أفريقيا|جنوب إفريقيا"),
    ("NG", "Africa/Lagos", "Nigeria/نيجيريا"),
    ("KE", "Africa/Nairobi", "Kenya/كينيا"),
    ("ET", "Africa/Addis_Ababa", "Ethiopia/إثيوبيا|أثيوبيا"),
    ("GH", "Africa/Accra", "Ghana/غانا"),
    ("SN", "Africa/Dakar", "Senegal/السنغال"),
    ("TZ", "Africa/Dar_es_Salaam", "Tanzania/تنزانيا"),
    ("SO", "Africa/Mogadishu", "Somalia/الصومال"),
    ("MR", "Africa/Nouakchott", "Mauritania/موريتانيا"),
];

const CITIES: &[(&str, &str, &str)] = &[
    ("KW", "Asia/Kuwait", "Kuwait City/مدينة الكويت"),
    ("SA", "Asia/Riyadh", "Riyadh/الرياض"),
    ("SA", "Asia/Riyadh", "Jeddah|Jiddah/جدة"),
    ("SA", "Asia/Riyadh", "Mecca|Makkah/مكة|مكة المكرمة"),
    ("SA", "Asia/Riyadh", "Medina|Madinah/المدينة المنورة"),
    ("SA", "Asia/Riyadh", "Dammam/الدمام"),
    ("SA", "Asia/Riyadh", "Khobar|Al Khobar/الخبر"),
    ("AE", "Asia/Dubai", "Dubai/دبي"),
    ("AE", "Asia/Dubai", "Abu Dhabi/أبوظبي|أبو ظبي"),
    ("AE", "Asia/Dubai", "Sharjah/الشارقة"),
    ("QA", "Asia/Qatar", "Doha/الدوحة"),
    ("BH", "Asia/Bahrain", "Manama/المنامة"),
    ("OM", "Asia/Muscat", "Muscat/مسقط"),
    ("YE", "Asia/Aden", "Sanaa/صنعاء"),
    ("IQ", "Asia/Baghdad", "Baghdad/بغداد"),
    ("IQ", "Asia/Baghdad", "Basra/البصرة"),
    ("IQ", "Asia/Baghdad", "Erbil/أربيل"),
    ("IR", "Asia/Tehran", "Tehran/طهران"),
    ("JO", "Asia/Amman", "Amman/عمّان الأردن"),
    ("LB", "Asia/Beirut", "Beirut/بيروت"),
    ("SY", "Asia/Damascus", "Damascus/دمشق"),
    ("SY", "Asia/Damascus", "Aleppo/حلب"),
    ("PS", "Asia/Gaza", "Gaza/غزة"),
    ("PS", "Asia/Hebron", "Jerusalem/القدس"),
    ("EG", "Africa/Cairo", "Cairo/القاهرة"),
    ("EG", "Africa/Cairo", "Alexandria/الإسكندرية|الاسكندرية"),
    ("SD", "Africa/Khartoum", "Khartoum/الخرطوم"),
    ("MA", "Africa/Casablanca", "Casablanca/الدار البيضاء"),
    ("MA", "Africa/Casablanca", "Marrakesh|Marrakech/مراكش"),
    ("TR", "Europe/Istanbul", "Istanbul/إسطنبول|اسطنبول"),
    ("TR", "Europe/Istanbul", "Ankara/أنقرة"),
    ("TR", "Europe/Istanbul", "Trabzon/طرابزون"),
    ("IN", "Asia/Kolkata", "Mumbai/مومباي"),
    ("IN", "Asia/Kolkata", "Delhi|New Delhi/دلهي|نيودلهي"),
    ("IN", "Asia/Kolkata", "Bangalore|Bengaluru/بنغالور"),
    ("IN", "Asia/Kolkata", "Kochi/كوتشي"),
    ("PK", "Asia/Karachi", "Karachi/كراتشي"),
    ("PK", "Asia/Karachi", "Lahore/لاهور"),
    ("PK", "Asia/Karachi", "Islamabad/إسلام آباد"),
    ("BD", "Asia/Dhaka", "Dhaka/دكا"),
    ("PH", "Asia/Manila", "Manila/مانيلا"),
    ("TH", "Asia/Bangkok", "Bangkok/بانكوك"),
    ("MY", "Asia/Kuala_Lumpur", "Kuala Lumpur/كوالالمبور"),
    ("ID", "Asia/Jakarta", "Jakarta/جاكرتا"),
    ("ID", "Asia/Makassar", "Bali/بالي"),
    ("CN", "Asia/Shanghai", "Beijing/بكين"),
    ("CN", "Asia/Shanghai", "Shanghai/شنغهاي|شانغهاي"),
    ("JP", "Asia/Tokyo", "Tokyo/طوكيو"),
    ("JP", "Asia/Tokyo", "Osaka/أوساكا"),
    ("KR", "Asia/Seoul", "Seoul/سيول|سيؤول"),
    ("GB", "Europe/London", "London/لندن"),
    ("GB", "Europe/London", "Manchester/مانشستر"),
    ("GB", "Europe/London", "Edinburgh/إدنبرة"),
    ("IE", "Europe/Dublin", "Dublin/دبلن"),
    ("FR", "Europe/Paris", "Paris/باريس"),
    ("DE", "Europe/Berlin", "Berlin/برلين"),
    ("DE", "Europe/Berlin", "Munich/ميونخ|ميونيخ"),
    ("DE", "Europe/Berlin", "Frankfurt/فرانكفورت"),
    ("DE", "Europe/Berlin", "Hamburg/هامبورغ"),
    ("AT", "Europe/Vienna", "Vienna/فيينا"),
    ("CH", "Europe/Zurich", "Zurich/زيورخ"),
    ("CH", "Europe/Zurich", "Geneva/جنيف"),
    ("IT", "Europe/Rome", "Rome/روما"),
    ("IT", "Europe/Rome", "Milan/ميلانو"),
    ("ES", "Europe/Madrid", "Madrid/مدريد"),
    ("ES", "Europe/Madrid", "Barcelona/برشلونة"),
    ("PT", "Europe/Lisbon", "Lisbon/لشبونة"),
    ("NL", "Europe/Amsterdam", "Amsterdam/أمستردام"),
    ("BE", "Europe/Brussels", "Brussels/بروكسل"),
    ("SE", "Europe/Stockholm", "Stockholm/ستوكهولم"),
    ("NO", "Europe/Oslo", "Oslo/أوسلو"),
    ("DK", "Europe/Copenhagen", "Copenhagen/كوبنهاغن"),
    ("FI", "Europe/Helsinki", "Helsinki/هلسنكي"),
    ("PL", "Europe/Warsaw", "Warsaw/وارسو"),
    ("CZ", "Europe/Prague", "Prague/براغ"),
    ("HU", "Europe/Budapest", "Budapest/بودابست"),
    ("GR", "Europe/Athens", "Athens/أثينا"),
    ("RU", "Europe/Moscow", "Moscow/موسكو"),
    ("UA", "Europe/Kyiv", "Kyiv|Kiev/كييف"),
    ("GE", "Asia/Tbilisi", "Tbilisi/تبليسي|تبيليسي"),
    ("AZ", "Asia/Baku", "Baku/باكو"),
    ("US", "America/New_York", "New York|NYC|New York City/نيويورك"),
    ("US", "America/New_York", "Washington DC|Washington D.C./واشنطن"),
    ("US", "America/New_York", "Boston/بوسطن"),
    ("US", "America/New_York", "Miami/ميامي"),
    ("US", "America/New_York", "Atlanta/أتلانتا"),
    ("US", "America/Chicago", "Chicago/شيكاغو"),
    ("US", "America/Chicago", "Houston/هيوستن"),
    ("US", "America/Chicago", "Dallas/دالاس"),
    ("US", "America/Chicago", "Austin Texas/أوستن"),
    ("US", "America/Denver", "Denver/دنفر"),
    ("US", "America/Phoenix", "Phoenix Arizona/فينيكس"),
    ("US", "America/Los_Angeles", "Los Angeles/لوس أنجلوس|لوس انجلوس"),
    ("US", "America/Los_Angeles", "San Francisco/سان فرانسيسكو"),
    ("US", "America/Los_Angeles", "Seattle/سياتل"),
    ("US", "America/Los_Angeles", "Las Vegas/لاس فيغاس"),
    ("US", "Pacific/Honolulu", "Honolulu|Hawaii/هاواي"),
    ("CA", "America/Toronto", "Toronto/تورونتو"),
    ("CA", "America/Toronto", "Montreal/مونتريال"),
    ("CA", "America/Vancouver", "Vancouver/فانكوفر"),
    ("MX", "America/Mexico_City", "Mexico City/مكسيكو سيتي"),
    ("BR", "America/Sao_Paulo", "Sao Paulo/ساو باولو"),
    ("BR", "America/Sao_Paulo", "Rio de Janeiro/ريو دي جانيرو"),
    ("AR", "America/Argentina/Buenos_Aires", "Buenos Aires/بوينس آيرس"),
    ("AU", "Australia/Sydney", "Sydney/سيدني"),
    ("AU", "Australia/Melbourne", "Melbourne/ملبورن"),
    ("AU", "Australia/Perth", "Perth/بيرث"),
    ("NZ", "Pacific/Auckland", "Auckland/أوكلاند"),
    ("ZA", "Africa/Johannesburg", "Johannesburg/جوهانسبرغ"),
    ("ZA", "Africa/Johannesburg", "Cape Town/كيب تاون"),
    ("NG", "Africa/Lagos", "Lagos/لاغوس"),
    ("KE", "Africa/Nairobi", "Nairobi/نيروبي"),
    ("ET", "Africa/Addis_Ababa", "Addis Ababa/أديس أبابا"),
];

/// Governorates and areas of Kuwait with the spellings in use. Left out are names that are everyday words on their own.
const KUWAIT: &[&str] = &[
    "Hawalli|Hawally|Hawalli Governorate/حولي|محافظة حولي",
    "Salmiya|Al Salmiya|Salmiyah|As Salimiyah/السالمية",
    "Jabriya|Al Jabriya|Jabriyah/الجابرية",
    "Rumaithiya|Al Rumaithiya|Rumaithiyah/الرميثية",
    "Salwa Kuwait/سلوى الكويت",
    "Bayan Kuwait|Bayan Palace/بيان الكويت|قصر بيان",
    "Mishref|Mishrif/مشرف",
    "Shaab Kuwait|Shaab Al Bahri|Al Shaab Al Bahri/الشعب البحري",
    "Maidan Hawalli/ميدان حولي",
    "Hateen|Hitteen/حطين",
    "Farwaniya|Al Farwaniya|Farwaniyah|Farwaniya Governorate/الفروانية|محافظة الفروانية",
    "Khaitan/خيطان",
    "Jleeb Al Shuyoukh|Jleeb|Jleeb Al Shuyoukh Kuwait/جليب الشيوخ",
    "Ardiya|Al Ardiya|Ardhiya/العارضية",
    "Sabah Al Nasser/صباح الناصر",
    "Abdullah Al Mubarak/عبدالله المبارك",
    "Omariya|Al Omariya/العمرية",
    "Rabiya|Al Rabiya/الرابية",
    "Rai Kuwait|Al Rai/الري",
    "Dajeej|Al Dajeej/الضجيج",
    "Ishbiliya|Ishbilia/إشبيلية",
    "Riggae|Al Riggae|Reggai/الرقعي",
    "Firdous|Al Firdous/الفردوس",
    "Ahmadi|Al Ahmadi|Ahmadi Governorate/الأحمدي|محافظة الأحمدي",
    "Fahaheel|Al Fahaheel|Fahahil/الفحيحيل",
    "Mangaf|Al Mangaf/المنقف",
    "Mahboula|Mahbula|Al Mahboula/المهبولة",
    "Abu Halifa|Abu Hulayfah/أبو حليفة|ابوحليفة",
    "Fintas|Al Fintas/الفنطاس",
    "Egaila|Eqaila|Al Egaila/العقيلة",
    "Riqqa|Al Riqqa/الرقة",
    "Hadiya Kuwait/هدية الكويت",
    "Sabahiya|Al Sabahiya/الصباحية",
    "Ali Sabah Al Salem/علي صباح السالم",
    "Sabah Al Ahmad|Sabah Al Ahmad City/مدينة صباح الأحمد",
    "Khiran|Al Khiran/الخيران",
    "Wafra|Al Wafra/الوفرة",
    "Mina Abdullah/ميناء عبدالله",
    "Shuaiba/الشعيبة",
    "Mubarak Al Kabeer|Mubarak Al Kabir/مبارك الكبير",
    "Sabah Al Salem/صباح السالم",
    "Qurain|Al Qurain/القرين",
    "Adan Kuwait|Al Adan/العدان",
    "Qusour|Al Qusour/القصور",
    "Messila|Al Messila/المسيلة",
    "Abu Futaira/أبو فطيرة",
    "Funaitees|Al Funaitees/الفنيطيس",
    "Jahra|Al Jahra|Jahra Governorate/الجهراء|محافظة الجهراء",
    "Saad Al Abdullah/سعد العبدالله",
    "Sulaibiya|Sulaibiyah/الصليبية",
    "Qasr Kuwait|Al Qasr Kuwait/القصر الجهراء",
    "Naseem Kuwait|Al Naseem/النسيم",
    "Taima Kuwait/تيماء",
    "Abdali|Al Abdali/العبدلي",
    "Mutlaa|Al Mutlaa/المطلاع",
    "Capital Governorate|Al Asimah/محافظة العاصمة",
    "Sharq|Sharq Kuwait/شرق الكويت",
    "Mirqab|Al Mirqab/المرقاب",
    "Qibla Kuwait|Jibla/القبلة الكويت",
    "Dasman/دسمان",
    "Bneid Al Gar|Bnaid Al Qar/بنيد القار",
    "Shuwaikh|Al Shuwaikh/الشويخ",
    "Shamiya|Al Shamiya/الشامية",
    "Keifan|Kaifan/كيفان",
    "Khaldiya|Al Khaldiya/الخالدية",
    "Adailiya|Al Adailiya/العديلية",
    "Faiha|Al Faiha/الفيحاء",
    "Nuzha Kuwait|Al Nuzha/النزهة",
    "Dasma|Al Dasma/الدسمة",
    "Daiya|Al Daiya/الدعية",
    "Mansouriya|Al Mansouriya/المنصورية",
    "Qadsiya|Al Qadsiya/القادسية",
    "Rawda Kuwait|Al Rawda/الروضة",
    "Surra|Al Surra/السرة",
    "Qortuba/قرطبة",
    "Yarmouk|Al Yarmouk/اليرموك",
    "Abdullah Al Salem/عبدالله السالم",
    "Doha Kuwait/الدوحة الكويت",
    "Sulaibikhat/الصليبيخات",
    "Granada Kuwait/غرناطة الكويت",
    "Jaber Al Ahmad|Jaber Al Ahmad City/مدينة جابر الأحمد|جابر الأحمد",
    "Failaka|Failaka Island/جزيرة فيلكا|فيلكا",
    "Subiya|Al Subiya/الصبية",
];

fn all() -> &'static HashMap<String, Place> {
    static ALL: LazyLock<HashMap<String, Place>> = LazyLock::new(|| {
        let mut all = HashMap::new();
        let mut add = |size, country, zone, names: &'static str| {
            let (english, arabic) = names.split_once('/').unwrap_or((names, ""));
            let first = |list: &'static str| list.split('|').next().unwrap_or_default();
            // `Salwa Kuwait` tells the area from the name, and is shown as Salwa.
            let show = |name: &'static str, tail: &str| if size == Size::Area { name.strip_suffix(tail).unwrap_or(name) } else { name };
            let place = Place {
                size,
                name: show(first(english), " Kuwait"),
                arabic: show(first(arabic), " الكويت"),
                country,
                zone,
            };
            for name in english.split('|').chain(arabic.split('|')) {
                all.entry(words::key(name)).or_insert(place);
            }
        };
        COUNTRIES.iter().for_each(|(code, zone, names)| add(Size::Country, code, zone, names));
        CITIES.iter().for_each(|(code, zone, names)| add(Size::City, code, zone, names));
        KUWAIT.iter().for_each(|names| add(Size::Area, "KW", "Asia/Kuwait", names));
        all
    });
    &ALL
}

/// Every place there is, some of them under several names.
#[cfg(test)]
pub(crate) fn every() -> impl Iterator<Item = &'static Place> {
    all().values()
}

/// The name of a country by its code.
pub(crate) fn name_of(code: &str) -> Option<&'static str> {
    COUNTRIES.iter().find(|c| c.0 == code).and_then(|c| c.2.split(['|', '/']).next())
}

/// A place by its name in any of its spellings.
pub fn find(name: &str) -> Option<&'static Place> {
    let key = words::key(name);
    all().get(&key).or_else(|| all().get(key.strip_prefix("al ")?))
}

/// The first place named in these words, longest name first, and which words name it. Codes don't count here: `is` is a word.
pub fn within(words: &[String]) -> Option<(&'static Place, std::ops::Range<usize>)> {
    (1..=4).rev().find_map(|long| {
        let mut runs = words.windows(long).enumerate();
        runs.find_map(|(at, run)| Some((find(&run.join(" "))?, at..at + long)))
    })
}

/// A country by its code or name: `kw`, `Kuwait`, `الكويت`.
pub fn country(name: &str) -> Option<&'static str> {
    let code = name.trim().to_uppercase();
    COUNTRIES.iter().map(|c| c.0).find(|c| *c == code).or_else(|| find(name).map(|p| p.country))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn places_are_found_in_both_languages_and_every_spelling() {
        for (text, name, country) in [
            ("السالمية", "Salmiya", "KW"),
            ("al-salmiya", "Salmiya", "KW"),
            ("Al Jahra", "Jahra", "KW"),
            ("الاحمدي", "Ahmadi", "KW"),
            ("حولى", "Hawalli", "KW"),
            ("الدوحة", "Doha", "QA"),
            ("UAE", "United Arab Emirates", "AE"),
            ("نيويورك", "New York", "US"),
            ("salwa kuwait", "Salwa", "KW"),
        ] {
            let place = find(text).unwrap_or_else(|| panic!("{text}"));
            assert_eq!((place.name, place.country), (name, country), "{text}");
        }
        assert_eq!(find("salwa"), None, "a first name");
        assert_eq!(country("kw"), Some("KW"));
        assert_eq!(country("Hawally"), Some("KW"));
        assert_eq!(country("nowhere"), None);
    }

    #[test]
    fn the_longest_name_wins() {
        let words = |t: &str| words::split(t).into_iter().map(|w| w.exact).collect::<Vec<_>>();
        let (place, at) = within(&words("coffee in Kuwait City now")).unwrap();
        assert_eq!((place.name, at), ("Kuwait City", 2..4));
        assert_eq!(within(&words("مطاعم في السالمية")).unwrap().0.name, "Salmiya");
        assert!(within(&words("it is in no place")).is_none());
    }

    #[test]
    fn every_zone_exists_and_every_place_has_both_names() {
        for place in all().values() {
            assert!(!place.name.is_empty() && !place.arabic.is_empty(), "{place:?}");
            assert!(place.zone.is_empty() || jiff::tz::TimeZone::get(place.zone).is_ok(), "{}", place.zone);
        }
    }
}
