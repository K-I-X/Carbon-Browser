// What the address bar works out by itself, as you type: sums ("15% of 80", "sqrt(2)*3"), unit conversions ("5 km in
// miles") and site shortcuts ("!yt cats"). Nothing leaves the computer until you press Enter.

/** The site shortcuts: a letter or two after "!", the site's name and its search address. */
const SITES: Record<string, [name: string, url: string]> = {
  g: ["Google", "https://www.google.com/search?q="], b: ["Bing", "https://www.bing.com/search?q="], d: ["DuckDuckGo", "https://duckduckgo.com/?q="],
  i: ["Google Images", "https://www.google.com/search?udm=2&q="], s: ["Google Scholar", "https://scholar.google.com/scholar?q="], m: ["Google Maps", "https://www.google.com/maps/search/"],
  t: ["Google Translate", "https://translate.google.com/?sl=auto&op=translate&text="], yt: ["YouTube", "https://www.youtube.com/results?search_query="],
  w: ["Wikipedia", "https://en.wikipedia.org/w/index.php?search="], wa: ["Wolfram Alpha", "https://www.wolframalpha.com/input?i="], k: ["Khan Academy", "https://www.khanacademy.org/search?page_search_query="],
  q: ["Quizlet", "https://quizlet.com/search?type=sets&query="], gh: ["GitHub", "https://github.com/search?q="], r: ["Reddit", "https://www.reddit.com/search/?q="],
  a: ["Amazon", "https://www.amazon.com/s?k="], dr: ["Google Drive", "https://drive.google.com/drive/search?q="], gm: ["Gmail", "https://mail.google.com/mail/u/0/#search/"],
}
/** "!yt cats" or "cats !yt": where it goes. */
export function siteSearch(text: string): { name: string; query: string; url: string } | undefined {
  const m = /^!([a-z]{1,2})\s+(\S.*)$/i.exec(text.trim()) ?? /^(\S.*?)\s+!([a-z]{1,2})$/i.exec(text.trim())
  if (!m) return undefined
  const [key, query] = text.trim().startsWith("!") ? [m[1], m[2]] : [m[2], m[1]]
  const site = SITES[key.toLowerCase()]
  return site && { name: site[0], query: query.trim(), url: site[1] + encodeURIComponent(query.trim()) }
}

