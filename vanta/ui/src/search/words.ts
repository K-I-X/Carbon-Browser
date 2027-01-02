// The page's own words, in English and Arabic, and numbers and dates as they are written there. Words from websites and sources
// never come from here.
import type { Found } from "../api/gen/Found";
import type { SearchKind } from "../api/gen/SearchKind";

const LRI = "\u2066", FSI = "\u2068", PDI = "\u2069";
/** Keeps a piece of text from pulling the words around it into its own direction. */
export const apart = (text: string) => `${FSI}${text}${PDI}`;
/** An address reads from the left everywhere. */
export const ltr = (text: string) => `${LRI}${text}${PDI}`;

type Count = (n: number) => string;
const many = (one: string, other: string): Count => (n) => (n === 1 ? one : other.replace("#", n.toLocaleString("en")));
const arabic = new Intl.PluralRules("ar");
/** One, two, a few, many: Arabic counts in four ways. */
const counted = (one: string, two: string, few: string, lots: string): Count => (n) =>
  ({ zero: lots, one, two, few, many: lots, other: lots })[arabic.select(n)].replace("#", new Intl.NumberFormat("ar").format(n));

const en = {
  search: "Search", placeholder: "Search or type an address", clear: "Clear", toResults: "To the results", skip: "Skip to",
  kind: { web: "Web", images: "Images", videos: "Videos", news: "News", maps: "Maps", shopping: "Shopping", discussions: "Discussions" } as Record<SearchKind, string>,
  results: many("1 result", "# results"),
  page: (n: string) => `Page ${n}`, previous: "Previous page", next: "Next page",
  own: "VANTA's index", here: "On this computer", workedOut: "Worked out here", visited: "Visited",
  and: (names: string[]) => new Intl.ListFormat("en", { type: "conjunction" }).format(names),

  searched: (who: string, seconds: string) => `${who}, ${seconds} s`, asking: (who: string) => `Still asking ${who}`, silent: (who: string) => `${who} didn't answer`,
  starting: "Searching", higher: many("1 result arrived late and belongs higher up.", "# results arrived late and belong higher up."), inOrder: "Put them in order",
  details: "What was searched",

  showing: (word: string) => `Showing results for ${word}.`, instead: (word: string) => `Search for ${word} instead`, meant: (word: string) => `Did you mean ${word}?`,

  any: "Any", anyTime: "Any time", span: { "1d": "Past 24 hours", "7d": "Past week", "31d": "Past month", "365d": "Past year" } as Record<string, string>, ownDates: "Your own dates",
  since: (d: string) => `Since ${d}`, until: (d: string) => `Until ${d}`, between: (a: string, b: string) => `${a} to ${b}`, from: "From", to: "To", useDates: "Use these dates", wrongDates: "The first day is after the last one.",
  anyLanguage: "Any language", everywhere: "Everywhere", region: "Region", language: "Language", date: "Date",
  safe: "SafeSearch", safeValue: { strict: "Strict", moderate: "Moderate", off: "Off" }, safeAbout: { strict: "Leaves out what is for adults, and what can't be judged", moderate: "Leaves out pictures and videos for adults", off: "Leaves nothing out" },
  managed: "Set by whoever manages this computer",
  filters: "Filters", reset: "Reset filters", back: "As it was",
  filter: { size: "Size", shape: "Shape", colour: "Colour", type: "Type", licence: "Licence", length: "Length", outlet: "Outlet", order: "Order", open: "Opening hours", price: "Price", shop: "Shop", stock: "Availability" } as Record<string, string>,
  value: {
    small: "Small, under 200 px", medium: "Medium, 200 to 500 px", large: "Large, over 500 px", square: "Square", wide: "Wide", tall: "Tall",
    colour: "In colour", grey: "Black and white", red: "Red", orange: "Orange", yellow: "Yellow", green: "Green", blue: "Blue", purple: "Purple", brown: "Brown", black: "Black", white: "White",
    photo: "Photo", drawing: "Drawing", animated: "Animated", transparent: "Transparent",
    public: "Free of any rights", share: "May be shared", shareCommercially: "May be shared, also for business", modify: "May be changed and shared", modifyCommercially: "May be changed and shared, also for business",
    short: "Under 4 minutes", "length medium": "4 to 20 minutes", long: "Over 20 minutes", date: "Newest first", now: "Open now", yes: "In stock",
  } as Record<string, string>,
  best: "Best first", use: "Use", fromPrice: "From", toPrice: "To",

  choose: (site: string) => `Choose the result from ${site}`, chosen: many("1 chosen", "# chosen"), compare: "Compare side by side", most: "Four pages fit side by side.", oneMore: "Choose one more to compare",
  more: "More about this result", openBeside: "Open beside the results", openBehind: "Open in the background", copyLink: "Copy link", copied: "Copied", copy: "Copy", noCopy: "Windows didn't let VANTA copy this.",
  addCompare: "Choose to compare", dropCompare: "Don't compare", bookmark: "Bookmark", bookmarked: "Bookmarked", unmarked: "Bookmark removed",
  raise: (site: string) => `Show ${site} higher`, lower: (site: string) => `Show ${site} lower`, hide: (site: string) => `Hide ${site}`, asIs: (site: string) => `Show ${site} as it comes`,
  raised: (site: string) => `${site} will stand higher`, lowered: (site: string) => `${site} will stand lower`, hidden: (site: string) => `${site} is hidden`, unhidden: (site: string) => `${site} is shown again`, undo: "Undo",
  fromNow: "From the next search on.",
  why: "Why it is here", whyNot: "Nothing is known about why it is here.", lens: "Lens", you: "you",
  judge: "Say what you think", judgeGood: "This is what I wanted", judgeBad: "This isn't what I asked for", judgeOld: "It is out of date", judgeGone: "The page is gone", judgeMore: "More words, if you like", send: "Keep it", thanks: "Kept",
  judgeStays: "It stays on this computer.", judgeGoes: "You switched on sharing what you think, so it is sent without your name.",
  save: "Save this search", savedTo: (space: string) => `Saved to ${space}`, saveAbout: "Keep it in a Space",

  nothing: (words: string) => `Nothing found for “${words}”`, nothingFiltered: "These filters are on. Without them there may be something.", asked: "What was asked", less: "Fewer or other words, or the English or Arabic name, can help.",
  quoted: "Search without the quotation marks and other signs", elsewhere: "The same words on another site", elsewhereAbout: "Opens that site's own search. It gets your words.",
  cantReach: "No source could be reached", cantReachAbout: "This computer may be offline. VANTA's own index has nothing for these words.", again: "Search again", broken: "The search stopped", few: "This is all that was found.",
  end: "What was searched", covers: "VANTA Search asks only what is listed here. That is not the whole web.",
  didNot: "didn't answer", waiting: "still being asked", foundHere: many("1 result", "# results"), none: "nothing",
  note: {
    plain: (w: string) => `${w} isn't a search sign VANTA knows, so it was taken as a word.`, undated: (_: string, n: number) => (n === 1 ? "1 page without a known date was left out." : `${n} pages without a known date were left out.`),
    hidden: (_: string, n: number) => (n === 1 ? "1 result from a site you hid was left out." : `${n} results from sites you hid were left out.`),
    lens: (w: string, n: number) => (n === 1 ? `1 result was left out by the lens ${w}.` : `${n} results were left out by the lens ${w}.`),
    unsafe: (_: string, n: number) => (n === 1 ? "SafeSearch left out 1 result." : `SafeSearch left out ${n} results.`),
    filter: (w: string) => `No source that is on can filter by ${w}.`, region: (w: string) => `${w} doesn't know this country, so its results are from everywhere.`,
  } as Record<string, (what: string, count: number) => string>,
  rulesOn: "Your rules changed this order.", rulesOff: "Shown without your rules.", without: "Show without them", withRules: "Use them again", unhide: "Show them",

  answer: "Answer", about: "About", pictures: "Pictures", allOf: (kind: string) => `All ${kind.toLowerCase()}`, places: "Places", questions: "Questions", related: "Related", website: "Website", source: "Source", asOf: (t: string) => `As of ${t}`, gap: "Not available",
  takenFrom: "Word for word from the page", open: "Open", shut: "Close", amount: "Amount", swap: "The other way round", result: "Result", nowIs: (s: string) => `Now ${s}`,
  sky: { clear: "Clear", cloudy: "Partly cloudy", overcast: "Overcast", fog: "Fog", drizzle: "Drizzle", rain: "Rain", snow: "Snow", storm: "Thunderstorm" } as Record<string, string>,
  feels: "Feels like", wind: "Wind", humidity: "Humidity", rainy: "Chance of rain", sunrise: "Sunrise", sunset: "Sunset", daylight: (h: string, m: string) => `${h} h ${m} min of daylight`, minutes: (n: string) => `${n} minutes`, serves: (n: string) => `Serves ${n}`,
  low: "Lowest", high: "Highest", cardOf: { weather: "Weather", sun: "Sun", currency: "Exchange rate", crypto: "Crypto", stock: "Shares", definition: "Meaning", translation: "Translation", sport: "Sports", event: "Events", recipe: "Recipe", election: "Election" } as Record<string, string>,
  part: {} as Record<string, string>, openTab: "Open tab", inHistory: "History",

  author: "By", licence: "Licence", unknownLicence: "The source doesn't say. Ask before you use it.", sizeOf: "Size", openPage: "Open the page", openPicture: "Open the picture", previousPicture: "Previous picture", nextPicture: "Next picture", picture: "Picture", noPicture: "The picture couldn't be loaded.",
  lengthSay: (m: string) => `${m} long`, seller: "Seller", seenAt: (d: string) => `Price seen ${d}`, seenUnknown: "The source doesn't say when it saw this price.", noOffers: "No shop or price source is switched on, so there is nothing real to show here.",
  map: "Map", hours: "Hours", phone: "Phone", address: "Address", moved: "Moved by your rules", onMap: "Show on the map", searchHere: "Search this area", flat: "From above", tilted: "With buildings", zoomIn: "Closer", zoomOut: "Further away", north: "North up", noMap: "The map couldn't be loaded. The list is complete without it.", directions: "OpenStreetMap", noHours: "Hours aren't known", mapOff: "The map itself is switched off, so this is the list alone.",
  near: "Near", anywhere: "No place", nearNow: (p: string) => `Near ${p}`, place: "City or address", locate: "Where I am now", locating: "Asking Windows where this computer is", noPlace: "Windows didn't say where this computer is. Write a city instead.", exact: (km: string) => `Windows knows it to about ${km}. VANTA passes on no more than a square of one kilometre.`,

  settings: "Search settings", close: "Done", keys: "Keys", keyList: [
    ["/", "To the search field"], ["j k  ↓ ↑", "Next and previous result"], ["Enter", "Open"], ["Ctrl Enter", "Open in the background"], ["b", "Open beside the results"], ["x", "Choose to compare"], ["c", "Compare what is chosen"], ["h", "Hide the site"], ["w", "Why it is here"], ["m", "Everything for this result"], ["?", "This list"],
  ] as [string, string][],
  welcome: "What are you looking for?", welcomeAbout: "VANTA's own index answers on this computer. Other sources are asked too, as long as they are on, and each result says where it is from.",
  nobody: "VANTA isn't connected to its window.",
};
export type Said = typeof en;

