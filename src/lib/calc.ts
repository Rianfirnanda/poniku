import { locale } from "./i18n.svelte";
// Kalkulator cepat dan pengenal konversi mata uang untuk kotak Tanya.

type Tok = { t: "num"; v: number } | { t: "op"; v: string } | { t: "lp" } | { t: "rp" } | { t: "fn"; v: string };

const OPS: Record<string, { p: number; right?: boolean; f: (a: number, b: number) => number }> = {
  "+": { p: 1, f: (a, b) => a + b },
  "-": { p: 1, f: (a, b) => a - b },
  "*": { p: 2, f: (a, b) => a * b },
  "/": { p: 2, f: (a, b) => a / b },
  "^": { p: 4, right: true, f: (a, b) => Math.pow(a, b) },
};

/** Baca angka dengan gaya Indonesia (1.000.000,5) maupun gaya Inggris (1,000,000.5 / 3.14). */
export function parseNumber(raw: string): number {
  let s = raw.trim();
  if (!s) return NaN;
  const hasDot = s.includes(".");
  const hasComma = s.includes(",");
  if (hasDot && hasComma) {
    if (s.lastIndexOf(",") > s.lastIndexOf(".")) s = s.replace(/\./g, "").replace(",", ".");
    else s = s.replace(/,/g, "");
  } else if (hasComma) {
    s = /^\d{1,3}(,\d{3})+$/.test(s) ? s.replace(/,/g, "") : s.replace(",", ".");
  } else if (hasDot) {
    if (/^\d{1,3}(\.\d{3}){2,}$/.test(s)) s = s.replace(/\./g, "");
  }
  if (!/^\d*\.?\d+$|^\d+\.$/.test(s)) return NaN;
  return Number(s);
}

function tokenize(src: string): Tok[] | null {
  const s = src
    .toLowerCase()
    .replace(/×/g, "*")
    .replace(/÷/g, "/")
    .replace(/:/g, "/")
    .replace(/\s+x\s+|(?<=\d)x(?=\d)/g, "*")
    .replace(/\*\*/g, "^");
  const out: Tok[] = [];
  let i = 0;
  while (i < s.length) {
    const c = s[i];
    if (c === " ") {
      i++;
      continue;
    }
    const num = /^[\d.,]+/.exec(s.slice(i));
    if (num) {
      const v = parseNumber(num[0]);
      if (Number.isNaN(v)) return null;
      out.push({ t: "num", v });
      i += num[0].length;
      continue;
    }
    const fn = /^(sqrt|akar)/.exec(s.slice(i));
    if (fn) {
      out.push({ t: "fn", v: "sqrt" });
      i += fn[0].length;
      continue;
    }
    if (c === "√") {
      out.push({ t: "fn", v: "sqrt" });
      i++;
      continue;
    }
    if (c === "(") out.push({ t: "lp" });
    else if (c === ")") out.push({ t: "rp" });
    else if (c === "%") {
      out.push({ t: "op", v: "*" });
      out.push({ t: "num", v: 0.01 });
    } else if (c in OPS) out.push({ t: "op", v: c });
    else return null;
    i++;
  }
  return out;
}

/** "12% dari 350000" / "12% of 350000" menjadi "12%*350000". */
function normalizePhrases(src: string) {
  return src.replace(/%\s*(?:dari|of)\b/gi, "%*");
}

