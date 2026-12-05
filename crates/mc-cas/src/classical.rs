//! تسک ۶۰ — مکمل‌های نمادین «کلاسیک» برای اسکریپت تکالیف حسابان ۲:
//!   * جدول انتگرال‌های معینِ بی‌پادمشتقِ صریح (exp(−c·x²)، sqrt(a − b·x²)،
//!     g/(d₀ + d₂·x²)) با خروجی دقیق بر حسب π و **راستی‌آزمایی عددی**؛
//!   * ریشهٔ عددی معادلات فراتر از جدول وارون‌ها (مثل cos(x) == x) با دقت
//!     کامل double و ورفای باقیمانده — هرگز ریشهٔ تأییدنشده؛
//!   * گره‌های رابطه (`==`، `~=`، `<`، …) برای معادلاتِ ساخته‌شده با `==`؛
//!   * تجزیهٔ رشتهٔ عبارت MATLAB (شکل قدیمی `solve('x^2 - 5*x + 6', x)`).
//!
//! π در سیستم مقدار ثابت ندارد؛ مثل solve از نماد `pi` استفاده می‌شود
//! و فقط هنگام ارزیابی عددی (`with_numeric_constants`) به مقدار می‌رود.

use std::sync::Arc;

use num_bigint::BigInt;
use num_rational::BigRational;
use num_traits::{Signed, ToPrimitive, Zero};

use crate::poly::{Poly, RatFun};
use crate::sym::{CasError, Sym};
use crate::verify::eval_at;

/// نام نماد π (قرارداد موجود solve/int).
pub const PI_NAME: &str = "pi";

/// تلورانس نسبی راستی‌آزمایی عددی فرم بسته.
const REL_TOL: f64 = 2e-4;
/// نیم‌پهنای جست‌وجوی ریشهٔ عددی.
const SCAN_RADIUS: f64 = 64.0;
/// تعداد بازهٔ نمونه‌برداری (گام ۱/۳۲).
const SCAN_STEPS: usize = 4096;

fn bad() -> CasError {
    CasError::Unsupported("malformed string expression")
}

/// نماد π.
pub fn pi_sym() -> Sym {
    Sym::symbol(PI_NAME)
}

/// نمادهای ثابت (pi) را با مقدار عددی جای‌گذاری می‌کند — فقط برای ارزیابی
/// عددی؛ نمایش سمبولیک همچنان `pi` می‌ماند.
pub fn with_numeric_constants(e: &Sym) -> Sym {
    e.substitute(PI_NAME, &Sym::Real(std::f64::consts::PI))
}

// ---------------------------------------------------------------------------
// گره‌های رابطه (معادلهٔ `lhs == rhs` و مانند آن)
// ---------------------------------------------------------------------------

fn relation_symbol(name: &str) -> Option<&'static str> {
    match name {
        "eq" | "==" => Some("=="),
        "ne" | "~=" => Some("~="),
        "lt" | "<" => Some("<"),
        "le" | "<=" => Some("<="),
        "gt" | ">" => Some(">"),
        "ge" | ">=" => Some(">="),
        _ => None,
    }
}

/// گرهٔ رابطه — معادلهٔ متلب‌گونهٔ `lhs == rhs` به‌صورت گرهٔ Fn دوآرگومانی.
pub fn relation(name: &str, lhs: Sym, rhs: Sym) -> Sym {
    // نام خام (`==`) یا معیاری (`eq`)؟ هر دو → نام معیاری تا as_relation بشناسد
    let canon = relation_symbol(name).unwrap_or("==");
    Sym::Fn(Arc::from(canon), vec![lhs, rhs])
}

/// اگر گره رابطه باشد → (نماد متلب‌گونه، سمت چپ، سمت راست).
pub fn as_relation(e: &Sym) -> Option<(&'static str, &Sym, &Sym)> {
    if let Sym::Fn(name, args) = e {
        if let [lhs, rhs] = args.as_slice() {
            if let Some(symbol) = relation_symbol(&name[..]) {
                return Some((symbol, lhs, rhs));
            }
        }
    }
    None
}