const FUNCTIONS: Record<string, (n: number) => number> = { sqrt: Math.sqrt, abs: Math.abs, log: Math.log10, ln: Math.log, round: Math.round }
/** A sum's value, or undefined when it isn't one. + - * / ^, brackets, percents ("15% of 80"), sqrt, abs, log, ln, round and pi. */
export function sum(text: string): number | undefined {
  const source = text.toLowerCase().replace(/=\s*$/, "").replace(/(\d),(?=\d{3}(?!\d))/g, "$1").replace(/[×x](?=\s*[\d(.])/g, "*").replace(/÷/g, "/").replace(/−/g, "-").replace(/\bof\b/g, "*").replace(/\*\*/g, "^")
  const tokens = source.match(/\d+(?:\.\d+)?|\.\d+|[a-z]+|[-+*/^%()]|\S/g) ?? []
  let i = 0
  const fail = (): never => { throw new Error("not a sum") }
  const atom = (): number => {
    const t = tokens[i++] ?? fail()
    let n: number
    if (/^[\d.]/.test(t)) n = Number(t)
    else if (t === "pi") n = Math.PI
    else if (t === "(") { n = plus(); if (tokens[i++] !== ")") fail() }
    else if (Object.hasOwn(FUNCTIONS, t) && tokens[i] === "(") { i++; n = FUNCTIONS[t](plus()); if (tokens[i++] !== ")") fail() }
    else return fail()
    if (tokens[i] === "%" && !/^[\d.(]/.test(tokens[i + 1] ?? "")) { i++; n /= 100 }
    return n
  }
  const power = (): number => { const base = atom(); if (tokens[i] !== "^") return base; i++; return base ** sign() }
  const sign = (): number => tokens[i] === "-" ? (i++, -sign()) : tokens[i] === "+" ? (i++, sign()) : power()
  const times = (): number => {
    let n = sign()
    while (["*", "/", "%"].includes(tokens[i])) { const op = tokens[i++], by = sign(); n = op === "*" ? n * by : op === "/" ? n / by : n % by }
    return n
  }
  function plus(): number { let n = times(); while (tokens[i] === "+" || tokens[i] === "-") n = tokens[i++] === "+" ? n + times() : n - times(); return n }
  try { const n = plus(); return i === tokens.length && Number.isFinite(n) ? n : undefined } catch { return undefined }
}

// Each unit: what it measures and how many of that measure's base it is (metres, grams, litres, seconds, bytes, m/s).
const UNITS: [names: string, kind: string, size: number][] = [
  ["mm millimeter millimeters millimetre millimetres", "length", .001], ["cm centimeter centimeters centimetre centimetres", "length", .01], ["m meter meters metre metres", "length", 1], ["km kilometer kilometers kilometre kilometres", "length", 1000],
  ["in inch inches", "length", .0254], ["ft foot feet", "length", .3048], ["yd yard yards", "length", .9144], ["mi mile miles", "length", 1609.344],
  ["mg milligram milligrams", "mass", .001], ["g gram grams", "mass", 1], ["kg kilo kilos kilogram kilograms", "mass", 1000], ["oz ounce ounces", "mass", 28.349523125], ["lb lbs pound pounds", "mass", 453.59237],
  ["ml milliliter milliliters millilitre millilitres", "volume", .001], ["l liter liters litre litres", "volume", 1], ["tsp teaspoon teaspoons", "volume", .00492892159375], ["tbsp tablespoon tablespoons", "volume", .01478676478125], ["cup cups", "volume", .2365882365], ["pt pint pints", "volume", .473176473], ["qt quart quarts", "volume", .946352946], ["gal gallon gallons", "volume", 3.785411784],
  ["s sec secs second seconds", "time", 1], ["min mins minute minutes", "time", 60], ["h hr hrs hour hours", "time", 3600], ["day days", "time", 86400], ["week weeks", "time", 604800],
  ["kb", "data", 1e3], ["mb", "data", 1e6], ["gb", "data", 1e9], ["tb", "data", 1e12], ["kph km/h kmh", "speed", 1 / 3.6], ["mph", "speed", .44704], ["m/s", "speed", 1],
  ["c celsius °c", "heat", 0], ["f fahrenheit °f", "heat", 0], ["k kelvin", "heat", 0],
]
const unit = (name: string) => UNITS.find(u => u[0].split(" ").includes(name.toLowerCase()))
/** "5 km in miles", "100f to c": the value in the other unit, or undefined. */
export function convert(text: string): { value: number; unit: string } | undefined {
  const m = /^(-?[\d,]*\.?\d+)\s*([a-z°/]+)\s+(?:in|to|as|=)\s+([a-z°/]+)\s*\??$/i.exec(text.trim())
  const from = m && unit(m[2]), to = m && unit(m[3])
  if (!m || !from || !to || from === to || from[1] !== to[1]) return undefined
  const n = Number(m[1].replace(/,/g, ""))
  if (from[1] !== "heat") return { value: n * from[2] / to[2], unit: m[3] }
  const [a, b] = [from[0][0], to[0][0]], celsius = a === "f" ? (n - 32) / 1.8 : a === "k" ? n - 273.15 : n
  return { value: b === "f" ? celsius * 1.8 + 32 : b === "k" ? celsius + 273.15 : celsius, unit: "°" + b.toUpperCase() }
}

/** What to show for what's typed, and what copying it gives. Undefined when there's nothing to work out. */
export function answer(text: string): { show: string; copy: string } | undefined {
  const q = text.trim(), show = (n: number) => Number(n.toPrecision(10)).toLocaleString("en-US", { maximumFractionDigits: 10 })
  const changed = convert(q)
  if (changed) return { show: `${show(changed.value)} ${changed.unit}`, copy: String(Number(changed.value.toPrecision(10))) }
  // A plain number, a date (2026-12-29), a phone number or a version isn't a sum.
  if (q.length > 200 || !/\d/.test(q) && !/pi/i.test(q) || !/[-+*/^%×÷x(]|\bof\b/i.test(q) || /^[\d.]+$/.test(q) || /^\+?\d+([-/]\d+){2,}$/.test(q) || /^\d{3}-\d{4}$/.test(q)) return undefined
  const n = sum(q)
  return n === undefined ? undefined : { show: show(n), copy: String(Number(n.toPrecision(10))) }
}
