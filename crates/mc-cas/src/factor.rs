//! گام 4.4/CAS-3 فاز ۴ — `factor` زیرمجموعهٔ مستند سند ۰۵ §۱۱:
//! «فاکتورگیری عدد صحیح/چندجمله‌ای (Zassenhaus — اگر پیچید، یک‌متغیره
//! square-free + جداسازی)». زیرمجموعهٔ انتخابی (صادقانه مستند):
//!
//! * **عدد صحیح:** تقسیم آزمایشی ۲/۳/wheel تا 10^6 + میلر-رابین قطعی
//!   (پایه‌های ۱۲گانه تا 3.3×10^24) — |n| > 10^30 یا مرکبِ باقی‌ماندهٔ
//!   بی‌جواب → خطای صادقانه. علامت جدا استخراج می‌شود.
//! * **چندجمله‌ای یک‌متغیره:** نرمال‌سازی گویا→صحیح اولیه (lcm مخرج‌ها) +
//!   content + تجزیهٔ چندشکلی: بخش square-free `f/gcd(f,f')` (در صفرِ
//!   مشخصه‌ایِ کران‌دار دقیقاً ضربِ فاکتورهای متمایز است — اثبات کلاسیک)
//!   → جداسازی ریشه‌های گویا (قضیهٔ ریشهٔ گویا + ارزش‌گذاری دقیق) با
//!   شمارش ضرایب تقسیم دقیق → باقی‌ماندهٔ square-free بی‌ریشهٔ گویا
//!   دست‌نخورده می‌ماند (مستند: «اثبات تجزیه‌ناپذیری خارج از زیرمجموعه»)
//!   → تکرار روی f باقی برای ضرایب ≥ 2. شکل مخلوطِ نادر (ضرایب ≥ 2 با
//!   فاکتورهای بی‌ریشهٔ گویا و چندگام‌های متفاوت) → خطای صادقانه.
//! * **چندمتغیره / گویای دارای مخرج چندجمله‌ای / غیرچندجمله‌ای:** خطای
//!   صادقانه — هرگز تجزیهٔ ناقصِ نمایش‌داده‌شده نه (سند ۰۰ اصل ۵).

use num_bigint::BigInt;
use num_rational::BigRational;
use num_traits::{One, Signed, Zero};
use std::collections::BTreeMap;

use crate::poly::{pdiv_exact, poly_gcd, poly_to_sym, Poly, RatFun};
use crate::sym::{CasError, Sym};

/// تجزیهٔ عدد صحیح: فهرست (عدد اول، توان) — مرتب صعودی.
pub fn factor_int(n: &BigInt) -> Result<Vec<(BigInt, u32)>, CasError> {
    if n.is_zero() {
        return Ok(Vec::new()); // 0 تجزیه ندارد — فراخوان خودش نگه می‌دارد
    }
    let mut r = n.abs();
    let mut out: Vec<(BigInt, u32)> = Vec::new();
    let push = |p: BigInt, k: u32, out: &mut Vec<(BigInt, u32)>| {
        if k > 0 {
            out.push((p, k));
        }
    };
    let trial: [i64; 2] = [2, 3];
    for d in trial {
        let mut k = 0u32;
        while (&r % d).is_zero() {
            r /= d;
            k += 1;
        }
        push(BigInt::from(d), k, &mut out);
    }
    // wheel 6k±1 تا 10^6
    let bound = BigInt::from(1_000_000u64);
    let mut d: i64 = 5i64;
    loop {
        let db = BigInt::from(d);
        if &db * &db > r || db > bound {
            break;
        }
        for cand in [d, d + 2i64] {
            let cb = BigInt::from(cand);
            let mut k = 0u32;
            while (&r % &cb).is_zero() {
                r /= &cb;
                k += 1;
            }
            push(cb, k, &mut out);
        }
        d += 6;
    }
    if !r.is_one() {
        // باقی‌مانده: اول و احتمالاً بزرگ‌تر از 10^6
        if is_prime_mr(&r) {
            push(r, 1, &mut out);
        } else {
            return Err(CasError::Unsupported(
                "factor: the integer has a composite residual beyond the trial-division + deterministic-Miller-Rabin subset.",
            ));
        }
    }
    out.sort();
    Ok(out)
}

