//! گام 4.4/CAS-3 — `vpa`: نمایش اعشاری با دقت دلخواه (سند ۰۵؛ جدول زبان
//! سند ۰۳: گروه `subs vpa double digits`).
//!
//! زیرمجموعهٔ دقیق و صادقانه:
//!   * **گویا/صحیح:** بسط اعشاری *دقیق* (تقسیم طولانی روی BigInt) با
//!     `n` رقم معنی‌دار + گردکردن نیم-بالا در رقم آخر — گویای دوره‌ای
//!     در رقم n قطع و گرد می‌شود.
//!   * **Real (f64):** نمایش با n رقم معنی‌دار از خودِ مقدار double —
//!     دقیق‌تر از این در زیرسیستم ما نیست و *صادقانه* همین است
//!     (ارزیابی سری‌های متعالی با دقت دلخواه خارج از زیرمجموعه؛
//!     COMPATIBILITY مستند).
//!   * **نمادین/تابعی:** خطای صادقانه — هرگز عددِ ساختگی نه
//!     (سند ۰۰ اصل ۵). π/e هنوز در سیستم مقدار نیست.
//!
//! انحراف مستند COMPATIBILITY: متلب `vpa` یک sym برمی‌گرداند؛ ما رشتهٔ
//! Char می‌دهیم (نمایش دقیق، ورودی نمایش/گزارش درس).
//!
//! قالب خروجی: اعشاری ساده تا مرتبهٔ ≤ 100؛ بزرگ‌تر → نماد علمی
//! `d.dddde+ee`. صفر → «0.0». در حملِ گرد (مثل 999.9 با ۳ رقم) تعداد
//! رقم نمایش ممکن است یکی بیشتر شود ولی مقدار همیشه درست است.

use num_bigint::BigInt;
use num_traits::{Signed, Zero};

use crate::sym::{CasError, Sym};

/// سقف ارقام (متلب تا ۳۲۳۰۰؛ ما تا ۲۰۰ — کلاس‌درس کافی است، مستند).
pub const VPA_MAX_DIGITS: usize = 200;

/// نمایش vpa با `digits` رقم معنی‌دار.
pub fn vpa_string(e: &Sym, digits: usize) -> Result<String, CasError> {
    if digits == 0 || digits > VPA_MAX_DIGITS {
        return Err(CasError::Unsupported(
            "vpa: digits must be between 1 and 200.",
        ));
    }
    match e {
        Sym::Integer(i) => render_int_frac(i.clone(), BigInt::from(1), digits),
        Sym::Rational(r) => render_int_frac(r.numer().clone(), r.denom().clone(), digits),
        Sym::Real(v) => {
            if !v.is_finite() {
                return Err(CasError::Unsupported(
                    "vpa: non-finite Real has no decimal expansion.",
                ));
            }
            if *v == 0.0 {
                return Ok("0.0".to_string());
            }
            let mag = v.abs().log10().floor();
            let after = (digits as f64 - 1.0 - mag).clamp(0.0, (digits + 5) as f64) as usize;
            let s = format!("{:.*}", after, v);
            // تعداد رقم معنی‌دار اعلامی حفظ می‌شود؛ ارقام اضافی برش:
            Ok(trim_to_significant(&s, digits))
        }
        other => {
            let _ = other.free_symbols();
            Err(CasError::Unsupported(
                "vpa: the expression still contains free symbols or symbolic functions — substitute numeric values first (π/e constants are not in the value system yet).",
            ))
        }
    }
}

/// حذف ارقام اضافیِ بعد از n رقم معنی‌دار (برای مسیر Real).
fn trim_to_significant(s: &str, digits: usize) -> String {
    let (neg, body) = match s.strip_prefix('-') {
        Some(b) => (true, b),
        None => (false, s),
    };
    let (ip, fp) = match body.split_once('.') {
        Some((a, b)) => (a, b),
        None => return s.to_string(),
    };
    let lead = ip.chars().skip_while(|c| *c == '0').count();
    let sig_avail = if lead > 0 {
        lead + fp.len()
    } else {
        if fp.chars().all(|c| c == '0') {
            return s.to_string();
        }
        let nz = fp.chars().take_while(|c| *c == '0').count();
        fp.len() - nz
    };
    if sig_avail <= digits {
        return s.to_string();
    }
    let keep_fp = if lead > 0 {
        digits.saturating_sub(lead)
    } else {
        let nz = fp.chars().take_while(|c| *c == '0').count();
        nz + (digits - 1)
    };
    let keep_fp = keep_fp.min(fp.len());
    let out = if keep_fp == 0 {
        ip.to_string()
    } else {
        format!("{ip}.{}", &fp[..keep_fp])
    };
    if neg {
        format!("-{out}")
    } else {
        out
    }
}