const ar: Said = {
  search: "بحث", placeholder: "ابحث أو اكتب عنواناً", clear: "مسح", toResults: "إلى النتائج", skip: "انتقل إلى",
  kind: { web: "الويب", images: "الصور", videos: "الفيديو", news: "الأخبار", maps: "الخرائط", shopping: "التسوق", discussions: "النقاشات" },
  results: counted("نتيجة واحدة", "نتيجتان", "# نتائج", "# نتيجة"),
  page: (n) => `الصفحة ${n}`, previous: "الصفحة السابقة", next: "الصفحة التالية",
  own: "فهرس VANTA", here: "على هذا الجهاز", workedOut: "حُسب هنا", visited: "سبقت زيارته",
  and: (names) => new Intl.ListFormat("ar", { type: "conjunction" }).format(names),

  searched: (who, seconds) => `${who}، ${apart(seconds)} ث`, asking: (who) => `ما زلنا نسأل ${who}`, silent: (who) => `لم يصل رد من ${who}`,
  starting: "جارٍ البحث", higher: counted("وصلت نتيجة متأخرة ومكانها أعلى.", "وصلت نتيجتان متأخرتان ومكانهما أعلى.", "وصلت # نتائج متأخرة ومكانها أعلى.", "وصلت # نتيجة متأخرة ومكانها أعلى."), inOrder: "رتّبها",
  details: "أين جرى البحث",

  showing: (word) => `هذه نتائج ${word}.`, instead: (word) => `ابحث عن ${word} كما كُتبت`, meant: (word) => `هل تقصد ${word}؟`,

  any: "الكل", anyTime: "أي وقت", span: { "1d": "آخر ٢٤ ساعة", "7d": "آخر أسبوع", "31d": "آخر شهر", "365d": "آخر سنة" }, ownDates: "تواريخ تختارها",
  since: (d) => `منذ ${d}`, until: (d) => `حتى ${d}`, between: (a, b) => `من ${a} إلى ${b}`, from: "من", to: "إلى", useDates: "استخدم هذه التواريخ", wrongDates: "اليوم الأول بعد اليوم الأخير.",
  anyLanguage: "كل اللغات", everywhere: "كل البلدان", region: "البلد", language: "اللغة", date: "التاريخ",
  safe: "البحث الآمن", safeValue: { strict: "صارم", moderate: "متوسط", off: "متوقف" }, safeAbout: { strict: "يستبعد ما هو للبالغين وما لا يمكن الحكم عليه", moderate: "يستبعد صور البالغين ومقاطعهم", off: "لا يستبعد شيئاً" },
  managed: "حدّده من يدير هذا الجهاز",
  filters: "عوامل التصفية", reset: "إلغاء التصفية", back: "كما كان",
  filter: { size: "الحجم", shape: "الشكل", colour: "اللون", type: "النوع", licence: "الترخيص", length: "المدة", outlet: "المصدر", order: "الترتيب", open: "ساعات العمل", price: "السعر", shop: "المتجر", stock: "التوفر" },
  value: {
    small: "صغيرة، أقل من ٢٠٠ بكسل", medium: "متوسطة، من ٢٠٠ إلى ٥٠٠ بكسل", large: "كبيرة، أكثر من ٥٠٠ بكسل", square: "مربعة", wide: "عريضة", tall: "طويلة",
    colour: "ملونة", grey: "أبيض وأسود", red: "أحمر", orange: "برتقالي", yellow: "أصفر", green: "أخضر", blue: "أزرق", purple: "بنفسجي", brown: "بني", black: "أسود", white: "أبيض",
    photo: "صورة فوتوغرافية", drawing: "رسم", animated: "متحركة", transparent: "شفافة",
    public: "بلا أي حقوق", share: "يُسمح بمشاركتها", shareCommercially: "يُسمح بمشاركتها حتى تجارياً", modify: "يُسمح بتعديلها ومشاركتها", modifyCommercially: "يُسمح بتعديلها ومشاركتها حتى تجارياً",
    short: "أقل من ٤ دقائق", "length medium": "من ٤ إلى ٢٠ دقيقة", long: "أكثر من ٢٠ دقيقة", date: "الأحدث أولاً", now: "مفتوح الآن", yes: "متوفر",
  },
  best: "الأنسب أولاً", use: "تطبيق", fromPrice: "من", toPrice: "إلى",

  choose: (site) => `اختر نتيجة ${site}`, chosen: counted("اخترت نتيجة واحدة", "اخترت نتيجتين", "اخترت # نتائج", "اخترت # نتيجة"), compare: "قارن جنباً إلى جنب", most: "تتسع المقارنة لأربع صفحات.", oneMore: "اختر نتيجة أخرى للمقارنة",
  more: "المزيد عن هذه النتيجة", openBeside: "افتح بجانب النتائج", openBehind: "افتح في الخلفية", copyLink: "انسخ الرابط", copied: "نُسخ", copy: "انسخ", noCopy: "لم يسمح Windows بالنسخ.",
  addCompare: "اختر للمقارنة", dropCompare: "أزل من المقارنة", bookmark: "أضف إشارة مرجعية", bookmarked: "أضيفت الإشارة المرجعية", unmarked: "أزيلت الإشارة المرجعية",
  raise: (site) => `ارفع ${site}`, lower: (site) => `أنزل ${site}`, hide: (site) => `أخفِ ${site}`, asIs: (site) => `أعد ${site} إلى ترتيبه`,
  raised: (site) => `سيظهر ${site} أعلى`, lowered: (site) => `سيظهر ${site} أدنى`, hidden: (site) => `أُخفي ${site}`, unhidden: (site) => `عاد ${site} إلى النتائج`, undo: "تراجع",
  fromNow: "ابتداءً من البحث التالي.",
  why: "لماذا هو هنا", whyNot: "لا يُعرف سبب ظهوره هنا.", lens: "العدسة", you: "أنت",
  judge: "ما رأيك", judgeGood: "هذا ما أردته", judgeBad: "ليس ما سألت عنه", judgeOld: "قديم", judgeGone: "لم تعد الصفحة موجودة", judgeMore: "أضف ما تشاء", send: "احفظ الرأي", thanks: "حُفظ",
  judgeStays: "يبقى على هذا الجهاز.", judgeGoes: "فعّلت مشاركة رأيك، فيُرسل بلا اسمك.",
  save: "احفظ هذا البحث", savedTo: (space) => `حُفظ في ${space}`, saveAbout: "احفظه في مساحة",

  nothing: (words) => `لا نتائج عن «${words}»`, nothingFiltered: "عوامل التصفية هذه مفعّلة، وقد تظهر نتائج بدونها.", asked: "من سُئل", less: "قد تفيد كلمات أقل أو غيرها، أو الاسم بالعربية أو الإنجليزية.",
  quoted: "ابحث بلا علامات الاقتباس والرموز الأخرى", elsewhere: "الكلمات نفسها في موقع آخر", elsewhereAbout: "يفتح بحث ذلك الموقع، وتصل إليه كلماتك.",
  cantReach: "تعذّر الوصول إلى أي مصدر", cantReachAbout: "قد يكون هذا الجهاز غير متصل. ليس في فهرس VANTA شيء عن هذه الكلمات.", again: "ابحث مجدداً", broken: "توقف البحث", few: "هذا كل ما عُثر عليه.",
  end: "أين جرى البحث", covers: "لا يسأل بحث VANTA إلا المذكور هنا، وهذا ليس الويب كله.",
  didNot: "لم يرد", waiting: "ما زال يُسأل", foundHere: counted("نتيجة واحدة", "نتيجتان", "# نتائج", "# نتيجة"), none: "لا شيء",
  note: {
    plain: (w) => `لا يعرف VANTA الرمز ${w} فعدّه كلمة.`, undated: (_, n) => counted("استُبعدت صفحة لا يُعرف تاريخها.", "استُبعدت صفحتان لا يُعرف تاريخهما.", "استُبعدت # صفحات لا يُعرف تاريخها.", "استُبعدت # صفحة لا يُعرف تاريخها.")(n),
    hidden: (_, n) => counted("استُبعدت نتيجة من موقع أخفيته.", "استُبعدت نتيجتان من مواقع أخفيتها.", "استُبعدت # نتائج من مواقع أخفيتها.", "استُبعدت # نتيجة من مواقع أخفيتها.")(n),
    lens: (w, n) => `${counted("نتيجة واحدة استبعدتها", "نتيجتان استبعدتهما", "# نتائج استبعدتها", "# نتيجة استبعدتها")(n)} العدسة ${w}.`,
    unsafe: (_, n) => counted("استبعد البحث الآمن نتيجة واحدة.", "استبعد البحث الآمن نتيجتين.", "استبعد البحث الآمن # نتائج.", "استبعد البحث الآمن # نتيجة.")(n),
    filter: (w) => `لا يستطيع أي مصدر مفعّل التصفية حسب ${w}.`, region: (w) => `لا يعرف ${w} هذا البلد، فنتائجه من كل مكان.`,
  },
  rulesOn: "غيّرت قواعدك هذا الترتيب.", rulesOff: "تظهر بلا قواعدك.", without: "اعرضها بدونها", withRules: "استخدمها مجدداً", unhide: "اعرضها",

  answer: "الجواب", about: "نبذة", pictures: "صور", allOf: (kind) => `كل ${kind}`, places: "أماكن", questions: "أسئلة", related: "عمليات بحث قريبة", website: "الموقع", source: "المصدر", asOf: (t) => `حتى ${t}`, gap: "غير متاح",
  takenFrom: "منقول حرفياً من الصفحة", open: "افتح", shut: "أغلق", amount: "المبلغ", swap: "اعكس الاتجاه", result: "الناتج", nowIs: (s) => `الآن ${s}`,
  sky: { clear: "صافٍ", cloudy: "غائم جزئياً", overcast: "غائم", fog: "ضباب", drizzle: "رذاذ", rain: "مطر", snow: "ثلج", storm: "عاصفة رعدية" },
  feels: "المحسوسة", wind: "الرياح", humidity: "الرطوبة", rainy: "احتمال المطر", sunrise: "الشروق", sunset: "الغروب", daylight: (h, m) => `النهار ${h} س ${m} د`, minutes: (n) => `${n} دقيقة`, serves: (n) => `يكفي ${n}`,
  low: "الأدنى", high: "الأعلى", cardOf: { weather: "الطقس", sun: "الشمس", currency: "سعر الصرف", crypto: "عملة رقمية", stock: "سهم", definition: "المعنى", translation: "ترجمة", sport: "رياضة", event: "فعاليات", recipe: "وصفة", election: "انتخابات" },
  part: { noun: "اسم", verb: "فعل", adjective: "صفة", adverb: "ظرف" }, openTab: "تبويب مفتوح", inHistory: "السجل",

  author: "تصوير", licence: "الترخيص", unknownLicence: "لا يذكره المصدر. استأذن قبل استخدامها.", sizeOf: "الأبعاد", openPage: "افتح الصفحة", openPicture: "افتح الصورة", previousPicture: "الصورة السابقة", nextPicture: "الصورة التالية", picture: "صورة", noPicture: "تعذّر تحميل الصورة.",
  lengthSay: (m) => `المدة ${m}`, seller: "البائع", seenAt: (d) => `شوهد السعر ${d}`, seenUnknown: "لا يذكر المصدر متى شاهد هذا السعر.", noOffers: "لا مصدر مفعّل للمتاجر والأسعار، فلا شيء حقيقي يُعرض هنا.",
  map: "الخريطة", hours: "ساعات العمل", phone: "الهاتف", address: "العنوان", moved: "نقلته قواعدك", onMap: "أظهره على الخريطة", searchHere: "ابحث في هذه المنطقة", flat: "من الأعلى", tilted: "مع المباني", zoomIn: "تكبير", zoomOut: "تصغير", north: "الشمال إلى الأعلى", noMap: "تعذّر تحميل الخريطة. القائمة كاملة بدونها.", directions: "OpenStreetMap", noHours: "ساعات العمل غير معروفة", mapOff: "الخريطة نفسها متوقفة، فهذه القائمة وحدها.",
  near: "قرب", anywhere: "بلا مكان", nearNow: (p) => `قرب ${p}`, place: "مدينة أو عنوان", locate: "مكاني الآن", locating: "نسأل Windows عن مكان هذا الجهاز", noPlace: "لم يحدد Windows مكان هذا الجهاز. اكتب اسم مدينة.", exact: (km) => `يعرفه Windows بدقة ${km} تقريباً، ولا يمرر VANTA إلا مربعاً طوله كيلومتر.`,

  settings: "إعدادات البحث", close: "تم", keys: "لوحة المفاتيح", keyList: [
    ["/", "إلى خانة البحث"], ["j k  ↓ ↑", "النتيجة التالية والسابقة"], ["Enter", "افتح"], ["Ctrl Enter", "افتح في الخلفية"], ["b", "افتح بجانب النتائج"], ["x", "اختر للمقارنة"], ["c", "قارن ما اخترته"], ["h", "أخفِ الموقع"], ["w", "لماذا هو هنا"], ["m", "كل ما يخص هذه النتيجة"], ["?", "هذه القائمة"],
  ],
  welcome: "عمّ تبحث؟", welcomeAbout: "يجيب فهرس VANTA من هذا الجهاز. وتُسأل مصادر أخرى ما دامت مفعّلة، وتذكر كل نتيجة من أين جاءت.",
  nobody: "VANTA غير متصل بنافذته.",
};
export const WORDS = { en, ar };
export type Tongue = keyof typeof WORDS;