/// تبدیل معادله به شکل `expr = 0`: رابطهٔ `==` → lhs − rhs؛ گرهٔ نارابطه
/// خودش expr است. نابرابری → Err(نماد رابطه) تا فراخوان خطای صادقانه دهد.
pub fn equation_to_expr(e: &Sym) -> Result<Sym, &'static str> {
    match as_relation(e) {
        Some(("==", lhs, rhs)) => Ok(Sym::minus(lhs.clone(), rhs.clone())),
        Some((other, _, _)) => Err(other),
        None => Ok(e.clone()),
    }
}

// ---------------------------------------------------------------------------
// تجزیهٔ رشتهٔ عبارت MATLAB → Sym
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq)]
enum Tok {
    Num(String),
    Ident(String),
    Op(char),
    Rel(&'static str),
}

fn tokenize(src: &str) -> Result<Vec<Tok>, CasError> {
    let cs: Vec<char> = src.chars().collect();
    let mut toks = Vec::new();
    let mut i = 0usize;
    while i < cs.len() {
        let c = cs[i];
        match c {
            c if c.is_whitespace() => i += 1,
            '0'..='9' | '.' => {
                let start = i;
                while i < cs.len() && (cs[i].is_ascii_digit() || cs[i] == '.') {
                    i += 1;
                }
                // نمای دهدهی (e5 / e-3) فقط وقتی رقم در ادامه باشد — تا exp خورده نشود
                if i < cs.len() && matches!(cs[i], 'e' | 'E') {
                    let mut j = i + 1;
                    if j < cs.len() && matches!(cs[j], '+' | '-') {
                        j += 1;
                    }
                    if j < cs.len() && cs[j].is_ascii_digit() {
                        i = j;
                        while i < cs.len() && cs[i].is_ascii_digit() {
                            i += 1;
                        }
                    }
                }
                toks.push(Tok::Num(cs[start..i].iter().collect()));
            }
            c if c.is_alphabetic() || c == '_' => {
                let start = i;
                while i < cs.len() && (cs[i].is_alphanumeric() || cs[i] == '_') {
                    i += 1;
                }
                toks.push(Tok::Ident(cs[start..i].iter().collect()));
            }
            '+' | '-' | '*' | '/' | '^' | '(' | ')' => {
                toks.push(Tok::Op(c));
                i += 1;
            }
            '=' => {
                if cs.get(i + 1) == Some(&'=') {
                    i += 1;
                }
                toks.push(Tok::Rel("eq"));
                i += 1;
            }
            '~' => {
                if cs.get(i + 1) != Some(&'=') {
                    return Err(CasError::Unsupported(
                        "unexpected '~' in the string expression — only ~= is allowed",
                    ));
                }
                toks.push(Tok::Rel("ne"));
                i += 2;
            }
            '<' => {
                let rel = if cs.get(i + 1) == Some(&'=') {
                    i += 1;
                    "le"
                } else {
                    "lt"
                };
                toks.push(Tok::Rel(rel));
                i += 1;
            }
            '>' => {
                let rel = if cs.get(i + 1) == Some(&'=') {
                    i += 1;
                    "ge"
                } else {
                    "gt"
                };
                toks.push(Tok::Rel(rel));
                i += 1;
            }
            _ => {
                return Err(CasError::Unsupported(
                    "unexpected character in the string expression — supported: numbers, names, + - * / ^ ( ) and == or =",
                ))
            }
        }
    }
    Ok(toks)
}

/// عدد رشته → Sym دقیق: صحیح → Integer، اعشار ساده → گویا (0.5 → 1/2)،
/// نمای دهدهی → Real از f64.
fn number_sym(txt: &str) -> Option<Sym> {
    if let Ok(i) = txt.parse::<BigInt>() {
        return Some(Sym::Integer(i));
    }
    if let Some((ip, fp)) = txt.split_once('.') {
        let digits_ok = |s: &str| !s.is_empty() && s.chars().all(|c| c.is_ascii_digit());
        if digits_ok(ip) && digits_ok(fp) {
            let digits: BigInt = format!("{ip}{fp}").parse().ok()?;
            let den = BigInt::from(10u8).pow(fp.len() as u32);
            return Some(Sym::Rational(BigRational::new(digits, den)));
        }
    }
    txt.parse::<f64>().ok().map(Sym::from_f64)
}

struct P {
    toks: Vec<Tok>,
    pos: usize,
}

impl P {
    fn peek(&self) -> Option<&Tok> {
        self.toks.get(self.pos)
    }