/// بسط دقیق num/den با `digits` رقم معنی‌دار + گرد نیم-بالا.
fn render_int_frac(num: BigInt, den: BigInt, digits: usize) -> Result<String, CasError> {
    if den.is_zero() {
        return Err(CasError::DivByZero);
    }
    let neg = num.is_negative();
    let n = num.abs();
    if n.is_zero() {
        return Ok("0.0".to_string());
    }
    // مرتبهٔ دهدهی: بزرگ‌ترین e با 10^e ≤ n/den — تخمین از تعداد ارقام
    // و اصلاح دقیق با مقایسهٔ صحیح (بدون تقسیم):
    //   e ≥ 0: n ↔ den·10^e    |    e < 0: n·10^(−e) ↔ den
    let n_digits = n.to_string().len() as i64;
    let d_digits = den.to_string().len() as i64;
    let mut e10 = n_digits - d_digits;
    let ten = |k: i64| -> BigInt {
        if k >= 0 {
            BigInt::from(10).pow(k as u32)
        } else {
            BigInt::from(1)
        }
    };
    let cmp_pow = |e: i64| -> std::cmp::Ordering {
        if e >= 0 {
            n.cmp(&(&den * ten(e)))
        } else {
            (&n * ten(-e)).cmp(&den)
        }
    };
    while cmp_pow(e10 + 1) != std::cmp::Ordering::Less {
        e10 += 1;
    }
    while cmp_pow(e10) == std::cmp::Ordering::Less {
        e10 -= 1;
    }
    // حالا: 10^e10 ≤ n/den < 10^(e10+1)
    // ارقام معنی‌دار: q = round_half_up(n·10^(digits−1−e10) / den)
    let shift = digits as i64 - 1 - e10;
    let (num_s, den_s) = if shift >= 0 {
        (&n * ten(shift), den.clone())
    } else {
        // shift منفی: تقسیم بر 10^(−shift) — با همان گرد نیم-بالا
        (n.clone(), den * ten(-shift))
    };
    let two_den = &den_s * 2;
    let q = (&num_s * 2 + &den_s) / &two_den; // گرد نیم-بالا
    render_scaled_digits(&q, e10 - (digits as i64 - 1), neg)
}

/// q × 10^pt را به متن اعشاری می‌کشد (q بدون علامت؛ علامت جدا اعمال می‌شود).
fn render_scaled_digits(q: &BigInt, pt: i64, neg: bool) -> Result<String, CasError> {
    let ds = q.to_string();
    let body = if pt >= 0 {
        if pt > 100 {
            // نماد علمی برای مرتبه‌های بزرگ (زیرمجموعهٔ مستند):
            // مقدار = q·10^pt با q دارای len رقم → d.ddd·10^(pt+len−1)
            let mant = match ds.chars().next() {
                Some(first) if ds.len() == 1 => format!("{first}.0"),
                Some(first) => format!("{first}.{}", &ds[1..]),
                None => ds.clone(),
            };
            let exp = pt + ds.len() as i64 - 1;
            return Ok(format!("{}{mant}e+{exp}", if neg { "-" } else { "" }));
        }
        format!("{ds}{}", "0".repeat(pt as usize))
    } else {
        let point = ds.len() as i64 + pt;
        if point <= 0 {
            format!("0.{}{}", "0".repeat((-point) as usize), ds)
        } else {
            let p = point as usize;
            format!("{}.{}", &ds[..p], &ds[p..])
        }
    };
    Ok(if neg { format!("-{body}") } else { body })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn v(e: &Sym, n: usize) -> String {
        vpa_string(e, n).expect("vpa")
    }

    #[test]
    fn rational_exact_expansion() {
        assert_eq!(v(&Sym::rat(1, 3).expect("r"), 10), "0.3333333333");
        assert_eq!(v(&Sym::rat(1, 3).expect("r"), 5), "0.33333");
        assert_eq!(v(&Sym::rat(1, 4).expect("r"), 5), "0.25000");
        assert_eq!(v(&Sym::int(1), 10), "1.000000000");
        assert_eq!(v(&Sym::int(0), 4), "0.0");
        // گرد نیم-بالا در رقم آخر: 2/3 با ۳ رقم → 0.667
        assert_eq!(v(&Sym::rat(2, 3).expect("r"), 3), "0.667");
        // منفی
        assert_eq!(v(&Sym::rat(-1, 8).expect("r"), 4), "-0.1250");
        // بزرگ: (10^12 + 1/2) با ۱۳ رقم معنی‌دار
        assert_eq!(
            v(&Sym::rat(2000000000001, 2).expect("r"), 13),
            "1000000000001"
        );
        // کوچک: 1/10^12 → صفرهای پیشرو معنی‌دار نیستند
        assert_eq!(
            v(&Sym::rat(1, 1000000000000i64).expect("r"), 4),
            "0.000000000001000"
        );
        // گرد با حمل: 99999/100000 با ۳ رقم → 1.00 (ارقام نمایش +۱ ولی مقدار درست)
        assert_eq!(v(&Sym::rat(99999, 100000).expect("r"), 3), "1.000");
    }

    #[test]
    fn real_significant_digits() {
        let x = Sym::from_f64(std::f64::consts::SQRT_2);
        assert_eq!(v(&x, 6), "1.41421");
    }

    #[test]
    fn scientific_for_huge_magnitude() {
        // 10^120 با ۳ رقم → نماد علمی
        let big = Sym::Integer(BigInt::from(10).pow(120));
        assert_eq!(v(&big, 3), "1.00e+120");
    }

    #[test]
    fn symbolic_honest_error() {
        let e = Sym::plus(Sym::symbol("x"), Sym::int(1));
        match vpa_string(&e, 10) {
            Err(CasError::Unsupported(m)) => assert!(m.contains("free symbols")),
            other => panic!("باید خطای صادقانه می‌داد: {other:?}"),
        }
        match vpa_string(&Sym::int(1), 0) {
            Err(CasError::Unsupported(m)) => assert!(m.contains("1 and 200")),
            other => panic!("digits=0 باید خطا می‌داد: {other:?}"),
        }
    }
}
