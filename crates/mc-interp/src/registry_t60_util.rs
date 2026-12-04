//! ابزارهای مشترک ماژول‌های تسک ۶۰ (`registry_t60_num` / `registry_t60_stats` /
//! `registry_mo`) — خواندن آرگومان‌ها با خطای دوزبانه، بدون panic/unwrap.
//!
//! قراردادها (سند ۰۲ §9، سند ۰۳ §14):
//! - هر builtin آرگومان‌های ارزیابی‌شده می‌گیرد و `McError` دوزبانه برمی‌گرداند؛
//!   موقعیت (خط/ستون) را مسیر فراخوان (`with_pos`) پر می‌کند — اینجا 0,0.
//! - مقدار مختلطِ کاملاً حقیقی مثل double پذیرفته می‌شود (رفتار متلب)؛ مختلطِ
//!   واقعی در توابع حقیقی خطای صادقانه می‌دهد، نه جواب غلط ساکت.

use mc_core::{ids, Matrix, McError, Value};

/// خطای نوع/کاربرد دوزبانه (id: TYPE_ERROR).
pub(crate) fn err(en: impl Into<String>, fa: impl Into<String>) -> McError {
    McError::new(ids::TYPE_ERROR, 0, 0, en, fa)
}

/// خطای «هنوز پشتیبانی نمی‌شود» دوزبانه (id: E9xxx_UNSUPPORTED).
pub(crate) fn unsupported(en: impl Into<String>, fa: impl Into<String>) -> McError {
    McError::new(ids::UNSUPPORTED, 0, 0, en, fa)
}

/// مقدار اسکالر عددی.
pub(crate) fn scalar_val(v: f64) -> Value {
    Value::Double(Matrix::scalar(v))
}

/// مقدار بردار ستونی (n×1) از داده.
pub(crate) fn col_value(v: Vec<f64>) -> Value {
    let n = v.len();
    Value::Double(Matrix::from_columns(n, 1, v))
}

/// مقدار بردار سطری (1×n) از داده.
pub(crate) fn row_value(v: Vec<f64>) -> Value {
    let n = v.len();
    Value::Double(Matrix::from_columns(1, n, v))
}

/// آیا مقدار عددی است (double یا مختلط)؟
pub(crate) fn is_numeric(v: &Value) -> bool {
    matches!(v, Value::Double(_) | Value::Complex(_))
}

/// ماتریس حقیقی از یک مقدار — double، یا مختلطِ کاملاً حقیقی.
pub(crate) fn matrix_of(v: &Value, name: &str) -> Result<Matrix, McError> {
    match v {
        Value::Double(m) => Ok(m.clone()),
        Value::Complex(z) if z.is_all_real() => Ok(z.real_part()),
        Value::Complex(_) => Err(err(
            format!("{name}: complex input is not supported here; use real() first."),
            format!("{name}: ورودی مختلط اینجا پشتیبانی نمی‌شود؛ اول از real() استفاده کنید."),
        )),
        other => Err(err(
            format!(
                "{name}: numeric input expected, got {}.",
                other.class_name()
            ),
            format!(
                "{name}: ورودی عددی لازم است؛ {} دریافت شد.",
                other.class_name()
            ),
        )),
    }
}

/// ماتریس حقیقی از آرگومان `i`.
pub(crate) fn need_matrix(args: &[Value], i: usize, name: &str) -> Result<Matrix, McError> {
    match args.get(i) {
        Some(v) => matrix_of(v, name),
        None => Err(err(
            format!("{name}: argument {} is required.", i + 1),
            format!("{name}: آرگومان {} لازم است.", i + 1),
        )),
    }
}

/// اسکالر عددی از آرگومان `i`.
pub(crate) fn need_scalar(args: &[Value], i: usize, name: &str) -> Result<f64, McError> {
    match args.get(i) {
        Some(Value::Double(m)) if m.is_scalar() => Ok(m.get(0, 0)),
        Some(Value::Complex(z)) if z.is_scalar() && z.is_all_real() => Ok(z.get(0, 0).0),
        Some(_) => Err(err(
            format!("{name}: argument {} must be a numeric scalar.", i + 1),
            format!("{name}: آرگومان {} باید اسکالر عددی باشد.", i + 1),
        )),
        None => Err(err(
            format!("{name}: argument {} is required.", i + 1),
            format!("{name}: آرگومان {} لازم است.", i + 1),
        )),
    }
}

/// اسکالر صحیح از آرگومان `i` (خطا اگر اعشار داشته باشد).
pub(crate) fn need_index(args: &[Value], i: usize, name: &str) -> Result<usize, McError> {
    let k = need_scalar(args, i, name)?;
    if !k.is_finite() || k.fract() != 0.0 || k < 1.0 {
        return Err(err(
            format!("{name}: argument {} must be a positive integer.", i + 1),
            format!("{name}: آرگومان {} باید صحیح مثبت باشد.", i + 1),
        ));
    }
    Ok(k as usize)
}

/// بردار تخت از آرگومان `i` (هر جهتی، به ترتیب ستونی).
pub(crate) fn need_vector(args: &[Value], i: usize, name: &str) -> Result<Vec<f64>, McError> {
    let m = need_matrix(args, i, name)?;
    if m.rows() != 1 && m.cols() != 1 {
        return Err(err(
            format!("{name}: argument {} must be a vector.", i + 1),
            format!("{name}: آرگومان {} باید بردار باشد.", i + 1),
        ));
    }
    Ok((0..m.numel()).map(|k| m.get_linear(k)).collect())
}

