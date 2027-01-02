// A QR code (ISO/IEC 18004) for an address: bytes only, error correction M, versions 1 to 25. A longer address would make a
// code too fine for a phone to read from a screen.
/** Codewords for correction in each block, and how many blocks, by version. */
const CHECK = [10, 16, 26, 18, 24, 16, 18, 22, 22, 26, 30, 22, 22, 24, 24, 28, 28, 26, 26, 26, 26, 28, 28, 28, 28];
const BLOCKS = [1, 1, 1, 2, 2, 4, 4, 4, 5, 5, 5, 8, 9, 9, 10, 10, 11, 13, 14, 16, 17, 17, 18, 20, 21];

/** Modules that are left for data and correction when the patterns have theirs. */
function room(v: number) {
  const around = Math.floor(v / 7) + 2;
  return (16 * v + 128) * v + 64 - (v > 1 ? (25 * around - 10) * around - 55 : 0) - (v > 6 ? 36 : 0);
}
const words = (v: number) => Math.floor(room(v) / 8) - CHECK[v - 1]! * BLOCKS[v - 1]!;

/** In the field of 256 numbers that the correction reckons in. */
function times(x: number, y: number) {
  let z = 0;
  for (let i = 7; i >= 0; i--) z = (z << 1) ^ ((z >>> 7) * 0x11d) ^ (((y >>> i) & 1) * x);
  return z;
}
function divisor(degree: number) {
  const all: number[] = [...Array<number>(degree - 1).fill(0), 1];
  for (let i = 0, root = 1; i < degree; i++, root = times(root, 2)) for (let j = 0; j < degree; j++) all[j] = times(all[j]!, root) ^ (all[j + 1] ?? 0);
  return all;
}
function check(data: number[], by: number[]) {
  const rest = by.map(() => 0);
  for (const b of data) {
    const f = b ^ rest.shift()!;
    rest.push(0);
    by.forEach((c, i) => (rest[i]! ^= times(c, f)));
  }
  return rest;
}