/// میلر-رابین قطعی برای n < 3.3×10^24 (پایه‌های شناخته‌شده).
fn is_prime_mr(n: &BigInt) -> bool {
    if *n < BigInt::from(2u64) {
        return false;
    }
    let small: [u64; 12] = [2, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37];
    let ns = n.clone();
    for &p in &small {
        let pb = BigInt::from(p);
        if ns == pb {
            return true;
        }
        if (&ns % &pb).is_zero() {
            return false;
        }
    }
    // n−1 = 2^r · d
    let one = BigInt::from(1u64);
    let two = BigInt::from(2u64);
    let mut d = (&ns - &one).clone();
    let mut r = 0u32;
    while (&d % &two).is_zero() {
        d /= &two;
        r += 1;
    }
    'witness: for &a in &small {
        let mut x = BigInt::from(a).modpow(&d, &ns);
        if x.is_one() || x == &ns - &one {
            continue 'witness;
        }
        for _ in 0..r.saturating_sub(1) {
            x = x.modpow(&two, &ns);
            if x == &ns - &one {
                continue 'witness;
            }
            if x.is_one() {
                return false;
            }
        }
        return false;
    }
    true
}

/// فهرست مسطح اعداد اول با مضرب (پاریت متلب: factor(n) بردار می‌دهد؛
/// فرم ضربی سمبولیک در ما fold می‌شود — مستند).
pub fn factor_int_list(n: &BigInt) -> Result<Vec<BigInt>, CasError> {
    let mut out = Vec::new();
    if n.is_zero() {
        return Err(CasError::Unsupported(
            "factor: zero has no prime factorization.",
        ));
    }
    if n.is_negative() {
        out.push(BigInt::from(-1i64)); // علامت به‌صورت صریح در فهرست
    }
    for (p, k) in factor_int(n)? {
        for _ in 0..k {
            out.push(p.clone());
        }
    }
    Ok(out)
}

/// حذف مدخل‌های توان صفر از مونومیل‌ها (خروجی برخی مسیرهای pdiv_exact
/// `x^0` را به‌جای Mon خالی نگه می‌دارد و is_constant را می‌شکند).
fn normalize(p: &Poly) -> Poly {
    let mut out = Poly::zero();
    for (m, c) in &p.terms {
        let mm: BTreeMap<String, i64> = m
            .iter()
            .filter(|(_, e)| **e != 0)
            .map(|(g, e)| (g.clone(), *e))
            .collect();
        out = out.add(&Poly {
            terms: BTreeMap::from([(mm, c.clone())]),
        });
    }
    out
}

/// نسخهٔ i64 برای لایهٔ builtin (اعداد کلاس‌درس؛ بدون وابستگی جدید).
pub fn factor_int_list_i64(n: i64) -> Result<Vec<i64>, CasError> {
    factor_int_list(&BigInt::from(n))?
        .into_iter()
        .map(|p| {
            p.to_string()
                .parse::<i64>()
                .map_err(|_| CasError::Unsupported("factor: prime factor beyond i64 range."))
        })
        .collect()
}

/// ارزیابی دقیق چندجمله‌ای یک‌متغیره در نقطهٔ گویا (تکرارِ توان با mul).
fn eval_rat(p: &Poly, gen: &str, r: &BigRational) -> BigRational {
    let vk = gen.to_string();
    let mut acc = BigRational::zero();
    for (m, c) in &p.terms {
        let k = m.get(&vk).copied().unwrap_or(0);
        let mut term = BigRational::one();
        for _ in 0..k.max(0) {
            term = &term * r;
        }
        acc += c * term;
    }
    acc
}

/// مشتق چندجمله‌ای یک‌متغیره روی ژنراتور gen.
fn poly_deriv(p: &Poly, gen: &str) -> Poly {
    let vk = gen.to_string();
    let mut out = Poly::zero();
    for (m, c) in &p.terms {
        let k = m.get(&vk).copied().unwrap_or(0);
        if k >= 1 {
            let mut mm = m.clone();
            if k == 1 {
                mm.remove(&vk);
            } else {
                mm.insert(vk.clone(), k - 1);
            }
            let coef = c * BigRational::from_integer(BigInt::from(k));
            let piece = Poly {
                terms: BTreeMap::from([(mm, coef)]),
            };
            out = out.add(&piece);
        }
    }
    out
}

