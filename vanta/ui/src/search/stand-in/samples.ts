// Made-up examples for building the page without the engine. Every site ends in .example, which can't exist. Not in builds.
import type { Answer } from "../../api/gen/Answer";
import type { Card } from "../../api/gen/Card";
import type { Found } from "../../api/gen/Found";
import type { Results } from "../../api/gen/Results";
import type { Search } from "../../api/gen/Search";
import type { Source } from "../../api/gen/Source";
import { isArabic } from "../words";
import { picture } from "./pictures";

export const NOW = Date.now(), DAY = 86_400_000;
const cut = (text: string) => text.split(/\[|\]/).map((part, i) => ({ text: part, hit: i % 2 === 1 })).filter((w) => w.text);
const shown = (url: string) => {
  const { host, pathname, search } = new URL(url);
  return { before: url.startsWith("http:") ? "http://" : "", host: host.replace(/^www\./, ""), after: pathname === "/" ? search : decodeURIComponent(pathname + search) };
};
const EMPTY = { date: null, language: null, visited: false, moved: false, picture: null, length: null, place: null, offer: null } as const;
type More = Partial<Found>;
const found = (url: string, title: string, snippet: string, source: string, more: More = {}): Found => ({ url, shown: shown(url), title: cut(title), snippet: cut(snippet), sources: source.split(" "), ...EMPTY, ...more });
const shot = (seed: number, width: number, height: number, author = "", licence = "") => ({ small: picture(seed, width, height), full: picture(seed, width, height), width: width * 4, height: height * 4, author, licence });

const source = (id: string, name: string, kinds: Source["kinds"], more: Partial<Source> = {}): Source => ({
  id, name, kinds, own: false, on: true, sees: "The words you search for, and that someone searches. Not who.", credit: "", link: `https://${id}.example/`, needs: null, holds: null, filters: ["language"], ...more,
});
export const SOURCES: Source[] = [
  source("own", "VANTA's index", ["web", "news", "discussions", "images"], { own: true, sees: "Nothing leaves this computer.", holds: "48,210 sample pages from 312 sites, last renewed on 1 January 2027.", filters: ["date", "language", "region", "outlet", "order"], link: "" }),
  source("atlas", "Sample Atlas", ["web", "images"], { credit: "Text from Sample Atlas, CC BY-SA 4.0", filters: ["language", "size", "shape", "colour", "type", "licence"] }),
  source("wire", "Sample Newswire", ["news", "web"], { filters: ["date", "language", "region", "outlet", "order"] }),
  source("reels", "Sample Reels", ["videos"], { filters: ["length", "date", "order"] }),
  source("maps", "Sample Streets", ["maps"], { credit: "© Sample Streets contributors", filters: ["region", "open"] }),
  source("vanta-map", "VANTA's map", ["maps"], { own: true, credit: "© OpenStreetMap contributors", filters: [], link: "https://www.openstreetmap.org/copyright", holds: "A made-up sample city in detail, and nothing else.", sees: "Nothing. It is a file on this computer." }),
  source("forum", "Sample Forums", ["discussions", "web"], { filters: ["date", "order"] }),
  source("offers", "Sample Offers", ["shopping"], { filters: ["price", "shop", "stock", "region"] }),
  source("broad", "A web search service", ["web", "images", "videos", "news"], { on: false, needs: "It needs a key of your own. Nobody has given one yet." }),
];

