//! Names that people write in Arabic letters though they are at home in Latin ones, and the other way round. A real list,
//! because no rule turns قوقل into Google.

/// Latin name, then the Arabic spellings in use.
const NAMES: &[&str] = &[
    "google|جوجل|قوقل|غوغل|كوكل", "youtube|يوتيوب|يوتوب", "facebook|فيسبوك|فيس بوك|الفيسبوك", "whatsapp|واتساب|واتس اب|الواتساب|واتس",
    "instagram|انستقرام|انستغرام|انستجرام|انستا", "twitter|تويتر", "tiktok|تيك توك|تيكتوك", "snapchat|سناب شات|سناب", "telegram|تليجرام|تيليجرام|تلغرام|تليقرام",
    "netflix|نتفلكس|نتفليكس", "amazon|امازون", "noon|نون", "apple|ابل|آبل", "iphone|ايفون|آيفون|الايفون", "ipad|ايباد|آيباد", "macbook|ماك بوك|ماكبوك",
    "samsung|سامسونج|سامسونغ", "galaxy|جالكسي|غالاكسي", "huawei|هواوي", "xiaomi|شاومي", "sony|سوني", "playstation|بلايستيشن|بلايستيشن|بلاي ستيشن|سوني بلايستيشن",
    "xbox|اكس بوكس|اكسبوكس", "nintendo|نينتندو", "microsoft|مايكروسوفت|ميكروسوفت", "windows|ويندوز", "office|اوفيس", "word|وورد", "excel|اكسل|إكسل",
    "powerpoint|بوربوينت|باوربوينت", "android|اندرويد|أندرويد", "linux|لينكس", "ubuntu|اوبونتو", "chrome|كروم", "firefox|فايرفوكس", "python|بايثون|بيثون",
    "java|جافا", "javascript|جافاسكربت|جافا سكريبت|جافاسكريبت", "github|جيت هاب|جيتهاب", "chatgpt|شات جي بي تي|تشات جي بي تي", "openai|اوبن اي اي",
    "wikipedia|ويكيبيديا", "gmail|جيميل|جي ميل", "email|ايميل|الايميل|إيميل", "internet|انترنت|إنترنت|الانترنت", "wifi|واي فاي|وايفاي", "bluetooth|بلوتوث",
    "router|راوتر", "laptop|لابتوب|لاب توب", "computer|كمبيوتر|كومبيوتر", "mobile|موبايل|جوال|هاتف|تلفون|نقال", "app|ابلكيشن", "toyota|تويوتا", "lexus|لكزس", "nissan|نيسان",
    "honda|هوندا", "ford|فورد", "chevrolet|شفروليه|شيفروليه", "gmc|جمس", "mercedes|مرسيدس", "bmw|بي ام دبليو|بي ام", "audi|اودي|أودي", "porsche|بورش",
    "tesla|تسلا|تيسلا", "hyundai|هيونداي", "kia|كيا", "jeep|جيب", "land rover|لاند روفر", "range rover|رنج روفر", "talabat|طلبات", "deliveroo|ديليفرو|دليفرو",
    "careem|كريم", "uber|اوبر|أوبر", "knet|كي نت|الكي نت", "zain|زين", "ooredoo|اوريدو|أوريدو", "stc|اس تي سي", "starbucks|ستاربكس", "mcdonalds|ماكدونالدز|ماكدونالد",
    "kfc|كنتاكي", "pizza hut|بيتزا هت", "burger king|برجر كنج|برغر كنج", "ikea|ايكيا|إيكيا", "carrefour|كارفور", "lulu|لولو", "the avenues|الافنيوز|الأفنيوز",
    "marina mall|مارينا مول", "360 mall|مول 360", "xcite|اكسايت|إكسايت", "eureka|يوريكا", "best al yousifi|بست اليوسفي", "jarir|جرير", "adidas|اديداس", "nike|نايكي|نايك",
    "zara|زارا", "h m|اتش اند ام", "minecraft|ماين كرافت|ماينكرافت", "roblox|روبلوكس", "fortnite|فورتنايت", "pubg|ببجي|بوبجي", "fifa|فيفا", "steam|ستيم",
    "visa|فيزا|تاشيره", "mastercard|ماستر كارد|ماستركارد", "paypal|باي بال|بايبال", "bitcoin|بتكوين|بيتكوين", "ethereum|ايثيريوم", "real madrid|ريال مدريد",
    "liverpool|ليفربول", "manchester united|مانشستر يونايتد", "manchester city|مانشستر سيتي", "arsenal|ارسنال|آرسنال", "chelsea|تشيلسي", "nba|ان بي اي",
    "covid|كوفيد", "corona|كورونا", "vitamin|فيتامين", "panadol|بنادول|بانادول", "ozempic|اوزمبيك|أوزمبيك", "sahel|سهل", "paci|البطاقه المدنيه",
    "kuwait airways|الخطوط الجويه الكويتيه|الكويتيه", "jazeera airways|طيران الجزيره", "emirates airline|طيران الامارات", "booking|بوكينج|بوكنج", "airbnb|اير بي ان بي",
    "adobe|ادوبي", "photoshop|فوتوشوب", "canva|كانفا", "zoom|زوم", "teams|تيمز", "spotify|سبوتيفاي", "anghami|انغامي|أنغامي", "shahid|شاهد",
];