/// همهٔ مقسوم‌علیهحدهای مثبت |n| (تقسیم آزمایشی — ورودی‌های کلاس‌درس).
fn divisors(n: &BigInt) -> Vec<BigInt> {
    let mut v = Vec::new();
    let abs = n.abs();
    if abs.is_zero() {
        return v;
    }
    let mut d = BigInt::from(1u64);
    while &d * &d <= abs {
        if (&abs % &d).is_zero() {
            v.push(d.clone());
            let other = &abs / &d;
            if other != d {
                v.push(other);
            }
        }
        d += &BigInt::from(1u64);
    }
    v.sort();
    v
}

/// ضرایب صحیح یک Poly یک‌متغیره (بر حسب درجه؛ کسری نباید باشد).
fn int_coeffs(p: &Poly, gen: &str) -> Result<Vec<BigInt>, CasError> {
    let vk = gen.to_string();
    // پیمایش terms با کرانِ توان
    let mut by_deg: BTreeMap<i64, BigInt> = BTreeMap::new();
    for (m, c) in &p.terms {
        let k = m.get(&vk).copied().unwrap_or(0);
        if !c.denom().is_one() {
            return Err(CasError::Unsupported(
                "factor: expected integer coefficients after normalization.",
            ));
        }
        if k < 0 {
            return Err(CasError::Unsupported(
                "factor: negative powers are not polynomial.",
            ));
        }
        let cur = by_deg.entry(k).or_insert_with(BigInt::zero);
        *cur += c.numer();
    }
    let deg = by_deg.keys().copied().max().unwrap_or(0);
    let mut v = Vec::with_capacity(deg as usize + 1);
    for k in 0..=deg {
        v.push(by_deg.get(&k).cloned().unwrap_or_else(BigInt::zero));
    }
    Ok(v)
}

/// نقطهٔ ورود تجزیه — خروجی فرم ضربی Sym.
pub fn factor(e: &Sym) -> Result<Sym, CasError> {
    match e {
        Sym::Integer(n) => factor_integer(n),
        Sym::Rational(r) => {
            // num/den — هر دو صحیح
            let nums = factor_int(r.numer())?;
            let dens = factor_int(r.denom())?;
            let acc = sym_from_int_factors(&nums, 1)?;
            let den_sym = sym_from_int_factors(&dens, 1)?;
            Sym::over(acc, den_sym)
        }
        Sym::Real(_) => Err(CasError::Unsupported(
            "factor: exact factorization needs an exact value — wrap it with sym().",
        )),
        _ => factor_poly_expr(e),
    }
}

/// ضرب Sym از فهرست (اول، توان) با علامت اختیاری.
fn sym_from_int_factors(f: &[(BigInt, u32)], sign: i64) -> Result<Sym, CasError> {
    let mut acc = Sym::int(sign);
    for (p, k) in f {
        let base = Sym::Integer(p.clone());
        let term = if *k == 1 {
            base
        } else {
            Sym::pow(base, Sym::int(*k as i64))?
        };
        acc = Sym::times(acc, term);
    }
    Ok(acc)
}

fn factor_integer(n: &BigInt) -> Result<Sym, CasError> {
    if n.is_zero() {
        return Ok(Sym::int(0));
    }
    if n.abs() > BigInt::from(10).pow(30) {
        return Err(CasError::Unsupported(
            "factor: integers beyond 10^30 are outside the integer factorization subset.",
        ));
    }
    let sign = if n.is_negative() { -1 } else { 1 };
    let f = factor_int(n)?;
    if f.is_empty() {
        return Ok(Sym::int(sign)); // ±1
    }
    sym_from_int_factors(&f, sign)
}