const WEB_EN: Found[] = [
  found("https://www.kuwait-towers.example/visit", "[Kuwait Towers]: opening hours, tickets and the viewing sphere", "The viewing sphere stands 123 metres above the sea and turns once in half an hour. The [Kuwait Towers] are open daily from 9:00 to 23:00; the last lift goes up at 22:30.", "own atlas", { date: NOW - 3 * DAY, visited: true }),
  found("https://encyclopedia.example/wiki/Kuwait_Towers", "[Kuwait Towers] - Sample Encyclopedia", "The [Kuwait Towers] are a group of three thin towers in [Kuwait] City, standing on a promontory into the Persian Gulf. They were officially opened on 1 March 1979 and hold water, a restaurant and a garden.", "atlas", { date: NOW - 41 * DAY }),
  found("https://architecture.example/archive/1980/a-water-tower-that-became-a-city", "A water tower that became a city's face", "The main [tower] is 187 metres high and carries two spheres covered with 55,000 steel discs in eight shades of blue, green and grey, in the manner of a mosque's tiled dome.", "own"),
  found("https://ar.encyclopedia.example/wiki/أبراج_الكويت", "[أبراج الكويت] - الموسوعة التجريبية", "[أبراج الكويت] هي ثلاثة أبراج تقع على ساحل الخليج العربي في مدينة [الكويت]، افتُتحت عام 1979، ويبلغ ارتفاع البرج الرئيسي 187 متراً.", "atlas", { language: "ar", date: NOW - 12 * DAY }),
  found("http://old-photos.example/gulf/kuwait/1977", "The [towers] under construction, 1977", "Forty-one photographs from a contractor's album: the spheres before their discs, and the sea wall before the road.", "own"),
  found("https://forum.architects.example/t/how-were-the-discs-fixed/88213", "How were the discs on the [Kuwait Towers] fixed?", "Each disc sits on a welded stud and can be changed from a cradle. We replaced about four hundred of them in 2016, the colours are hard to match.", "forum", { date: NOW - 6 * 3_600_000, moved: true }),
  found("https://data.gov-sample.example/datasets/landmarks-of-kuwait-city-with-coordinates-and-heights.csv?version=2026-11&format=long", "Landmarks of [Kuwait] City with coordinates and heights", "Name, year, height in metres, latitude and longitude of 214 buildings and monuments. CSV, renewed every quarter.", "own", { date: NOW - 52 * DAY }),
  found("https://news.sample.example/2026/12/30/kuwait-towers-lights", "[Towers] lit in silver for the new year", "The lights go on at 20:00 on 31 December and the road along the sea is closed to cars from 18:00.", "wire own", { date: NOW - 3 * DAY, picture: shot(3, 160, 107) }),
  found("https://this-is-an-extremely-long-subdomain.of-a-site-nobody-should-trust.kuwaittowers.com.login.attacker.example/a", "kuwait-towers.example: official tickets", "A title that looks like an address stays a title. The site this page is really from stands where no page can write.", "forum"),
  found("https://engineering.example/papers/prestressed-concrete-in-hot-climates.pdf", "Prestressed concrete in hot climates: three Gulf [towers] compared", "Creep and shrinkage were measured for six years. The ring beams of the larger sphere took 8 percent more load than was calculated.", "own", { date: Date.parse("2011-05-02") }),
];
const WEB_AR: Found[] = [
  found("https://www.towers-kw.example/زيارة", "[أبراج الكويت]: ساعات الزيارة والتذاكر", "تفتح [الأبراج] يومياً من ٩ صباحاً حتى ١١ مساءً، ويدور المطعم دورة كاملة كل نصف ساعة على ارتفاع ١٢٣ متراً فوق البحر.", "own atlas", { date: NOW - 2 * DAY, language: "ar" }),
  found("https://ar.encyclopedia.example/wiki/أبراج_الكويت", "[أبراج الكويت] - الموسوعة التجريبية", "ثلاثة [أبراج] تقع على ساحل الخليج العربي في مدينة [الكويت]. افتُتحت رسمياً في الأول من مارس 1979، ويبلغ ارتفاع البرج الرئيسي 187 متراً.", "atlas", { date: NOW - 12 * DAY, language: "ar", visited: true }),
  found("https://encyclopedia.example/wiki/Kuwait_Towers", "[Kuwait Towers] - Sample Encyclopedia", "A group of three thin towers in [Kuwait] City, standing on a promontory into the Persian Gulf, opened in 1979.", "atlas", { date: NOW - 41 * DAY, language: "en" }),
  found("https://news.sample.example/ar/2026/12/30/الأبراج", "إضاءة فضية على [الأبراج] ليلة رأس السنة", "تُضاء [الأبراج] عند الثامنة مساءً، ويُغلق شارع الخليج العربي أمام السيارات من السادسة مساءً.", "wire", { date: NOW - 5 * 3_600_000, picture: shot(6, 160, 107), language: "ar" }),
  found("https://forum.architects.example/t/أقراص-الأبراج/5521", "كيف ثُبّتت الأقراص على كرات [الأبراج]؟ (replacement discs)", "كل قرص مثبت على برغي ملحوم ويمكن تبديله من سلة معلقة. بدّلنا نحو 400 قرص عام 2016 ومطابقة اللون RAL 5012 ليست سهلة.", "forum", { date: NOW - 300 * DAY, language: "ar" }),
  found("https://heritage.example/مباني/القرن-العشرين", "عمارة القرن العشرين في [الكويت]: قائمة موثقة", "قائمة بأكثر من ٩٠ مبنى مع سنة البناء واسم المعماري وصور قديمة من أرشيف البلدية.", "own", { language: "ar" }),
];
const TITLES = ["Sea wall at first light", "The three towers from the north", "Steel discs, close up", "A dhow under the spheres", "Plan of the main tower", "Evening traffic on Gulf Road", "Looking up between the towers", "The garden in the upper sphere", "View from the restaurant", "Fog over the bay", "Scaffolding, 1977", "Night lights"];
const SHAPES: [number, number][] = [[300, 200], [200, 300], [320, 180], [240, 240], [180, 260], [360, 200], [280, 210], [420, 160], [200, 260], [300, 225], [240, 300], [330, 220]];
const images = (n: number, from = 0) => Array.from({ length: n }, (_, k) => {
  const i = k + from, [w, h] = SHAPES[(i * 5) % SHAPES.length]!;
  return found(`https://photos-${(i % 4) + 1}.example/p/${1000 + i}`, TITLES[i % TITLES.length]!, "", i % 3 ? "atlas" : "own", { picture: shot(i, w, h, ["R. Sample", "", "Studio Example", "N. Muster"][i % 4], ["CC BY-SA 4.0", "", "CC BY 4.0", "CC0"][i % 4]) });
});
const videos = (n: number) => Array.from({ length: n }, (_, i) =>
  found(`https://reels.example/watch/${i}`, TITLES[(i * 5) % TITLES.length]!, "A made-up description of a made-up video, long enough to be cut where the line ends.", "reels", { length: [83, 512, 3725, 241, 1290, 46][i % 6]!, date: NOW - (i * 9 + 1) * DAY, picture: shot(i + 2, 320, 180) }));