/// رشته کاراکتری از آرگومان `i`.
pub(crate) fn need_char(args: &[Value], i: usize, name: &str) -> Result<String, McError> {
    match args.get(i) {
        Some(Value::Char(s)) => Ok(s.clone()),
        Some(_) => Err(err(
            format!("{name}: argument {} must be a char string.", i + 1),
            format!("{name}: آرگومان {} باید رشتهٔ کاراکتری باشد.", i + 1),
        )),
        None => Err(err(
            format!("{name}: argument {} is required.", i + 1),
            format!("{name}: آرگومان {} لازم است.", i + 1),
        )),
    }
}

/// عناصر عددی یک مقدار به ترتیب ستونی (double یا مختلطِ حقیقی) — برای
/// بردارهایی که ورودی‌شان عدد یا رشته نیست.
pub(crate) fn numeric_elements(v: &Value) -> Option<Vec<f64>> {
    match v {
        Value::Double(m) => Some((0..m.numel()).map(|k| m.get_linear(k)).collect()),
        Value::Complex(z) if z.is_all_real() => Some(z.re_column_slice().to_vec()),
        _ => None,
    }
}

/// تابع گامای ناقص پایین‌تر P(a, x) به‌صورت سری (برای x < a + 1) — Numerical
/// Recipes (gser)؛ همهٔ جمله‌ها مثبت‌اند (بدون حذف ارقام).
fn gamma_p_series(a: f64, x: f64) -> f64 {
    let mut ap = a;
    let mut sum = 1.0 / a;
    let mut del = sum;
    for _ in 0..1000 {
        ap += 1.0;
        del *= x / ap;
        sum += del;
        if del.abs() < sum.abs() * 1e-17 {
            break;
        }
    }
    // ln Γ(۱/۲) = ln √π
    sum * (-x + a * x.ln() - 0.5 * std::f64::consts::PI.ln()).exp()
}

/// تابع گامای ناقص بالا Q(a, x) با کسری ادامه‌دار (برای x ≥ a + 1) —
/// الگوریتم Lentz اصلاح‌شده (Numerical Recipes، gcf).
fn gamma_q_contfrac(a: f64, x: f64) -> f64 {
    const FPMIN: f64 = 1e-300;
    let mut b = x + 1.0 - a;
    let mut c = 1.0 / FPMIN;
    let mut d = 1.0 / b;
    let mut h = d;
    for i in 1..1000 {
        let an = -(i as f64) * (i as f64 - a);
        b += 2.0;
        d = an * d + b;
        if d.abs() < FPMIN {
            d = FPMIN;
        }
        c = b + an / c;
        if c.abs() < FPMIN {
            c = FPMIN;
        }
        d = 1.0 / d;
        let del = d * c;
        h *= del;
        if (del - 1.0).abs() < 1e-17 {
            break;
        }
    }
    (-x + a * x.ln() - 0.5 * std::f64::consts::PI.ln()).exp() * h
}

/// تابع خطای گاوسی erf(x) = P(½, x²)·sign(x) — دقت ≈ ۱e-۱۵.
pub(crate) fn erf(x: f64) -> f64 {
    if x.is_nan() {
        return f64::NAN;
    }
    if x.is_infinite() {
        return x.signum();
    }
    let z = x * x;
    let p = if z < 1.5 {
        gamma_p_series(0.5, z)
    } else {
        1.0 - gamma_q_contfrac(0.5, z)
    };
    x.signum() * p
}

/// erfc(x) = Q(½, x²) — پایدار برای x مثبت بزرگ (نه 1 − erf).
pub(crate) fn erfc(x: f64) -> f64 {
    if x.is_nan() {
        return f64::NAN;
    }
    if x.is_infinite() {
        return if x > 0.0 { 0.0 } else { 2.0 };
    }
    let z = x * x;
    if x >= 0.0 {
        if z < 1.5 {
            1.0 - gamma_p_series(0.5, z)
        } else {
            gamma_q_contfrac(0.5, z)
        }
    } else {
        2.0 - erfc(-x)
    }
}

/// توزیع تجمعی نرمال استاندارد Φ(x).
pub(crate) fn norm_cdf(x: f64) -> f64 {
    0.5 * erfc(-x / std::f64::consts::SQRT_2)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// مقادیر مرجع scipy 1.14.1 (scipy.special.erf / erfc / ndtr) — تولیدشده با
    /// scripts/t60_erf_ref.py؛ دقت مورد انتظار ≈ ۱e-۱۵ نسبی.
    #[test]
    fn erf_erfc_match_scipy_references() {
        let cases: [(f64, f64, f64); 14] = [
            (-6.0, -1.0, 2.0),
            (-3.5, -0.9999992569016276, 1.9999992569016276),
            (-1.0, -0.8427007929497148, 1.8427007929497148),
            (-0.3, -0.3286267594591274, 1.3286267594591274),
            (0.0, 0.0, 1.0),
            (0.1, 0.1124629160182849, 0.8875370839817152),
            (0.5, 0.5204998778130465, 0.4795001221869535),
            (1.0, 0.8427007929497148, 0.15729920705028516),
            (1.224744871391589, 0.9167354833364496, 0.08326451666355045),
            (2.0, 0.9953222650189527, 0.004677734981047266),
            (3.0, 0.9999779095030014, 2.2090496998585445e-05),
            (5.0, 0.9999999999984626, 1.5374597944280347e-12),
            (8.0, 1.0, 1.1224297172982928e-29),
            (26.5, 1.0, 2.2109076642637343e-307),
        ];
        for (x, e, c) in cases {
            assert!(
                (erf(x) - e).abs() <= 1e-14 * e.abs().max(1e-300),
                "erf({x}) = {}",
                erf(x)
            );
            let tol = 1e-13 * c.abs().max(1e-300);
            assert!((erfc(x) - c).abs() <= tol, "erfc({x}) = {}", erfc(x));
        }
        assert!((norm_cdf(1.959963984540054) - 0.975).abs() < 1e-12);
    }
}