/// مسیر چندجمله‌ای — e باید یک‌متغیرهٔ چندجمله‌ای باشد.
fn factor_poly_expr(e: &Sym) -> Result<Sym, CasError> {
    let rf = RatFun::from_sym(e)?;
    if !rf.den.is_constant() {
        return Err(CasError::Unsupported(
            "factor: rational-function factorization is outside the v1 subset.",
        ));
    }
    let p = rf.num;
    let gens = p.generators();
    if gens.len() > 1 {
        return Err(CasError::Unsupported(
            "factor: multivariate polynomials are outside the v1 factor subset.",
        ));
    }
    let gen = gens.into_iter().next().ok_or(CasError::Unsupported(
        "factor: the expression has no polynomial variable.",
    ))?;
    let deg = p.degree_in(&gen);
    if deg <= 0 {
        // ثابت — مسیر عددی
        let c = p
            .constant_value()
            .ok_or(CasError::Unsupported("factor: non-constant constant?"))?;
        let r = BigRational::new(c.numer().clone(), c.denom().clone());
        return Sym::over(factor_integer(r.numer())?, factor_integer(r.denom())?);
    }
    factor_poly(&p, &gen)
}

/// هستهٔ تجزیهٔ چندجمله‌ای یک‌متغیره.
fn factor_poly(p: &Poly, gen: &str) -> Result<Sym, CasError> {
    // ۱) نرمال‌سازی گویا → صحیح اولیه: scale = lcm مخرج‌ها
    let mut dens: BigInt = BigInt::one();
    for c in p.terms.values() {
        let d = c.denom();
        let g = gcd_big(&dens, d);
        dens = &dens / &g * d;
    }
    let mut scaled = Poly::zero();
    for (m, c) in &p.terms {
        let coef = c * BigRational::from_integer(dens.clone());
        scaled = scaled.add(&Poly {
            terms: BTreeMap::from([(m.clone(), coef)]),
        });
    }
    // ۲) content
    let coeffs = int_coeffs(&scaled, gen)?;
    let mut content = BigInt::zero();
    for c in &coeffs {
        content = gcd_big(&content, &c.abs());
    }
    if content.is_zero() {
        return Err(CasError::Unsupported(
            "factor: zero polynomial has no meaningful factorization.",
        ));
    }
    let mut primitive = Poly::zero();
    for (m, c) in &scaled.terms {
        let coef = c / BigRational::from_integer(content.clone());
        primitive = primitive.add(&Poly {
            terms: BTreeMap::from([(m.clone(), coef)]),
        });
    }

    // ۳) حلقهٔ تجزیه با شمارش ضرایب
    let mut facs: Vec<(Sym, u32, i64)> = Vec::new();
    let mut f = primitive;
    loop {
        if f.degree_in(gen) <= 0 {
            break;
        }
        let df = normalize(&poly_deriv(&f, gen));
        let g = poly_gcd(&f, &df)?;
        // بخش square-free: s = f/g (ضرب فاکتورهای متمایز، هر یک بار)
        let s = if g.degree_in(gen) == 0 && g.is_constant() {
            f.clone()
        } else {
            pdiv_exact(&f, &g)?
        };
        let mut found = false;
        // جداسازی ریشه‌های گویا از s
        let sc = int_coeffs(&s, gen)?;
        let lc = sc
            .iter()
            .rev()
            .find(|c| !c.is_zero())
            .cloned()
            .unwrap_or_else(BigInt::zero);
        let a0 = sc.first().cloned().unwrap_or_else(BigInt::zero);
        let mut cand: Vec<BigRational> = Vec::new();
        if a0.is_zero() {
            cand.push(BigRational::zero());
        } else {
            for pd in divisors(&a0) {
                for qd in divisors(&lc) {
                    for sign in [1i64, -1] {
                        cand.push(BigRational::new(sign * pd.clone(), qd.clone()));
                    }
                }
            }
        }
        // s تغییر می‌کند پس کاندیدها را روی نسخهٔ جاری می‌سنجیم
        let mut s_cur = s;
        for r in cand {
            if s_cur.degree_in(gen) <= 0 {
                break;
            }
            if eval_rat(&s_cur, gen, &r).is_zero() {
                // لین صحیح اولیه: برای ریشهٔ گویا p/q → (q·x − p)
                let (rp, rq) = (r.numer().clone(), r.denom().clone());
                let lin = Poly::zero()
                    .add(&Poly {
                        terms: BTreeMap::from([(
                            BTreeMap::from([(gen.to_string(), 1i64)]),
                            BigRational::from_integer(rq.clone()),
                        )]),
                    })
                    .add(&Poly::constant(-BigRational::from_integer(rp.clone())));
                // مضرب این فاکتور در f جاری
                let mut m = 0u32;
                let mut tmp = f.clone();
                while let Ok(q) = pdiv_exact(&tmp, &lin) {
                    tmp = q;
                    m += 1;
                    if m > 64 {
                        break;
                    }
                }
                if m == 0 {
                    continue; // ریشهٔ s ولی نه در f؟ نمی‌افتد — گارد صادقانه
                }
                f = normalize(&pdiv_exact(&f, &lin)?);
                // f را m−1 بار دیگر بر همان خطی تقسیم می‌کنیم
                for _ in 1..m {
                    f = normalize(&pdiv_exact(&f, &lin)?);
                }
                facs.push((poly_to_sym(&lin)?, m, 1));
                // s را یک بار بر خطی تقسیم می‌کنیم (ساختار square-free)
                s_cur = normalize(&pdiv_exact(&s_cur, &lin)?);
                found = true;
            }
        }
        if f.degree_in(gen) <= 0 {
            break;
        }
        if !found {
            // هیچ ریشهٔ گویایی باقی نیست؛ f فقط فاکتورهای deg ≥ 2 دارد
            let df2 = poly_deriv(&f, gen);
            let g2 = poly_gcd(&f, &df2)?;
            let sf_part = if g2.is_constant() && g2.degree_in(gen) == 0 {
                f.clone()
            } else {
                pdiv_exact(&f, &g2)?
            };
            // تلاش برای مضرب یکسان: f = sf_part^n × const
            let mut n = 1u32;
            let mut tmp = f.clone();
            while let Ok(q) = pdiv_exact(&tmp, &sf_part) {
                tmp = normalize(&q);
                if tmp.degree_in(gen) <= 0 {
                    break; // ثابت — باقی‌ماندهٔ نهایی ذخیره شد
                }
                n += 1;
                if n > 64 {
                    break;
                }
            }
            // tmp باید ثابت دربیاید تا تقسیم دقیق کامل باشد
            let rest_ok = tmp.is_constant();
            if !rest_ok {
                return Err(CasError::Unsupported(
                    "factor: mixed multiplicities of non-rational-root factors are outside the v1 square-free subset.",
                ));
            }
            // مضمون: f = sf_part^n × const — const را به content می‌سپاریم
            let tmp_is_one = tmp.is_constant()
                && tmp
                    .constant_value()
                    .is_some_and(|v| v.denom().is_one() && v.numer().is_one());
            if !tmp_is_one && !tmp.is_zero() {
                let cval = tmp.constant_value().ok_or(CasError::Unsupported(
                    "factor: non-rational residual constant.",
                ))?;
                if !cval.is_integer() {
                    return Err(CasError::Unsupported(
                        "factor: non-integer residual constant — outside the v1 subset.",
                    ));
                }
                let ci = cval.numer();
                let fi = factor_int(ci)?;
                if !fi.is_empty() {
                    facs.push((sym_from_int_factors(&fi, 1)?, 1, 0));
                }
            }
            let sf_deg = sf_part.degree_in(gen);
            facs.push((poly_to_sym(&sf_part)?, n, sf_deg));
            break;
        }
    }

    // ۴) مونتاژ خروجی: (content/dens) × ∏ fac^m — تقسیم مستقیم بر
    // لین‌های صحیح اولیه (q·x−p) نیاز به تصحیح مقیاس ندارد
    let scale = BigRational::new(content, dens);
    let scale_sym = if scale.denom().is_one() {
        factor_integer(scale.numer())?
    } else {
        Sym::over(
            factor_integer(scale.numer())?,
            factor_integer(scale.denom())?,
        )?
    };
    let mut acc = scale_sym;
    // مرتب‌سازی برای نمایش پایدار: درجهٔ صعودی
    facs.sort_by_key(|(_, _, d)| *d);
    for (sym, m, _) in facs {
        let term = if m == 1 {
            sym
        } else {
            Sym::pow(sym, Sym::int(m as i64))?
        };
        acc = Sym::times(acc, term);
    }
    Ok(acc)
}