const NEWS = [
  ["Sample Times", "Towers lit in silver for the new year", 2], ["Gulf Sample", "Road along the sea closed on New Year's Eve", 5], ["Sample Times", "Four hundred discs renewed in two months", 30], ["Coast Herald", "Visitors up by a fifth in December", 52],
  ["Gulf Sample", "A lift that runs on rainwater is planned for the second tower", 100], ["Weekly Example", "How the city got its outline", 400], ["Coast Herald", "Fog delays ferries for a third morning", 9],
] as const;
const news = (n = 7) => NEWS.slice(0, n).map(([outlet, title, hours], i) =>
  found(`https://${outlet.toLowerCase().replace(" ", "-")}.example/${i}/${title.toLowerCase().replace(/\W+/g, "-")}`, title, "The made-up first sentence of a made-up report, as the source gives it. A second one follows, so that there are two lines to read.", i % 2 ? "wire" : "own wire", { date: NOW - hours * 3_600_000, picture: i % 3 === 1 ? null : shot(i + 4, 160, 107) }));
const PLACES: [string, string, string, string, string, number, number][] = [
  ["Kuwait Towers", "Viewing tower", "Arabian Gulf Street, Dasman", "9:00 to 23:00", "+965 0000 0001", 29.3897, 48.0031], ["Sample Coffee, Sharq", "Café", "Ahmad Al Jaber Street, Sharq", "7:00 to 24:00", "+965 0000 0002", 29.3794, 47.9903],
  ["Sample Coffee, Hawally", "Café", "Tunis Street, Hawally", "", "", 29.3329, 48.0286], ["The Example Library", "Library", "Abdullah Al Salem, Block 2", "8:00 to 20:00, closed on Friday", "+965 0000 0003", 29.3526, 47.9868], ["مطعم المثال", "مطعم", "شارع سالم المبارك، السالمية", "12:00 إلى 24:00", "", 29.3391, 48.0712],
];
const places = (n = 5) => PLACES.slice(0, n).map(([name, kind, address, hours, phone, latitude, longitude], i) =>
  found(`https://place-${i}.example/`, name, "", "maps", { place: { latitude, longitude, address, kind, phone, hours } }));
const offers = () => ([["Model tower, brass, 24 cm", "12.500", "KWD", "Sample Souvenirs", 1], ["Model tower, cast iron, 24 cm", "9.750", "KWD", "Example House", 2], ["Three towers, olive wood", "31.00", "USD", "Workshop Sample", 9], ["Poster, 50 × 70 cm", "4.250", "KWD", "Print Example", 0]] as const).map(([title, price, currency, seller, days], i) =>
  found(`https://${seller.toLowerCase().replace(" ", "-")}.example/item/${i}`, title, "In stock, sent within two days. A made-up offer.", "offers", { offer: { price, currency, seller, at: days ? NOW - days * DAY : null }, picture: shot(i * 3, 120, 120) }));

