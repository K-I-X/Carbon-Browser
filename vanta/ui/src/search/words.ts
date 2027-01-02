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
  ({ zero: lots, one, two, few, many: lots, other: lots })[arabic.select(n)].replace("#", n.toLocaleString("en"));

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
  raise: (site: string) => `Show ${site} higher`, lower: (site: string) => `Show ${site} lower`, hide: (site: string) => `Hide ${site}`,
  raised: (site: string) => `${site} will stand higher`, lowered: (site: string) => `${site} will stand lower`, hidden: (site: string) => `${site} is hidden`, unhidden: (site: string) => `${site} is shown again`, undo: "Undo",
  fromNow: "From the next search on.",
  why: "Why it is here", whyNot: "Nothing is known about why it is here.", lens: "Lens", you: "you",
  judge: "Say what you think", judgeGood: "This is what I wanted", judgeBad: "This isn't what I asked for", judgeOld: "It is out of date", judgeGone: "The page is gone", judgeMore: "More words, if you like", send: "Keep it", thanks: "Kept",
  judgeStays: "It stays on this computer.", judgeGoes: "You switched on sharing what you think, so it is sent without your name.",
  save: "Save this search", savedTo: (space: string) => `Saved to ${space}`,

  nothing: (words: string) => `Nothing found for “${words}”`, nothingFiltered: "These filters are on. Without them there may be something.", asked: "What was asked", less: "Fewer or other words, or the English or Arabic name, can help.",
  quoted: "Search without the quotation marks and other signs", elsewhere: "The same words on another site", elsewhereAbout: "Opens that site's own search. It gets your words.",
  cantReach: "No source could be reached", cantReachAbout: "This computer may be offline. VANTA's own index has nothing for these words.", again: "Search again", broken: "The search stopped", few: "This is all that was found.",
  end: "What was searched", covers: "VANTA Search asks only what is listed here. That is not the whole web.",
  ofOne: (w: string) => `From ${w}`, ownOrder: "In that source's own order, apart from the other results.", others: "More results",
  didNot: "didn't answer", waiting: "still being asked", foundHere: many("1 result", "# results"), none: "nothing",
  note: {
    plain: (w: string) => `${w} isn't a search sign VANTA knows, so it was taken as a word.`, undated: (_: string, n: number) => (n === 1 ? "1 page without a known date was left out." : `${n} pages without a known date were left out.`),
    cut: (w: string) => `That is longer than a search can be, so everything from ${w} on was left out.`, shown: (w: string) => `You hid ${w}. You asked for it here, so it is shown this once.`,
    few: (_: string, n: number) => (n === 0 ? "No page here has all of these words." : n === 1 ? "Only 1 page here has all of these words." : `Only ${n} pages here have all of these words.`),
    hidden: (_: string, n: number) => (n === 1 ? "1 result from a site you hid was left out." : `${n} results from sites you hid were left out.`),
    lens: (w: string, n: number) => (n === 1 ? `1 result was left out by the lens ${w}.` : `${n} results were left out by the lens ${w}.`),
    unsafe: (_: string, n: number) => (n === 1 ? "SafeSearch left out 1 result." : `SafeSearch left out ${n} results.`),
    filter: (w: string) => `No source that is on can filter by ${w}.`, region: (w: string) => `${w} doesn't know this country, so its results are from everywhere.`,
  } as Record<string, (what: string, count: number) => string>,
  rulesOn: "Your rules changed this order.", rulesOff: "Shown without your rules.", without: "Show without them", withRules: "Use them again",

  answer: "Answer", about: "About", pictures: "Pictures", allOf: (kind: string) => `All ${kind.toLowerCase()}`, places: "Places", questions: "Questions", related: "Related", website: "Website", source: "Source", asOf: (t: string) => `As of ${t}`, gap: "Not available",
  takenFrom: "Word for word from the page", open: "Open", shut: "Close", amount: "Amount", swap: "The other way round", result: "Result",
  sky: { clear: "Clear", cloudy: "Partly cloudy", overcast: "Overcast", fog: "Fog", drizzle: "Drizzle", rain: "Rain", snow: "Snow", storm: "Thunderstorm" } as Record<string, string>,
  feels: "Feels like", wind: "Wind", humidity: "Humidity", rainy: "Chance of rain", sunrise: "Sunrise", sunset: "Sunset", daylight: (h: string, m: string) => `${h} h ${m} min of daylight`, minutes: (n: string) => `${n} minutes`, serves: (n: string) => `Serves ${n}`,
  low: "Lowest", high: "Highest", cardOf: { weather: "Weather", sun: "Sun", currency: "Exchange rate", crypto: "Crypto", stock: "Shares", definition: "Meaning", translation: "Translation", sport: "Sports", event: "Events", recipe: "Recipe", election: "Election", holidays: "Holidays" } as Record<string, string>,
  part: {} as Record<string, string>, openTab: "Open tab", inHistory: "History",

  author: "By", licence: "Licence", unknownLicence: "The source doesn't say. Ask before you use it.", sizeOf: "Size", openPage: "Open the page", openPicture: "Open the picture", previousPicture: "Previous picture", nextPicture: "Next picture", picture: "Picture", noPicture: "The picture couldn't be loaded.",
  lengthSay: (m: string) => `${m} long`, seller: "Seller", seenAt: (d: string) => `Price seen ${d}`, seenUnknown: "The source doesn't say when it saw this price.", noOffers: "No shop or price source is switched on, so there is nothing real to show here.",
  map: "Map", hours: "Hours", phone: "Phone", address: "Address", moved: "Moved by your rules", onMap: "Show on the map", searchHere: "Search this area", flat: "From above", tilted: "With buildings", zoomIn: "Closer", zoomOut: "Further away", north: "North up", noMap: "The map couldn't be loaded. The list is complete without it.", directions: "OpenStreetMap", noHours: "Hours aren't known", mapOff: "The map itself is switched off, so this is the list alone.", mapNone: "VANTA's map isn't on this computer, so this is the list alone.",
  near: "Near", anywhere: "No place", nearNow: (p: string) => `Near ${p}`, place: "City or address", locate: "Where I am now", locating: "Asking Windows where this computer is", noPlace: "Windows didn't say where this computer is. Write a city instead.", exact: (km: string) => `Windows knows it to about ${km}. VANTA passes on no more than a square of one kilometre.`,

  settings: "Search settings", close: "Done", keys: "Keys", keyList: [
    ["/", "To the search field"], ["j k  ↓ ↑", "Next and previous result"], ["Enter", "Open"], ["Ctrl Enter", "Open in the background"], ["b", "Open beside the results"], ["x", "Choose to compare"], ["c", "Compare what is chosen"], ["h", "Hide the site"], ["w", "Why it is here"], ["m", "Everything for this result"], ["?", "This list"],
  ] as [string, string][],
  set: {
    results: "Results", sites: "Your sites", lenses: "Lenses", shortcuts: "Shortcuts", sources: "Sources", auto: "By itself", pageLanguage: "Language of this page", pageLanguageAbout: "By itself: the language you ask in",
    regionAbout: "What is near comes first", nearAbout: "Used for weather, places and “near me”", units: "Units", metric: "Metric", imperial: "Imperial", newTab: "Open results in a new tab", suggest: "Suggestions from the web", suggestAbout: "What you type goes to the sources that are on, while you type",
    discussions: "Discussions among the results", feedback: "Share what you think of results", feedbackAbout: "Sends the words, the result and your opinion, without your name",
    sitesNone: "No site stands higher, lower or hidden. The menu of each result does that.", addSite: "Add a site", add: "Add", reset: "Forget all", forgotten: "All sites come as they are again", remove: "Remove", noSite: "Write a site, like example.org.",
    weight: { "-3": "Hidden", "-2": "Much lower", "-1": "Lower", "0": "As it comes", "1": "Higher", "2": "Much higher" } as Record<string, string>,
    lensesAbout: "A lens is a list of rules about sites and addresses. It changes the order of what was found, and can't find anything new.", make: "New lens", file: "From a file", address: "From an address", fetch: "Fetch", addressHint: "https address of a .goggle or text file", follow: "Offer it in every search", use: "Use now", change: "Change", copyChange: "Copy and change", save: "Save it as a file", find: "Find a lens",
    by: (who: string, licence: string) => [who && `by ${who}`, licence].filter(Boolean).join(", "), rules: many("1 rule", "# rules"), removed: (name: string) => `${name} is removed`, tooBig: "This file is larger than 2 MB, so it isn't a lens.",
    text: "Rules, one in a line", keep: "Keep this lens", line: (n: string) => `Line ${n}`, moves: "What it does to the results on this page", same: "Nothing on this page moves.", left: "Left out", now: "Now", then: "With it", nothingFound: "Search for something first, then you see here what moves.",
    bang: "Use ! shortcuts", bangAbout: "!w otters goes straight to Wikipedia's own search", findBang: "Find a shortcut or a site", name: "Name", title: "Title", url: "Address, with %s for the words", keepBang: "Keep this shortcut", ownBang: "A shortcut of your own", wrongName: "A name has letters, digits and no spaces.", wrongUrl: "It starts with https:// and has %s where the words go.", noBang: "No shortcut has these words.",
    always: "Always on", sees: "Gets to see", holds: "Holds", needs: "Missing", own: "Yours", more: "More", cancel: "Cancel", stopUse: "Stop using", check: "Look for a newer version", asLens: "Save them as a lens file",
    kept: (name: string) => `${name} is kept`, fetched: (name: string) => `${name} is here`, unchanged: (name: string) => `${name} hasn't changed`, was: (n: string) => `was at place ${n}`, starter: "! name: My lens\n! description: \n\n",
    forms: [["higher example.org", "This site higher"], ["lower example.org/blog 3", "This part of a site lower, by 3 of 10"], ["never example.org", "Leave this site out"], ["/forum/$boost=2", "Addresses with these letters higher"]] as [string, string][],
  },
  makeLens: "Find or make a lens", yourSites: "Your sites",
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

  any: "الكل", anyTime: "أي وقت", span: { "1d": "آخر 24 ساعة", "7d": "آخر أسبوع", "31d": "آخر شهر", "365d": "آخر سنة" }, ownDates: "تواريخ تختارها",
  since: (d) => `منذ ${d}`, until: (d) => `حتى ${d}`, between: (a, b) => `من ${a} إلى ${b}`, from: "من", to: "إلى", useDates: "استخدم هذه التواريخ", wrongDates: "اليوم الأول بعد اليوم الأخير.",
  anyLanguage: "كل اللغات", everywhere: "كل البلدان", region: "البلد", language: "اللغة", date: "التاريخ",
  safe: "البحث الآمن", safeValue: { strict: "صارم", moderate: "متوسط", off: "متوقف" }, safeAbout: { strict: "يستبعد ما هو للبالغين وما لا يمكن الحكم عليه", moderate: "يستبعد صور البالغين ومقاطعهم", off: "لا يستبعد شيئاً" },
  managed: "حدّده من يدير هذا الجهاز",
  filters: "عوامل التصفية", reset: "إلغاء التصفية", back: "كما كان",
  filter: { size: "الحجم", shape: "الشكل", colour: "اللون", type: "النوع", licence: "الترخيص", length: "المدة", outlet: "المصدر", order: "الترتيب", open: "ساعات العمل", price: "السعر", shop: "المتجر", stock: "التوفر" },
  value: {
    small: "صغيرة، أقل من 200 بكسل", medium: "متوسطة، من 200 إلى 500 بكسل", large: "كبيرة، أكثر من 500 بكسل", square: "مربعة", wide: "عريضة", tall: "طويلة",
    colour: "ملونة", grey: "أبيض وأسود", red: "أحمر", orange: "برتقالي", yellow: "أصفر", green: "أخضر", blue: "أزرق", purple: "بنفسجي", brown: "بني", black: "أسود", white: "أبيض",
    photo: "صورة فوتوغرافية", drawing: "رسم", animated: "متحركة", transparent: "شفافة",
    public: "بلا أي حقوق", share: "يُسمح بمشاركتها", shareCommercially: "يُسمح بمشاركتها حتى تجارياً", modify: "يُسمح بتعديلها ومشاركتها", modifyCommercially: "يُسمح بتعديلها ومشاركتها حتى تجارياً",
    short: "أقل من 4 دقائق", "length medium": "من 4 إلى 20 دقيقة", long: "أكثر من 20 دقيقة", date: "الأحدث أولاً", now: "مفتوح الآن", yes: "متوفر",
  },
  best: "الأنسب أولاً", use: "تطبيق", fromPrice: "من", toPrice: "إلى",

  choose: (site) => `اختر نتيجة ${site}`, chosen: counted("اخترت نتيجة واحدة", "اخترت نتيجتين", "اخترت # نتائج", "اخترت # نتيجة"), compare: "قارن جنباً إلى جنب", most: "تتسع المقارنة لأربع صفحات.", oneMore: "اختر نتيجة أخرى للمقارنة",
  more: "المزيد عن هذه النتيجة", openBeside: "افتح بجانب النتائج", openBehind: "افتح في الخلفية", copyLink: "انسخ الرابط", copied: "نُسخ", copy: "انسخ", noCopy: "لم يسمح Windows بالنسخ.",
  addCompare: "اختر للمقارنة", dropCompare: "أزل من المقارنة", bookmark: "أضف إشارة مرجعية", bookmarked: "أضيفت الإشارة المرجعية", unmarked: "أزيلت الإشارة المرجعية",
  raise: (site) => `ارفع ${site}`, lower: (site) => `أنزل ${site}`, hide: (site) => `أخفِ ${site}`,
  raised: (site) => `سيظهر ${site} أعلى`, lowered: (site) => `سيظهر ${site} أدنى`, hidden: (site) => `أُخفي ${site}`, unhidden: (site) => `عاد ${site} إلى النتائج`, undo: "تراجع",
  fromNow: "ابتداءً من البحث التالي.",
  why: "لماذا هو هنا", whyNot: "لا يُعرف سبب ظهوره هنا.", lens: "العدسة", you: "أنت",
  judge: "ما رأيك", judgeGood: "هذا ما أردته", judgeBad: "ليس ما سألت عنه", judgeOld: "قديم", judgeGone: "لم تعد الصفحة موجودة", judgeMore: "أضف ما تشاء", send: "احفظ الرأي", thanks: "حُفظ",
  judgeStays: "يبقى على هذا الجهاز.", judgeGoes: "فعّلت مشاركة رأيك، فيُرسل بلا اسمك.",
  save: "احفظ هذا البحث", savedTo: (space) => `حُفظ في ${space}`,

  nothing: (words) => `لا نتائج عن «${words}»`, nothingFiltered: "عوامل التصفية هذه مفعّلة، وقد تظهر نتائج بدونها.", asked: "من سُئل", less: "قد تفيد كلمات أقل أو غيرها، أو الاسم بالعربية أو الإنجليزية.",
  quoted: "ابحث بلا علامات الاقتباس والرموز الأخرى", elsewhere: "الكلمات نفسها في موقع آخر", elsewhereAbout: "يفتح بحث ذلك الموقع، وتصل إليه كلماتك.",
  cantReach: "تعذّر الوصول إلى أي مصدر", cantReachAbout: "قد يكون هذا الجهاز غير متصل. ليس في فهرس VANTA شيء عن هذه الكلمات.", again: "ابحث مجدداً", broken: "توقف البحث", few: "هذا كل ما عُثر عليه.",
  end: "أين جرى البحث", covers: "لا يسأل بحث VANTA إلا المذكور هنا، وهذا ليس الويب كله.",
  ofOne: (w) => `من ${w}`, ownOrder: "بترتيب هذا المصدر، منفصلة عن سائر النتائج.", others: "نتائج أخرى",
  didNot: "لم يرد", waiting: "ما زال يُسأل", foundHere: counted("نتيجة واحدة", "نتيجتان", "# نتائج", "# نتيجة"), none: "لا شيء",
  note: {
    plain: (w) => `لا يعرف VANTA الرمز ${w} فعدّه كلمة.`, undated: (_, n) => counted("استُبعدت صفحة لا يُعرف تاريخها.", "استُبعدت صفحتان لا يُعرف تاريخهما.", "استُبعدت # صفحات لا يُعرف تاريخها.", "استُبعدت # صفحة لا يُعرف تاريخها.")(n),
    cut: (w) => `هذا أطول مما يتسع له البحث، فتُرك كل شيء ابتداءً من ${w}.`, shown: (w) => `أخفيت ${w}، لكنك سألت عنه هنا، فيظهر هذه المرة.`,
    few: (_, n) => (n === 0 ? "لا توجد هنا صفحة فيها كل هذه الكلمات." : n === 1 ? "صفحة واحدة هنا فيها كل هذه الكلمات." : "صفحتان هنا فيهما كل هذه الكلمات."),
    hidden: (_, n) => counted("استُبعدت نتيجة من موقع أخفيته.", "استُبعدت نتيجتان من مواقع أخفيتها.", "استُبعدت # نتائج من مواقع أخفيتها.", "استُبعدت # نتيجة من مواقع أخفيتها.")(n),
    lens: (w, n) => `${counted("نتيجة واحدة استبعدتها", "نتيجتان استبعدتهما", "# نتائج استبعدتها", "# نتيجة استبعدتها")(n)} العدسة ${w}.`,
    unsafe: (_, n) => counted("استبعد البحث الآمن نتيجة واحدة.", "استبعد البحث الآمن نتيجتين.", "استبعد البحث الآمن # نتائج.", "استبعد البحث الآمن # نتيجة.")(n),
    filter: (w) => `لا يستطيع أي مصدر مفعّل التصفية حسب ${w}.`, region: (w) => `لا يعرف ${w} هذا البلد، فنتائجه من كل مكان.`,
  },
  rulesOn: "غيّرت قواعدك هذا الترتيب.", rulesOff: "تظهر بلا قواعدك.", without: "اعرضها بدونها", withRules: "استخدمها مجدداً",

  answer: "الجواب", about: "نبذة", pictures: "صور", allOf: (kind) => `كل ${kind}`, places: "أماكن", questions: "أسئلة", related: "عمليات بحث قريبة", website: "الموقع", source: "المصدر", asOf: (t) => `كما في ${t}`, gap: "غير متاح",
  takenFrom: "منقول حرفياً من الصفحة", open: "افتح", shut: "أغلق", amount: "المبلغ", swap: "اعكس الاتجاه", result: "الناتج",
  sky: { clear: "صافٍ", cloudy: "غائم جزئياً", overcast: "غائم", fog: "ضباب", drizzle: "رذاذ", rain: "مطر", snow: "ثلج", storm: "عاصفة رعدية" },
  feels: "المحسوسة", wind: "الرياح", humidity: "الرطوبة", rainy: "احتمال المطر", sunrise: "الشروق", sunset: "الغروب", daylight: (h, m) => `النهار ${h} س ${m} د`, minutes: (n) => `${n} دقيقة`, serves: (n) => `يكفي ${n}`,
  low: "الأدنى", high: "الأعلى", cardOf: { weather: "الطقس", sun: "الشمس", currency: "سعر الصرف", crypto: "عملة رقمية", stock: "سهم", definition: "المعنى", translation: "ترجمة", sport: "رياضة", event: "فعاليات", recipe: "وصفة", election: "انتخابات", holidays: "العطل" },
  part: { noun: "اسم", verb: "فعل", adjective: "صفة", adverb: "ظرف" }, openTab: "تبويب مفتوح", inHistory: "السجل",

  author: "تصوير", licence: "الترخيص", unknownLicence: "لا يذكره المصدر. استأذن قبل استخدامها.", sizeOf: "الأبعاد", openPage: "افتح الصفحة", openPicture: "افتح الصورة", previousPicture: "الصورة السابقة", nextPicture: "الصورة التالية", picture: "صورة", noPicture: "تعذّر تحميل الصورة.",
  lengthSay: (m) => `المدة ${m}`, seller: "البائع", seenAt: (d) => `شوهد السعر ${d}`, seenUnknown: "لا يذكر المصدر متى شاهد هذا السعر.", noOffers: "لا مصدر مفعّل للمتاجر والأسعار، فلا شيء حقيقي يُعرض هنا.",
  map: "الخريطة", hours: "ساعات العمل", phone: "الهاتف", address: "العنوان", moved: "نقلته قواعدك", onMap: "أظهره على الخريطة", searchHere: "ابحث في هذه المنطقة", flat: "من الأعلى", tilted: "مع المباني", zoomIn: "تكبير", zoomOut: "تصغير", north: "الشمال إلى الأعلى", noMap: "تعذّر تحميل الخريطة. القائمة كاملة بدونها.", directions: "OpenStreetMap", noHours: "ساعات العمل غير معروفة", mapOff: "الخريطة نفسها متوقفة، فهذه القائمة وحدها.", mapNone: "خريطة VANTA ليست على هذا الجهاز، فهذه القائمة وحدها.",
  near: "قرب", anywhere: "بلا مكان", nearNow: (p) => `قرب ${p}`, place: "مدينة أو عنوان", locate: "مكاني الآن", locating: "نسأل Windows عن مكان هذا الجهاز", noPlace: "لم يحدد Windows مكان هذا الجهاز. اكتب اسم مدينة.", exact: (km) => `يعرفه Windows بدقة ${km} تقريباً، ولا يمرر VANTA إلا مربعاً طوله كيلومتر.`,

  settings: "إعدادات البحث", close: "تم", keys: "لوحة المفاتيح", keyList: [
    ["/", "إلى خانة البحث"], ["j k  ↓ ↑", "النتيجة التالية والسابقة"], ["Enter", "افتح"], ["Ctrl Enter", "افتح في الخلفية"], ["b", "افتح بجانب النتائج"], ["x", "اختر للمقارنة"], ["c", "قارن ما اخترته"], ["h", "أخفِ الموقع"], ["w", "لماذا هو هنا"], ["m", "كل ما يخص هذه النتيجة"], ["?", "هذه القائمة"],
  ],
  set: {
    results: "النتائج", sites: "مواقعك", lenses: "العدسات", shortcuts: "الاختصارات", sources: "المصادر", auto: "تلقائي", pageLanguage: "لغة هذه الصفحة", pageLanguageAbout: "تلقائي: اللغة التي تسأل بها",
    regionAbout: "القريب يأتي أولاً", nearAbout: "للطقس والأماكن وكلمة «قريب مني»", units: "الوحدات", metric: "مترية", imperial: "إمبراطورية", newTab: "افتح النتائج في تبويب جديد", suggest: "اقتراحات من الويب", suggestAbout: "يصل ما تكتبه إلى المصادر المفعّلة أثناء الكتابة",
    discussions: "نقاشات بين النتائج", feedback: "شارك رأيك في النتائج", feedbackAbout: "تُرسل الكلمات والنتيجة ورأيك بلا اسمك",
    sitesNone: "لا موقع مرفوع أو منزّل أو مخفي. تجد ذلك في قائمة كل نتيجة.", addSite: "أضف موقعاً", add: "أضف", reset: "انسَ الكل", forgotten: "عادت كل المواقع كما هي", remove: "أزل", noSite: "اكتب موقعاً مثل example.org.",
    weight: { "-3": "مخفي", "-2": "أدنى بكثير", "-1": "أدنى", "0": "كما يأتي", "1": "أعلى", "2": "أعلى بكثير" },
    lensesAbout: "العدسة قائمة قواعد عن المواقع والعناوين. تغيّر ترتيب ما عُثر عليه ولا تعثر على جديد.", make: "عدسة جديدة", file: "من ملف", address: "من عنوان", fetch: "اجلبها", addressHint: "عنوان https لملف goggle أو نص", follow: "اعرضها في كل بحث", use: "استخدمها الآن", change: "عدّلها", copyChange: "انسخها وعدّلها", save: "احفظها ملفاً", find: "ابحث عن عدسة",
    by: (who, licence) => [who && `من ${who}`, licence].filter(Boolean).join("، "), rules: counted("قاعدة واحدة", "قاعدتان", "# قواعد", "# قاعدة"), removed: (name) => `أزيلت ${name}`, tooBig: "حجم الملف أكبر من 2 ميغابايت، فليس عدسة.",
    text: "القواعد، واحدة في كل سطر", keep: "احتفظ بهذه العدسة", line: (n) => `السطر ${n}`, moves: "أثرها في نتائج هذه الصفحة", same: "لا يتغير شيء في هذه الصفحة.", left: "مستبعدة", now: "الآن", then: "معها", nothingFound: "ابحث عن شيء أولاً لترى هنا ما يتغير.",
    bang: "استخدم اختصارات !", bangAbout: "\u2066!w otters\u2069 يذهب مباشرة إلى بحث ويكيبيديا", findBang: "ابحث عن اختصار أو موقع", name: "الاسم", title: "العنوان", url: "الرابط، و%s مكان الكلمات", keepBang: "احتفظ بالاختصار", ownBang: "اختصار خاص بك", wrongName: "الاسم حروف وأرقام بلا مسافات.", wrongUrl: "يبدأ بـ https:// وفيه %s مكان الكلمات.", noBang: "لا اختصار فيه هذه الكلمات.",
    always: "يعمل دائماً", sees: "يصل إليه", holds: "فيه", needs: "ينقصه", own: "لك", more: "المزيد", cancel: "إلغاء", stopUse: "أوقفها", check: "ابحث عن إصدار أحدث", asLens: "احفظها ملف عدسة",
    kept: (name) => `حُفظت ${name}`, fetched: (name) => `وصلت ${name}`, unchanged: (name) => `لم تتغير ${name}`, was: (n) => `كانت في المرتبة ${n}`, starter: "! name: عدستي\n! description: \n\n",
    forms: [["higher example.org", "ارفع هذا الموقع"], ["lower example.org/blog 3", "أنزل هذا الجزء من الموقع، 3 من 10"], ["never example.org", "استبعد هذا الموقع"], ["/forum/$boost=2", "ارفع العناوين التي فيها هذه الحروف"]],
  },
  makeLens: "اعثر على عدسة أو اصنعها", yourSites: "مواقعك",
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
      // And one kind of digits on the page, the one that prices, addresses and most Arabic websites have.
      locale = new Intl.Locale(tongue, { region: region ?? (tongue === "en" ? "GB" : undefined), numberingSystem: "latn" }).toString();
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
  /** A date a source wrote as `2027-02-25`, in words. Everything else stays as it was. */
  dated = (text: string, weekday = false) => text.replace(/^\d{4}-\d\d-\d\d(?=$| \()/, (day) => {
    const at = Date.parse(day);
    return Number.isNaN(at) ? day : new Intl.DateTimeFormat(this.locale, { ...(weekday && { weekday: "short" }), day: "numeric", month: "short", year: "numeric", timeZone: "UTC" }).format(at);
  });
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

/** The end of a path tells the pages of a site apart, so a long one loses what comes before. */
export function tail(path: string, most = 27) {
  if (path.length <= most) return path;
  const parts = path.split("/");
  let out = parts.pop()!;
  while (parts.length > 1 && out.length + parts.at(-1)!.length + 3 <= most) out = `${parts.pop()}/${out}`;
  return `…/${out}`;
}
export const plain = (words: Found["title"]) => words.map((w) => w.text).join("");