/// Other words for the same thing, standard Arabic and Kuwait's own beside English. Only what hardly ever means anything else.
#[rustfmt::skip]
const MEANINGS: &[&str] = &[
    "car repair|auto repair|كراج|ورشه سيارات|تصليح سيارات", "سيارات|مواتر", "car rental|rent a car|تاجير سيارات", "petrol station|gas station|محطه وقود|محطه بنزين",
    "driving licence|driving license|driver license|رخصه قياده|رخصه سوق|رخصه القياده", "passport|جواز سفر|جواز السفر", "traffic fines|المخالفات المروريه|مخالفات المرور",
    "pharmacy|صيدليه", "pharmacies|صيدليات", "restaurant|مطعم", "restaurants|مطاعم", "hospital|مستشفي", "hospitals|مستشفيات", "clinic|عياده|مستوصف", "dentist|طبيب اسنان|دكتور اسنان",
    "hotel|فندق", "hotels|فنادق", "cafe|coffee shop|مقهي|كافيه|كوفي شوب", "bakery|مخبز", "barber|حلاق", "gym|نادي رياضي|جيم", "cinema|سينما", "mosque|مسجد", "airport|مطار",
    "university|جامعه", "universities|جامعات", "schools|مدارس", "plumber|سباك|فني صحي", "electrician|كهربائي|فني كهرباء", "supermarket|سوبرماركت|سوبر ماركت",
    "jobs|وظائف|شواغر", "salary|راتب", "apartments|شقق", "for rent|للايجار", "prayer times|مواقيت الصلاه|اوقات الصلاه|مواعيد الصلاه", "recipe|وصفه",
    "weather|طقس", "football|soccer|كره القدم|كره قدم", "movie|film|فيلم", "movies|films|افلام", "television|tv|تلفزيون|تلفاز", "fridge|refrigerator|ثلاجه",
    "air conditioner|مكيف", "bicycle|bike|دراجه", "ministry of interior|وزاره الداخليه", "ministry of health|وزاره الصحه", "civil id|بطاقه مدنيه",
];

/// Everything else that is meant by the same name or word, each in its common form: `جوجل` gives `google` and the other spellings.
pub fn others(key: &str) -> Vec<String> {
    use std::{collections::HashMap, sync::LazyLock};
    static BY_NAME: LazyLock<HashMap<String, usize>> = LazyLock::new(|| {
        let all = NAMES.iter().chain(MEANINGS).enumerate();
        // `شاهد` also means "watch": an everyday word leads to the Latin name, which is harmless, and never the other way.
        all.flat_map(|(n, names)| names.split('|').map(move |name| (crate::words::key(name), n))).collect()
    });
    let Some(&n) = BY_NAME.get(key) else { return vec![] };
    let mut out: Vec<String> = NAMES.iter().chain(MEANINGS).nth(n).into_iter().flat_map(|names| names.split('|')).map(crate::words::key).filter(|name| name != key).collect();
    out.sort();
    out.dedup();
    out
}

/// The longest name has this many words.
pub const LONGEST: usize = 4;

#[cfg(test)]
mod tests {
    #[test]
    fn a_name_leads_to_its_other_spellings() {
        assert!(super::others("جوجل").contains(&"google".to_string()));
        assert!(super::others("google").contains(&"قوقل".to_string()));
        assert_eq!(super::others("otter"), Vec::<String>::new());
        assert!(super::others(&crate::words::key("كراج")).contains(&"ورشه سيارات".to_string()));
        assert!(super::NAMES.iter().chain(super::MEANINGS).flat_map(|n| n.split('|')).all(|n| crate::words::split(n).len() <= super::LONGEST));
    }

    #[test]
    fn no_word_is_in_two_rows() {
        let mut all = std::collections::HashMap::new();
        for (row, names) in super::NAMES.iter().chain(super::MEANINGS).enumerate() {
            for name in names.split('|') {
                assert_eq!(*all.entry(crate::words::key(name)).or_insert(row), row, "{name}");
            }
        }
    }
}