/** More Arabic letters than others, leaving out addresses and the names of operators. */
export function isArabic(text: string): boolean {
  const words = text.replace(/\b[a-z]+:\S*/gi, " ");
  return (words.match(/\p{Script=Arabic}/gu)?.length ?? 0) > (words.match(/\p{Script=Latin}/gu)?.length ?? 0);
}

/** Numbers and dates of a country, in the language of the page. */
export class Writing {
  readonly locale: string;
  constructor(tongue: Tongue, region: string | null) {
    let locale: string = tongue;
    try {
      // English goes with the world's order of day and month, not the American one, unless the person is there.
      locale = new Intl.Locale(tongue, { region: region ?? (tongue === "en" ? "GB" : undefined) }).toString();
    } catch { /* A region nobody knows: the language alone. */ }
    this.locale = locale;
  }
  number = (n: number, most = 0) => new Intl.NumberFormat(this.locale, { maximumFractionDigits: most }).format(n);
  seconds = (ms: number) => new Intl.NumberFormat(this.locale, { maximumFractionDigits: ms < 100 ? 2 : 1, minimumFractionDigits: 1 }).format(Math.max(ms, 10) / 1000);
  money(price: string, currency: string) {
    const n = Number(price.replace(/,/g, ""));
    try {
      if (price && Number.isFinite(n)) return new Intl.NumberFormat(this.locale, { style: "currency", currency, currencyDisplay: "code" }).format(n);
    } catch { /* Not a currency there is. */ }
    return `${price} ${currency}`.trim();
  }
  date = (at: number, year = true) => new Intl.DateTimeFormat(this.locale, { day: "numeric", month: "short", ...(year && { year: "numeric" }), timeZone: "UTC" }).format(at);
  time = (at: number, zone?: string) => new Intl.DateTimeFormat(this.locale, { hour: "numeric", minute: "2-digit", ...(zone && { timeZone: zone }) }).format(at);
  moment = (at: number) => new Intl.DateTimeFormat(this.locale, { day: "numeric", month: "short", hour: "numeric", minute: "2-digit" }).format(at);
  /** `3 hours ago` for the last week, the date before that. */
  when(at: number, now = Date.now()) {
    const minutes = Math.round((now - at) / 60_000), days = Math.round(minutes / 1440);
    if (minutes < 0 || days > 6) return this.date(at);
    const ago = new Intl.RelativeTimeFormat(this.locale, { numeric: "auto" });
    return minutes < 60 ? ago.format(-Math.max(1, minutes), "minute") : minutes < 1440 ? ago.format(-Math.round(minutes / 60), "hour") : ago.format(-days, "day");
  }
  name(type: "region" | "language" | "currency", code: string) {
    try {
      return new Intl.DisplayNames(this.locale, { type }).of(code) ?? code;
    } catch {
      return code;
    }
  }
  day = (at: number, zone?: string) => new Intl.DateTimeFormat(this.locale, { weekday: "short", ...(zone && { timeZone: zone }) }).format(at);
  unit = (n: number, unit: string, most = 0) => new Intl.NumberFormat(this.locale, { style: "unit", unit, maximumFractionDigits: most }).format(n);
  days = (n: number) => (n > 0 ? new Intl.NumberFormat(this.locale, { style: "unit", unit: "day", unitDisplay: "long" }).format(n) : "");
  length(seconds: number) {
    const two = (n: number) => String(n).padStart(2, "0"), h = Math.floor(seconds / 3600), m = Math.floor(seconds / 60) % 60;
    return `${h ? `${h}:${two(m)}` : m}:${two(Math.round(seconds) % 60)}`;
  }
}

export const plain = (words: Found["title"]) => words.map((w) => w.text).join("");