const answer = (kind: string, asked: string, text: string, url = "", title = "", date: number | null = null): Answer => ({ kind, asked, text: cut(text), url, shown: url ? shown(url) : { before: "", host: "", after: "" }, title, source: url ? "atlas" : "own", date });
const HOUR = 3_600_000, hour0 = Math.floor(NOW / HOUR) * HOUR;
export const WEATHER: Card = {
  kind: "weather", title: "Kuwait City", source: "atlas", url: "https://weather.example/kuwait-city", at: NOW - 11 * 60_000, gap: null,
  data: {
    zone: "Asia/Kuwait", now: { temp: 17.4, feels: 16, sky: "clear", wind: 14, humidity: 46 },
    hours: Array.from({ length: 24 }, (_, i) => ({ at: hour0 + i * HOUR, temp: 14 + 6 * Math.sin(((new Date(hour0 + i * HOUR).getUTCHours() + 3 - 9) / 24) * 2 * Math.PI), rain: i > 15 && i < 20 ? 0.35 : 0 })),
    days: [[11, 20, "clear"], [10, 19, "cloudy"], [9, 15, "rain"], [8, 16, "clear"], [10, 18, "clear"], [11, 21, "fog"]].map(([low, high, sky], i) => ({ at: NOW + i * DAY, low, high, sky })),
  },
};
const card = (kind: string, title: string, data: unknown): Card => ({ kind, title, data: data as Card["data"], source: "atlas", url: `https://${kind}.example/`, at: NOW - 4 * 60_000, gap: null });
export const CARDS: Card[] = [
  WEATHER,
  card("sun", "Kuwait City", { zone: "Asia/Kuwait", rise: Date.parse("2027-01-02T03:42:00Z"), set: Date.parse("2027-01-02T14:02:00Z") }),
  card("currency", "Kuwaiti dinar to US dollar", { value: 3.2547, from: "KWD", to: "USD", amount: 1, change: -0.12, span: "30d", past: Array.from({ length: 31 }, (_, i) => [NOW - (30 - i) * DAY, 3.25 + Math.sin(i / 4) * 0.006 + Math.sin(i * 1.7) * 0.0016]) }),
  card("stock", "Sample Holding, SMPL", { value: 184.32, from: "SMPL", to: "USD", amount: 1, change: 1.84, span: "1d", past: Array.from({ length: 40 }, (_, i) => [NOW - (40 - i) * 600_000, 181 + Math.sin(i / 6) * 1.4 + i * 0.08]) }),
  card("definition", "instrument", { word: "instrument", sound: "ˈɪnstrəmənt", senses: [{ part: "noun", text: "a tool for careful or exact work, above all one that measures", example: "the instruments on a ship's bridge" }, { part: "noun", text: "something played to make music", example: "" }, { part: "verb", text: "to fit with devices that measure", example: "" }] }),
  card("translation", "", { from: "en", to: "ar", text: "lighthouse", result: "منارة" }),
  card("sport", "Sample League", { matches: [{ home: "Example United", away: "Sample City", score: "2:1", at: NOW - 2 * HOUR, state: "Full time" }, { home: "Muster Town", away: "Test Rovers", score: "", at: NOW + 20 * HOUR, state: "" }] }),
  card("event", "In Kuwait City", { events: [{ title: "A made-up concert by the sea", at: NOW + 5 * DAY, place: "Example Park", url: "https://events.example/1" }] }),
  card("recipe", "Machboos, a made-up version", { minutes: 75, serves: "4", parts: ["500 g basmati rice", "1 chicken", "2 onions", "2 dried limes", "1 tsp cardamom"] }),
  card("election", "Sample election", { facts: [["Counted", "82 percent"], ["Turnout", "61 percent"]] }),
];