/** Rows of modules, `true` for a dark one, without the white border a code needs. Null when the text is too long. */
export function qr(text: string): boolean[][] | null {
  const bytes = [...new TextEncoder().encode(text)], size = (v: number) => (v < 10 ? 8 : 16);
  const v = CHECK.findIndex((_, i) => words(i + 1) * 8 >= 4 + size(i + 1) + bytes.length * 8) + 1;
  if (!v) return null;

  // The data: what it is, how long, the bytes, and filling.
  const bits: number[] = [], put = (value: number, length: number) => {
    for (let i = length - 1; i >= 0; i--) bits.push((value >>> i) & 1);
  };
  put(4, 4);
  put(bytes.length, size(v));
  for (const b of bytes) put(b, 8);
  const most = words(v) * 8;
  put(0, Math.min(4, most - bits.length));
  put(0, (8 - (bits.length % 8)) % 8);
  for (let fill = 0xec; bits.length < most; fill ^= 0xfd) put(fill, 8);
  const data = Array.from({ length: words(v) }, (_, i) => bits.slice(i * 8, i * 8 + 8).reduce((n, b) => n * 2 + b, 0));

  // In blocks, each with its correction, and then one codeword of each in turn.
  const many = BLOCKS[v - 1]!, extra = CHECK[v - 1]!, all = Math.floor(room(v) / 8), short = many - (all % many), length = Math.floor(all / many) - extra, by = divisor(extra);
  const blocks = Array.from({ length: many }, (_, i) => data.slice(i * length + Math.max(0, i - short), (i + 1) * length + Math.max(0, i + 1 - short)));
  const checks = blocks.map((b) => check(b, by)), stream: number[] = [];
  for (let i = 0; i <= length; i++) for (const b of blocks) if (i < b.length) stream.push(b[i]!);
  for (let i = 0; i < extra; i++) for (const c of checks) stream.push(c[i]!);

  // The patterns.
  const n = v * 4 + 17, dark = Array.from({ length: n }, () => Array<boolean>(n).fill(false)), fixed = dark.map((row) => [...row]);
  const set = (x: number, y: number, on: boolean) => {
    if (x < 0 || y < 0 || x >= n || y >= n) return;
    dark[y]![x] = on;
    fixed[y]![x] = true;
  };
  for (let i = 0; i < n; i++) set(6, i, i % 2 === 0), set(i, 6, i % 2 === 0);
  for (const [x, y] of [[3, 3], [n - 4, 3], [3, n - 4]] as const) for (let dy = -4; dy <= 4; dy++) for (let dx = -4; dx <= 4; dx++) {
    const far = Math.max(Math.abs(dx), Math.abs(dy));
    set(x + dx, y + dy, far !== 2 && far !== 4);
  }
  if (v > 1) {
    const count = Math.floor(v / 7) + 2, step = Math.floor((v * 8 + count * 3 + 5) / (count * 4 - 4)) * 2, at = [6, ...Array.from({ length: count - 1 }, (_, i) => n - 7 - (count - 2 - i) * step)];
    at.forEach((x, i) => at.forEach((y, j) => {
      // Three of them would lie on the large squares.
      if ((i === 0 && (j === 0 || j === count - 1)) || (i === count - 1 && j === 0)) return;
      for (let dy = -2; dy <= 2; dy++) for (let dx = -2; dx <= 2; dx++) set(x + dx, y + dy, Math.max(Math.abs(dx), Math.abs(dy)) !== 1);
    }));
  }
  if (v > 6) {
    let rest = v;
    for (let i = 0; i < 12; i++) rest = (rest << 1) ^ ((rest >>> 11) * 0x1f25);
    for (let i = 0, whole = (v << 12) | rest; i < 18; i++) {
      const on = !!((whole >>> i) & 1), a = n - 11 + (i % 3), b = Math.floor(i / 3);
      set(a, b, on);
      set(b, a, on);
    }
  }
  /** Which mask was used, written twice. Level M is 0. */
  const format = (mask: number) => {
    let rest = mask;
    for (let i = 0; i < 10; i++) rest = (rest << 1) ^ ((rest >>> 9) * 0x537);
    const whole = ((mask << 10) | rest) ^ 0x5412, bit = (i: number) => !!((whole >>> i) & 1);
    for (let i = 0; i <= 5; i++) set(8, i, bit(i));
    set(8, 7, bit(6)), set(8, 8, bit(7)), set(7, 8, bit(8));
    for (let i = 9; i < 15; i++) set(14 - i, 8, bit(i));
    for (let i = 0; i < 8; i++) set(n - 1 - i, 8, bit(i));
    for (let i = 8; i < 15; i++) set(8, n - 15 + i, bit(i));
    set(8, n - 8, true);
  };
  format(0);

  // The data, in pairs of columns from the right, up and down.
  let i = 0;
  for (let right = n - 1; right > 0; right -= 2) {
    if (right === 6) right = 5;
    for (let k = 0; k < n; k++) for (const x of [right, right - 1]) {
      const y = ((right + 1) & 2) === 0 ? n - 1 - k : k;
      if (!fixed[y]![x] && i < stream.length * 8) (dark[y]![x] = !!((stream[i >>> 3]! >>> (7 - (i & 7))) & 1)), i++;
    }
  }

  const MASKS: ((x: number, y: number) => number)[] = [
    (x, y) => (x + y) % 2, (_, y) => y % 2, (x) => x % 3, (x, y) => (x + y) % 3, (x, y) => (Math.floor(x / 3) + Math.floor(y / 2)) % 2,
    (x, y) => ((x * y) % 2) + ((x * y) % 3), (x, y) => (((x * y) % 2) + ((x * y) % 3)) % 2, (x, y) => (((x + y) % 2) + ((x * y) % 3)) % 2,
  ];
  const wear = (mask: number) => {
    format(mask);
    for (let y = 0; y < n; y++) for (let x = 0; x < n; x++) if (!fixed[y]![x] && MASKS[mask]!(x, y) === 0) dark[y]![x] = !dark[y]![x];
  };
  const costs = MASKS.map((_, mask) => {
    wear(mask);
    const c = cost(dark);
    wear(mask);
    return c;
  });
  wear(costs.indexOf(Math.min(...costs)));
  return dark;
}
/** How hard it is to read: long runs, blocks of one colour, what looks like a corner, and more dark than light. */
function cost(dark: boolean[][]) {
  const n = dark.length;
  let sum = 0, on = 0;
  for (const line of [...dark, ...dark.map((_, x) => dark.map((row) => row[x]!))]) {
    const text = line.map(Number).join("");
    for (const run of text.match(/0{5,}|1{5,}/g) ?? []) sum += run.length - 2;
    for (const corner of ["10111010000", "00001011101"]) for (let at = text.indexOf(corner); at >= 0; at = text.indexOf(corner, at + 1)) sum += 40;
  }
  for (let y = 0; y < n; y++) for (let x = 0; x < n; x++) {
    if (dark[y]![x]) on++;
    if (y && x && dark[y]![x] === dark[y - 1]![x] && dark[y]![x] === dark[y]![x - 1] && dark[y]![x] === dark[y - 1]![x - 1]) sum += 3;
  }
  return sum + Math.floor(Math.abs((on * 20) / (n * n) - 10)) * 10;
}