export function evaluate(src: string): number | null {
  const toks = tokenize(normalizePhrases(src));
  if (!toks || toks.length === 0) return null;
  const out: number[] = [];
  const stack: (Tok & { unary?: boolean })[] = [];
  let prevValue = false;

  const apply = (op: Tok & { unary?: boolean }) => {
    if (op.t === "fn") {
      const a = out.pop();
      if (a === undefined) throw 0;
      out.push(Math.sqrt(a));
      return;
    }
    if (op.t !== "op") throw 0;
    if (op.unary) {
      const a = out.pop();
      if (a === undefined) throw 0;
      out.push(-a);
      return;
    }
    const b = out.pop();
    const a = out.pop();
    if (a === undefined || b === undefined) throw 0;
    out.push(OPS[op.v].f(a, b));
  };
  const prec = (t: Tok & { unary?: boolean }) => (t.t === "fn" ? 5 : t.t === "op" ? (t.unary ? 3 : OPS[t.v].p) : -1);

  try {
    for (const tok of toks) {
      if (tok.t === "num") {
        out.push(tok.v);
        prevValue = true;
      } else if (tok.t === "fn") {
        stack.push(tok);
        prevValue = false;
      } else if (tok.t === "lp") {
        stack.push(tok);
        prevValue = false;
      } else if (tok.t === "rp") {
        while (stack.length && stack[stack.length - 1].t !== "lp") apply(stack.pop()!);
        if (!stack.length) return null;
        stack.pop();
        if (stack.length && stack[stack.length - 1].t === "fn") apply(stack.pop()!);
        prevValue = true;
      } else {
        const isUnary = !prevValue && (tok.v === "-" || tok.v === "+");
        if (isUnary) {
          if (tok.v === "-") stack.push({ ...tok, unary: true });
          continue;
        }
        const cur = { ...tok };
        while (stack.length) {
          const top = stack[stack.length - 1];
          if (top.t === "lp") break;
          const pt = prec(top);
          const pc = OPS[cur.v].p;
          if (pt > pc || (pt === pc && !OPS[cur.v].right)) apply(stack.pop()!);
          else break;
        }
        stack.push(cur);
        prevValue = false;
      }
    }
    while (stack.length) {
      const t = stack.pop()!;
      if (t.t === "lp") return null;
      apply(t);
    }
  } catch {
    return null;
  }
  if (out.length !== 1 || !Number.isFinite(out[0])) return null;
  return out[0];
}

/** True jika teks tampak seperti soal hitungan (bukan sekadar angka tunggal). */
export function looksLikeMath(src: string) {
  const s = normalizePhrases(src.trim().replace(/=\s*$/, ""));
  if (!s || s.length > 200) return false;
  if (!/^[\d\s.,+\-*/x×÷:^%()√a-z]+$/i.test(s)) return false;
  if (/[a-wyz]/i.test(s.replace(/sqrt|akar/gi, ""))) return false;
  return /\d/.test(s) && /[+\-*/x×÷:^%√]|sqrt|akar/i.test(s.replace(/^-/, ""));
}

export function formatNumber(n: number, maxFrac = 10) {
  const abs = Math.abs(n);
  if (abs !== 0 && (abs >= 1e15 || abs < 1e-6)) return n.toExponential(6).replace(".", ",");
  return new Intl.NumberFormat(locale(), { maximumFractionDigits: maxFrac }).format(n);
}

export interface CurrencyQuery {
  amount: number;
  from: string;
  to: string;
}

const ALIASES: Record<string, string> = {
  rp: "IDR",
  rupiah: "IDR",
  dollar: "USD",
  dolar: "USD",
  $: "USD",
  euro: "EUR",
  yen: "JPY",
  ringgit: "MYR",
  won: "KRW",
  yuan: "CNY",
  riyal: "SAR",
  pound: "GBP",
};

function code(s: string): string | null {
  const k = s.toLowerCase();
  if (ALIASES[k]) return ALIASES[k];
  return /^[a-z]{3}$/i.test(s) ? s.toUpperCase() : null;
}

/** Kenali pola seperti "100 usd to idr", "50eur ke idr =", "rp 1.000.000 to usd". */
export function parseCurrency(src: string): CurrencyQuery | null {
  const s = src.trim().replace(/\s*=\s*$/, "");
  const re =
    /^(?:([a-z$]{1,7})\s*)?([\d.,]+)\s*([a-z$]{1,7})?\s+(?:to|ke|in|dalam|->|=>|jadi)\s+([a-z$]{1,7})$/i;
  const m = re.exec(s);
  if (!m) return null;
  const fromRaw = m[3] ?? m[1];
  if (!fromRaw) return null;
  const from = code(fromRaw);
  const to = code(m[4]);
  const amount = parseNumber(m[2]);
  if (!from || !to || Number.isNaN(amount)) return null;
  return { amount, from, to };
}