    fn eat_op(&mut self, c: char) -> bool {
        if matches!(self.peek(), Some(Tok::Op(o)) if *o == c) {
            self.pos += 1;
            true
        } else {
            false
        }
    }

    fn primary(&mut self) -> Result<Sym, CasError> {
        let Some(t) = self.peek() else {
            return Err(bad());
        };
        if let Tok::Op('(') = t {
            self.pos += 1;
            let v = self.expr()?;
            return if self.eat_op(')') { Ok(v) } else { Err(bad()) };
        }
        if let Tok::Op('-') = t {
            self.pos += 1;
            return Ok(Sym::negated(self.unary()?));
        }
        if let Tok::Op('+') = t {
            self.pos += 1;
            return self.unary();
        }
        let tok = t.clone();
        self.pos += 1;
        match tok {
            Tok::Num(txt) => number_sym(&txt).ok_or_else(bad),
            Tok::Ident(name) => {
                // تابع جدولی فقط با «(» بلافاصله؛ نام شناخته‌شده → Symbol
                if matches!(self.peek(), Some(Tok::Op('('))) {
                    if !crate::is_symbolic_fn(&name) {
                        return Err(CasError::Unsupported(
                            "unknown function in the string expression — supported: sin cos tan asin acos atan sinh cosh tanh exp log log10 log2 sqrt abs sign",
                        ));
                    }
                    self.pos += 1;
                    let inner = self.expr()?;
                    if !self.eat_op(')') {
                        return Err(bad());
                    }
                    return Sym::fn_of(&name, vec![inner]);
                }
                Ok(Sym::symbol(&name))
            }
            _ => Err(bad()),
        }
    }

    fn unary(&mut self) -> Result<Sym, CasError> {
        if self.eat_op('-') {
            return Ok(Sym::negated(self.unary()?));
        }
        if self.eat_op('+') {
            return self.unary();
        }
        self.power()
    }

    fn power(&mut self) -> Result<Sym, CasError> {
        let base = self.primary()?;
        if self.eat_op('^') {
            // توان راست‌گیر؛ نمای منفیِ پسوندی مجاز است (x^-2)
            let exp = self.unary()?;
            return Sym::pow(base, exp);
        }
        Ok(base)
    }

    fn term(&mut self) -> Result<Sym, CasError> {
        let mut acc = self.unary()?;
        loop {
            if self.eat_op('*') {
                acc = Sym::times(acc, self.unary()?);
            } else if self.eat_op('/') {
                acc = Sym::over(acc, self.unary()?)?;
            } else {
                return Ok(acc);
            }
        }
    }