export function found_for(search: Search, all = false): Results {
  const arabic = isArabic(search.text), text = search.text.toLowerCase();
  const items = { web: arabic ? WEB_AR : WEB_EN, images: images(36), videos: videos(9), news: news(), maps: places(), shopping: offers(), discussions: WEB_EN.slice(5, 6).concat(WEB_EN.slice(2, 5)).map((f) => ({ ...f, sources: ["forum"] })) }[search.kind];
  const web = search.kind === "web";
  const sum = /^[\d\s+*/().-]+$/.test(text) && /\d/.test(text);
  return {
    search, spelling: null, corrected: false, items: search.page > 2 ? items.slice(0, 3) : items, more: search.page < 3, done: true, notes: [],
    answers: !web ? [] : sum ? [answer("sum", search.text, String(Function(`return (${text})`)()))] : /how high|ارتفاع/.test(text) ? [answer("passage", search.text, "The main tower is [187 metres] high and carries two spheres; the larger one holds 4,500 cubic metres of water below and a restaurant above.", "https://encyclopedia.example/wiki/Kuwait_Towers", "Kuwait Towers - Sample Encyclopedia", NOW - 41 * DAY)]
      : /\bmm\b|\bkm\b/.test(text) ? [answer("units", "300 millimetres", "11.811 inches")] : [],
    cards: !web ? [] : all ? CARDS : CARDS.filter((c) => text.includes(c.kind) || (c.kind === "weather" && text.includes("طقس"))),
    about: web && /tower|أبراج/.test(text) ? {
      title: arabic ? "أبراج الكويت" : "Kuwait Towers", short: arabic ? "معلم في مدينة الكويت" : "landmark in Kuwait City", text: arabic ? "ثلاثة أبراج على ساحل الخليج العربي، افتُتحت عام 1979، وفيها مطعم وشرفة مشاهدة وخزانا ماء." : "Three towers on a promontory into the Persian Gulf, opened in 1979. Two hold water; the third lights the other two.",
      picture: shot(9, 336, 210, "R. Sample", "CC BY-SA 4.0"), facts: arabic ? [["الارتفاع", "187 م"], ["الافتتاح", "1 مارس 1979"], ["المعماري", "Sune Sample"], ["العنوان", "شارع الخليج العربي، دسمان"]] : [["Height", "187 m"], ["Opened", "1 March 1979"], ["Architect", "Sune Sample"], ["Address", "Arabian Gulf Street, Dasman"]],
      website: "https://www.kuwait-towers.example/", place: places(1)[0]!.place, url: "https://encyclopedia.example/wiki/Kuwait_Towers", source: "atlas",
    } : null,
    groups: web && /tower|أبراج/.test(text) ? [{ kind: "images", after: 2, items: images(8, 3) }, { kind: "news", after: 6, items: news(4) }, { kind: "videos", after: 8, items: videos(3) }, { kind: "maps", after: 10, items: places(3) }] : [],
    questions: !web || sum ? [] : (arabic ? [["كم يبلغ ارتفاع أبراج الكويت؟", "يبلغ ارتفاع البرج الرئيسي [187 متراً]، والثاني 147 متراً."], ["متى افتُتحت الأبراج؟", "افتُتحت رسمياً في [1 مارس 1979]."]] : [["How high are the Kuwait Towers?", "The main tower is [187 metres] high, the second 147 metres, the third 113 metres."], ["Can one eat in the towers?", "Yes. A restaurant in the upper half of the larger sphere [turns once in thirty minutes]."], ["What are the discs made of?", "Enamelled steel, in eight shades of blue, green and grey."]])
      .map(([question, text]) => ({ question: question!, answer: answer("passage", question!, text!, "https://encyclopedia.example/wiki/Kuwait_Towers", "Kuwait Towers - Sample Encyclopedia", NOW - 41 * DAY) })),
    related: !web || sum ? [] : arabic ? ["أبراج الكويت السعر", "مطعم أبراج الكويت", "متحف الكويت الوطني", "شارع الخليج العربي"] : ["kuwait towers restaurant", "kuwait towers ticket price", "liberation tower kuwait", "sune sample architect", "gulf road kuwait", "أبراج الكويت"],
    personal: web && /tower|أبراج/.test(text) ? [{ kind: "tab", title: "Plan for Saturday", url: "https://notes.example/saturday", shown: "notes.example/saturday", icon: null, tab: "t1" }, { kind: "bookmark", title: "Kuwait Towers, tickets", url: "https://www.kuwait-towers.example/tickets", shown: "kuwait-towers.example/tickets", icon: null, tab: null }] : [],
    sources: [{ source: "own", ms: 9, count: items.length, trouble: null }, ...SOURCES.filter((s) => s.on && !s.own && s.id !== "vanta-map" && s.kinds.includes(search.kind)).map((s, i) => ({ source: s.id, ms: 180 + i * 140, count: items.filter((f) => f.sources.includes(s.id)).length, trouble: null }))],
  };
}