fn gcd_big(a: &BigInt, b: &BigInt) -> BigInt {
    let mut x = a.abs();
    let mut y = b.abs();
    while !y.is_zero() {
        let t = &x % &y;
        x = y;
        y = t;
    }
    x
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testkit::{add, int, neg, pow, sym, times};

    fn disp(e: &Sym) -> String {
        crate::sym_display(e)
    }

    fn x() -> Sym {
        sym("x")
    }

    #[test]
    fn integer_prime_lists() {
        let l = factor_int_list(&BigInt::from(360)).expect("360");
        assert_eq!(
            l.iter().map(|p| p.to_string()).collect::<Vec<_>>(),
            vec!["2", "2", "2", "3", "3", "5"]
        );
        let l = factor_int_list(&BigInt::from(-60)).expect("-60");
        assert_eq!(
            l.iter().map(|p| p.to_string()).collect::<Vec<_>>(),
            vec!["-1", "2", "2", "3", "5"]
        );
        let l = factor_int_list(&BigInt::from(15485863u64)).expect("1e6th prime");
        assert_eq!(l.len(), 1);
        assert_eq!(l[0].to_string(), "15485863");
        let l = factor_int_list(&BigInt::from(2).pow(61)).expect("2^61");
        assert_eq!(l.len(), 61);
        assert!(l.iter().all(|p| p.to_string() == "2"));
        assert!(factor_int_list(&BigInt::from(1)).expect("1").is_empty());
        match factor_int_list(&BigInt::from(0)) {
            Err(CasError::Unsupported(m)) => assert!(m.contains("zero")),
            other => panic!("صفر باید خطای صادقانه می‌داد: {other:?}"),
        }
        // نیم‌مرفق با عامل‌های بزرگ‌تر از مرز تقسیم آزمایشی (10^6):
        // 1000003^2 — 1000003 اول است؛ باقی‌مانده مرکب بزرگ → خطای صادقانه
        match factor_int_list(&BigInt::from(1000003u64).pow(2)) {
            Err(CasError::Unsupported(m)) => assert!(m.contains("composite residual")),
            other => panic!("مرکب بزرگ باید خطا می‌داد: {other:?}"),
        }
        // 10^31 با تقسیم آزمایشی کامل تجزیه می‌شود (2^31 × 5^31)
        let l = factor_int_list(&BigInt::from(10).pow(31)).expect("10^31");
        assert_eq!(l.len(), 62);
    }

    #[test]
    fn polynomial_factor_displays() {
        // x^2 - 5x + 6
        let e = add(&[pow(&x(), &int(2)), neg(&times(&[int(5), x()])), int(6)]);
        assert_eq!(disp(&factor(&e).expect("quad")), "(x - 2)*(x - 3)");
        // x^4 - 1
        let e = add(&[pow(&x(), &int(4)), neg(&int(1))]);
        assert_eq!(
            disp(&factor(&e).expect("quartic")),
            "(x + 1)*(x - 1)*(x^2 + 1)"
        );
        // (x-2)^3 گسترش‌یافته
        let e = add(&[
            pow(&x(), &int(3)),
            neg(&times(&[int(6), pow(&x(), &int(2))])),
            times(&[int(12), x()]),
            neg(&int(8)),
        ]);
        assert_eq!(disp(&factor(&e).expect("cubic")), "(x - 2)^3");
        // content: 6x^2 + 4x (پاریت متلب)
        let e = add(&[times(&[int(6), pow(&x(), &int(2))]), times(&[int(4), x()])]);
        assert_eq!(disp(&factor(&e).expect("content")), "2*x*(3*x + 2)");
        // تجزیه‌ناپذیر در زیرمجموعه: دست‌نخورده
        let e = add(&[pow(&x(), &int(2)), int(1)]);
        assert_eq!(disp(&factor(&e).expect("irred")), "x^2 + 1");
        // مضرب فاکتور بی‌ریشهٔ گویا
        let e = pow(&add(&[pow(&x(), &int(2)), int(1)]), &int(2));
        assert_eq!(disp(&factor(&e).expect("sq")), "(x^2 + 1)^2");
    }

    #[test]
    fn honest_failures() {
        let e = times(&[x(), sym("y")]);
        match factor(&e) {
            Err(CasError::Unsupported(m)) => assert!(m.contains("multivariate")),
            other => panic!("چندمتغیره باید خطا می‌داد: {other:?}"),
        }
        match factor(&Sym::Real(2.5)) {
            Err(CasError::Unsupported(m)) => assert!(m.contains("sym()")),
            other => panic!("Real باید خطا می‌داد: {other:?}"),
        }
    }
}