    fn expr(&mut self) -> Result<Sym, CasError> {
        let mut acc = self.term()?;
        loop {
            if self.eat_op('+') {
                acc = Sym::plus(acc, self.term()?);
            } else if self.eat_op('-') {
                acc = Sym::minus(acc, self.term()?);
            } else {
                return Ok(acc);
            }
        }
    }
}

/// رشتهٔ عبارت MATLAB → Sym: اعداد، نام‌ها، + − * / ^ ( )، توابع جدولی و
/// رابطه‌های `==`/`=` (و ~= < <= > >= به‌صورت گرهٔ رابطه).
pub fn parse_expr_str(src: &str) -> Result<Sym, CasError> {
    let toks = tokenize(src)?;
    if toks.is_empty() {
        return Err(CasError::Unsupported("empty string expression"));
    }
    let mut p = P { toks, pos: 0 };
    let mut acc = p.expr()?;
    while let Some(Tok::Rel(rel)) = p.peek() {
        let rel = *rel;
        p.pos += 1;
        let rhs = p.expr()?;
        acc = relation(rel, acc, rhs);
    }
    if p.pos != p.toks.len() {
        return Err(CasError::Unsupported(
            "unexpected trailing tokens in the string expression",
        ));
    }
    Ok(acc)
}

// ---------------------------------------------------------------------------
// ریشهٔ عددی
// ---------------------------------------------------------------------------

/// دو بخشی تا وقتی وسط با یکی از دو سر برابر شود (دقت کامل double)؛ سپس
/// ورفای |f(r)| — قطب‌ها (تغییر علامت بدون ریشه) رد می‌شوند.
fn bisect<F: Fn(f64) -> Option<f64>>(eval: &F, lo: f64, hi: f64, flo: f64) -> Option<f64> {
    let scale = 1.0 + flo.abs();
    let (mut lo, mut hi, mut flo) = (lo, hi, flo);
    for _ in 0..200 {
        let mid = 0.5 * (lo + hi);
        if mid == lo || mid == hi {
            break;
        }
        let fm = eval(mid)?;
        if fm == 0.0 {
            lo = mid;
            hi = mid;
            break;
        }
        if (flo < 0.0) != (fm < 0.0) {
            hi = mid;
        } else {
            lo = mid;
            flo = fm;
        }
    }
    let r = 0.5 * (lo + hi);
    let fr = eval(r)?;
    (fr.abs() <= 1e-9 * scale).then_some(r)
}

/// ریشه‌های حقیقی `f(x) = 0` به‌صورت عددی — نمونه‌برداری در [−64, 64] با گام
/// ۱/۳۲، دو بخشی تا دقت double و ورفای باقیمانده. ریشهٔ زوج (بدون تغییر
/// علامت) و ریشهٔ بیرون از بازه یافت نمی‌شود → خروجی خالی.
pub fn numeric_roots(f: &Sym, x: &str) -> Result<Vec<f64>, CasError> {
    let g = with_numeric_constants(f);
    let eval = |t: f64| -> Option<f64> { eval_at(&g, x, t).ok().filter(|v| v.is_finite()) };
    let mut roots: Vec<f64> = Vec::new();
    let h = 2.0 * SCAN_RADIUS / SCAN_STEPS as f64;
    let mut prev_t = -SCAN_RADIUS;
    let mut prev = eval(prev_t);
    if prev == Some(0.0) {
        roots.push(prev_t);
    }
    for i in 1..=SCAN_STEPS {
        let t = i as f64 * h - SCAN_RADIUS;
        let cur = eval(t);
        if let (Some(p), Some(c)) = (prev, cur) {
            if c == 0.0 {
                roots.push(t);
            } else if p != 0.0 && (p < 0.0) != (c < 0.0) {
                if let Some(r) = bisect(&eval, prev_t, t, p) {
                    let dup = roots
                        .iter()
                        .any(|q| (*q - r).abs() <= 1e-9 * (1.0 + r.abs()));
                    if !dup {
                        roots.push(r);
                    }
                }
            }
        }
        prev_t = t;
        prev = cur;
    }
    Ok(roots)
}

// ---------------------------------------------------------------------------
// جدول انتگرال‌های معین کلاسیک
// ---------------------------------------------------------------------------

/// مقدار عددی کران (±∞ هم).
fn bound_value(s: &Sym) -> Option<f64> {
    match s {
        Sym::Real(v) => Some(*v),
        _ => s.to_f64().ok(),
    }
}

/// انتگرال عددی ساده (سیمپسون مرکب) برای راستی‌آزمایی فرم بسته — بازهٔ
/// نامتناهی با تبدیل x = c ± t/(1−t) به بازهٔ متناهی می‌آید.
fn numeric_integral(f: &Sym, x: &str, lo: f64, hi: f64) -> Option<f64> {
    const N: usize = 20_000;
    let g = with_numeric_constants(f);
    let ev = |t: f64| -> Option<f64> { eval_at(&g, x, t).ok().filter(|v| v.is_finite()) };
    let simpson = |fun: &dyn Fn(f64) -> Option<f64>, a: f64, b: f64| -> Option<f64> {
        let mut s = fun(a)? + fun(b)?;
        for i in 1..N {
            let t = a + (i as f64 / N as f64) * (b - a);
            let v = fun(t)?;
            s += if i % 2 == 1 { 4.0 * v } else { 2.0 * v };
        }
        Some(s * (b - a) / (3.0 * N as f64))
    };
    if lo.is_finite() && hi.is_finite() {
        return simpson(&ev, lo, hi);
    }
    // x = c + sgn·t/(1−t) ، dx = dt/(1−t)²
    let tail = |c: f64, sgn: f64| -> Option<f64> {
        let t_max = 1.0 - 1e-6;
        simpson(
            &|t: f64| {
                let u = 1.0 - t;
                ev(c + sgn * t / u).map(|v| v / (u * u))
            },
            0.0,
            t_max,
        )
    };
    if lo.is_finite() {
        return tail(lo, 1.0);
    }
    if hi.is_finite() {
        return tail(hi, -1.0);
    }
    Some(tail(0.0, 1.0)? + tail(0.0, -1.0)?)
}

/// شناسهٔ ژنراتور نماد x در Poly.
fn generator_of(x: &str) -> Option<String> {
    RatFun::from_sym(&Sym::symbol(x))
        .ok()?
        .num
        .generators()
        .into_iter()
        .next()
}

/// ضرایب p ≡ c0 + c1·x + c2·x² (دقیق، گویا) — وگرنه None.
fn poly_quad(p: &Poly, xg: &str) -> Option<[BigRational; 3]> {
    let mut c = [
        BigRational::zero(),
        BigRational::zero(),
        BigRational::zero(),
    ];
    for (m, k) in &p.terms {
        let slot = if m.is_empty() {
            0
        } else if m.len() == 1 && m.contains_key(xg) {
            match m.get(xg).copied() {
                Some(1) => 1,
                Some(2) => 2,
                _ => return None,
            }
        } else {
            return None;
        };
        c[slot] += k;
    }
    Some(c)
}

/// u ≡ c0 + c1·x + c2·x² (دقیق، گویا) — وگرنه None.
fn quad_coeffs(u: &Sym, x: &str) -> Option<[BigRational; 3]> {
    let rf = RatFun::from_sym(u).ok()?;
    let d = rf.den.constant_value()?;
    if d.is_zero() {
        return None;
    }
    let c = poly_quad(&rf.num, &generator_of(x)?)?;
    Some(c.map(|v| v / &d))
}

/// √q دقیق: مربع کامل → گویا؛ وگرنه sqrt(q).
fn sqrt_rat(q: &BigRational) -> Sym {
    let (n, d) = (q.numer().abs(), q.denom());
    let (rn, rd) = (n.sqrt(), d.sqrt());
    if &rn * &rn == n && &rd * &rd == *d {
        return Sym::Rational(BigRational::new(rn, rd));
    }
    Sym::Fn(Arc::from("sqrt"), vec![Sym::Rational(q.clone().abs())])
}

/// π به توان ۱/۲ — نمادین (نمایش متلب‌گونه `pi^(1/2)`).
fn sqrt_pi() -> Option<Sym> {
    Sym::pow(pi_sym(), Sym::rat(1, 2).ok()?).ok()
}

/// فرم بستهٔ کلاسیک اگر الگو با بازه بخواند (بدون راستی‌آزمایی).
fn closed_form(f: &Sym, x: &str, lo: f64, hi: f64) -> Option<Sym> {
    let full = lo.is_infinite() && hi.is_infinite();
    let half = lo == 0.0 && hi.is_infinite();
    if let Sym::Fn(name, args) = f {
        if args.len() == 1 && &name[..] == "exp" && (full || half) {
            // exp(c0 − c·x²) : خط کامل √(π/c) ، نیم‌خط √π/(2√c)
            let [c0, c1, c2] = quad_coeffs(&args[0], x)?;
            if !c1.is_zero() || !(c2 < BigRational::zero()) {
                return None;
            }
            let cc = -c2;
            let denom = if full {
                sqrt_rat(&cc)
            } else {
                Sym::times(Sym::int(2), sqrt_rat(&cc))
            };
            let base = Sym::over(sqrt_pi()?, denom).ok()?;
            if c0.is_zero() {
                return Some(base);
            }
            let factor = Sym::fn_of("exp", vec![Sym::Rational(c0)]).ok()?;
            return Some(Sym::times(base, factor));
        }
        if args.len() == 1 && &name[..] == "sqrt" && lo.is_finite() && hi.is_finite() {
            // sqrt(a − b·x²) روی قوس کامل [−r, r] : π·a/(2√b)
            let [c0, c1, c2] = quad_coeffs(&args[0], x)?;
            if !c1.is_zero() || !(c0 > BigRational::zero()) || !(c2 < BigRational::zero()) {
                return None;
            }
            let cc = -c2;
            let r = (c0.clone() / &cc).to_f64()?.sqrt();
            if (lo + r).abs() > 1e-12 * (1.0 + r) || (hi - r).abs() > 1e-12 * (1.0 + r) {
                return None;
            }
            let numer = Sym::times(pi_sym(), Sym::Rational(c0));
            let denom = Sym::times(Sym::int(2), sqrt_rat(&cc));
            return Sym::over(numer, denom).ok();
        }
    }
    if full || half {
        // g/(d0 + d2·x²) با g ثابت : خط کامل g·π/√(d0·d2) ، نیم‌خط نصفِ آن
        let rf = RatFun::from_sym(f).ok()?;
        let n0 = rf.num.constant_value()?;
        if let Some([d0, d1, d2]) = poly_quad(&rf.den, &generator_of(x)?) {
            if !n0.is_zero() && d1.is_zero() && d0 > BigRational::zero() && d2 > BigRational::zero()
            {
                let sd = sqrt_rat(&(d0 * d2));
                let denom = if full {
                    sd
                } else {
                    Sym::times(Sym::int(2), sd)
                };
                let frac = Sym::over(pi_sym(), denom).ok()?;
                return Some(Sym::times(Sym::Rational(n0), frac));
            }
        }
    }
    None
}

/// انتگرال معین کلاسیک با خروجی دقیق بر حسب π — فقط وقتی فرم بسته با انتگرال
/// عددی راستی‌آزمایی شود؛ وگرنه None (فراخوان خطای اصلی را برمی‌گرداند).
pub fn definite_classical(f: &Sym, x: &str, a: &Sym, b: &Sym) -> Option<Sym> {
    let lo = bound_value(a)?;
    let hi = bound_value(b)?;
    if lo.partial_cmp(&hi) != Some(std::cmp::Ordering::Less) {
        return None;
    }
    let cand = closed_form(f, x, lo, hi)?;
    let numeric = numeric_integral(f, x, lo, hi)?;
    let cv = with_numeric_constants(&cand).to_f64().ok()?;
    if numeric.is_finite() && (numeric - cv).abs() <= REL_TOL * (1.0 + cv.abs()) {
        Some(cand)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sym(n: &str) -> Sym {
        Sym::symbol(n)
    }

    fn int(i: i64) -> Sym {
        Sym::int(i)
    }

    fn sq(x: &Sym) -> Sym {
        Sym::pow(x.clone(), int(2)).expect("test pow")
    }

    #[test]
    fn parse_string_forms() {
        let e = parse_expr_str("x^2 - 5*x + 6").expect("t");
        assert_eq!(e.display(), "x^2 - 5*x + 6");
        let eq = parse_expr_str("x^2 - 5*x + 6 == 0").expect("t");
        assert_eq!(as_relation(&eq).map(|(s, _, _)| s), Some("=="));
        let converted = equation_to_expr(&eq).expect("t");
        assert_eq!(converted.display(), "x^2 - 5*x + 6");
        let single = parse_expr_str("cos(x) = x").expect("t");
        assert_eq!(
            equation_to_expr(&single).expect("t").display(),
            "cos(x) - x"
        );
        assert!(parse_expr_str("x + ").is_err());
        assert!(parse_expr_str("foo(x)").is_err());
    }

    #[test]
    fn numeric_root_cos_eq_x() {
        let x = sym("x");
        let e = Sym::minus(Sym::fn_of("cos", vec![x.clone()]).expect("t"), x);
        let roots = numeric_roots(&e, "x").expect("t");
        assert_eq!(roots.len(), 1);
        assert!((roots[0] - 0.739_085_133_215_160_7).abs() < 1e-15);
    }

    #[test]
    fn classical_definite_integrals() {
        let x = sym("x");
        let gauss = Sym::fn_of("exp", vec![Sym::negated(sq(&x))]).expect("t");
        let inf = Sym::Real(f64::INFINITY);
        let i2 = definite_classical(&gauss, "x", &int(0), &inf).expect("t");
        // درخت کانونی: ضریب گویای پیش‌رو (نمایش متلب‌گونه در char مفسر)
        assert_eq!(i2.display(), "1/2*pi^(1/2)");
        let circle = Sym::fn_of("sqrt", vec![Sym::minus(int(1), sq(&x))]).expect("t");
        let i3 = definite_classical(&circle, "x", &int(-1), &int(1)).expect("t");
        assert_eq!(i3.display(), "1/2*pi");
        // نیم‌دایرهٔ راست = π/4 (راستی‌آزمایی عددی همان فرم را می‌پذیرد)
        assert!(definite_classical(&circle, "x", &int(0), &int(1)).is_none());
        // بازهٔ اشتباه هیچ فرم بسته‌ای نمی‌گیرد
        assert!(definite_classical(&gauss, "x", &int(1), &inf).is_none());
    }
}
