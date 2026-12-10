//! گام 4a.3 (سند ۱۶ §۳.۳): ابزارهای جامانده که ۴ سناریوی گام B را کشتند.
//!
//! - `gradient`: اختلاف مرکزی متلب — `[GX, GY] = gradient(Z)` یا با گام‌های
//!   صریح `[GX, GY] = gradient(Z, hx, hy)`. GX = ∂F/∂x (تغییر در ستون‌ها)،
//!   GY = ∂F/∂y (تغییر در سطرها) — ترتیب خروجی سند‌شدهٔ متلب.
//! - `hann(n)` / `hann(n, 'periodic'|'symmetric')`: پنجرهٔ هان —
//!   symmetric پیش‌فرض متلب (0.5−0.5cos(2πk/(n−1))).
//! - `corr(X, Y)`: پیرسون — بردار×بردار، یا ستون‌به‌ستون ماتریس.
//! - `deal(...)`: توزیع آرگومان‌ها به چند خروجی — `[a, b] = deal(1, 2)`
//!   و `[X, Y] = deal(Z{:})` شکل سلولی (اینجا: مقادیر مسطح).

use mc_core::{Matrix, McError, Value};

use crate::registry_t60_util as u;

pub type MultiBuiltin = crate::registry_p2::MultiBuiltin;

/// یافتن builtin چندخروجی این ماژول.
pub fn lookup_multi(name: &str) -> Option<MultiBuiltin> {
    P4A_NUM_MULTI
        .iter()
        .find(|(n, _)| *n == name)
        .map(|(_, f)| *f)
}

/// یافتن builtin تک‌خروجی این ماژول.
pub fn lookup(name: &str) -> Option<crate::registry::Builtin> {
    P4A_NUM.iter().find(|(n, _)| *n == name).map(|(_, f)| *f)
}

// ---------- gradient ----------

/// گام‌های فضایی: بدون آرگومان ۱؛ آرگومان عددی → [h, h]؛ دو عددی → [hx, hy].
fn spacing(args: &[Value], i: usize, name: &str) -> Result<Vec<f64>, McError> {
    match args.get(i) {
        None => Ok(vec![1.0, 1.0]),
        Some(Value::Double(m)) if m.is_scalar() => Ok(vec![m.get(0, 0); 2]),
        Some(Value::Double(m)) if m.rows() == 1 || m.cols() == 1 => {
            let v: Vec<f64> = (0..m.numel()).map(|k| m.get_linear(k)).collect();
            Ok(vec![v[0], v.get(1).copied().unwrap_or(v[0])])
        }
        Some(_) => Err(u::err(
            format!("{name}: spacing must be a scalar or a 2-element vector."),
            format!("{name}: گام فضایی باید اسکالر یا بردار دوعضوی باشد."),
        )),
    }
}

/// مشتق در راستای ستون‌ها (∂/∂x): یک سطر/ستون → اختلاف یک‌طرفه؛ داخل → مرکزی.
fn deriv_cols(m: &Matrix, h: f64) -> Matrix {
    let (r, c) = (m.rows(), m.cols());
    let mut out = Matrix::full(r, c, 0.0);
    for i in 0..r {
        for j in 0..c {
            let v = if c == 1 {
                // ستون واحد: مشتق تعریف‌نشده — صفر (بهترین رفتار آموزشی)
                0.0
            } else if j == 0 {
                (m.get(i, 1) - m.get(i, 0)) / h
            } else if j + 1 == c {
                (m.get(i, c - 1) - m.get(i, c - 2)) / h
            } else {
                (m.get(i, j + 1) - m.get(i, j - 1)) / (2.0 * h)
            };
            out.set(i, j, v);
        }
    }
    out
}

/// مشتق در راستای سطرها (∂/∂y) — ترانهادهٔ منطقی deriv_cols.
fn deriv_rows(m: &Matrix, h: f64) -> Matrix {
    let (r, c) = (m.rows(), m.cols());
    let mut out = Matrix::full(r, c, 0.0);
    for i in 0..r {
        for j in 0..c {
            let v = if r == 1 {
                0.0
            } else if i == 0 {
                (m.get(1, j) - m.get(0, j)) / h
            } else if i + 1 == r {
                (m.get(r - 1, j) - m.get(r - 2, j)) / h
            } else {
                (m.get(i + 1, j) - m.get(i - 1, j)) / (2.0 * h)
            };
            out.set(i, j, v);
        }
    }
    out
}

/// `[GX, GY] = gradient(Z[, hx[, hy]])` — GX = ∂F/∂x (ستون‌ها)، GY = ∂F/∂y.
/// با Z برداری (1×n) خروجی دوم = همان GX تکرار نمی‌شود؛ متلب GY را هم
/// می‌سازد (تغییر سطری) — ما همان رفتار را حفظ می‌کنیم.
fn bi_gradient_multi(args: &[Value], nout: usize) -> Result<Vec<Value>, McError> {
    const NAME: &str = "gradient";
    if nout < 1 {
        return Ok(Vec::new());
    }
    let z = u::need_matrix(args, 0, NAME)?;
    if z.numel() == 0 {
        return Err(u::err(
            format!("{NAME}: input must not be empty."),
            format!("{NAME}: ورودی نمی‌تواند خالی باشد."),
        ));
    }
    let hs = spacing(args, 1, NAME)?;
    if hs[0] <= 0.0 || hs[1] <= 0.0 {
        return Err(u::err(
            format!("{NAME}: spacing must be positive."),
            format!("{NAME}: گام فضایی باید مثبت باشد."),
        ));
    }
    let gx = Value::Double(deriv_cols(&z, hs[0]));
    if nout == 1 {
        return Ok(vec![gx]);
    }
    let gy = Value::Double(deriv_rows(&z, hs[1]));
    Ok(vec![gx, gy])
}

// ---------- hann ----------

/// `hann(n)` — پنجرهٔ هان symmetric (پیش‌فرض متلب)؛ `hann(n,'periodic')`
/// نقطهٔ آخر را می‌اندازد (طول n−1 و پدینگ متقارنِ عملاً همان متلب).
fn bi_hann(args: &[Value], _nout: usize) -> Result<Value, McError> {
    const NAME: &str = "hann";
    let n = match args.first() {
        Some(Value::Double(m)) if m.is_scalar() => m.get(0, 0),
        Some(_) => {
            return Err(u::err(
                format!("{NAME}: n must be a positive integer scalar."),
                format!("{NAME}: n باید عدد صحیح مثبت باشد."),
            ))
        }
        None => {
            return Err(u::err(
                format!("{NAME}: hann(n) needs a window length."),
                format!("{NAME}: hann(n) طول پنجره لازم دارد."),
            ))
        }
    };
    let n_int = n as usize;
    if n <= 0.0 || (n - n.round()).abs() > 1e-12 {
        return Err(u::err(
            format!("{NAME}: n must be a positive integer, got {n}."),
            format!("{NAME}: n باید عدد صحیح مثبت باشد؛ {n} دریافت شد."),
        ));
    }
    if n_int > 10_000_000 {
        return Err(u::err(
            format!("{NAME}: window too large ({n_int})."),
            format!("{NAME}: پنجره بیش از حد بزرگ است ({n_int})."),
        ));
    }
    // periodic ('periodic') پیش‌فرض متلب 0.5−0.5cos(2πk/n) است؛ symmetric
    // ('symmetric') صریح. MATLAB doc: default = symmetric.
    let periodic =
        matches!(args.get(1), Some(Value::Char(s)) if s.eq_ignore_ascii_case("periodic"));
    let den = if periodic { n } else { (n - 1.0).max(1.0) };
    let mut w = Matrix::try_full(1, n_int, 0.0)?;
    for k in 0..n_int {
        let v = 0.5 - 0.5 * (2.0 * std::f64::consts::PI * k as f64 / den).cos();
        w.set(0, k, v);
    }
    Ok(Value::Double(w))
}

// ---------- corr ----------

/// پیرسون بین دو بردار هم‌طول (سطر- یا ستون‌محور فرقی نمی‌کند).
fn corr_vec(x: &Matrix, y: &Matrix, name: &str) -> Result<Value, McError> {
    let a: Vec<f64> = (0..x.numel()).map(|k| x.get_linear(k)).collect();
    let b: Vec<f64> = (0..y.numel()).map(|k| y.get_linear(k)).collect();
    if a.len() != b.len() || a.is_empty() {
        return Err(u::err(
            format!("{name}: X and Y must be vectors of the same length."),
            format!("{name}: X و Y باید بردارهای هم‌طول باشند."),
        ));
    }
    let n = a.len() as f64;
    let ma = a.iter().sum::<f64>() / n;
    let mb = b.iter().sum::<f64>() / n;
    let mut num = 0.0;
    let mut da = 0.0;
    let mut db = 0.0;
    for (p, q) in a.iter().zip(b.iter()) {
        num += (p - ma) * (q - mb);
        da += (p - ma) * (p - ma);
        db += (q - mb) * (q - mb);
    }
    let den = (da * db).sqrt();
    let r = if den == 0.0 { f64::NAN } else { num / den };
    Ok(u::scalar_val(r))
}

/// `corr(X, Y)` — بردارها: پیرسون اسکالر. ماتریس‌ها: هم‌بستگی ستون‌به‌ستون؟
/// v1: فقط بردار×بردار و ماتریس×هم‌شکل (عنصر-به-عنصر مسطح؟ نه — ستون‌جفت‌ها
/// فعلاً بیرون از دامنه؛ خطای صریح). سناریوی s09 فقط corr(x,y) برداری دارد.
fn bi_corr(args: &[Value], _nout: usize) -> Result<Value, McError> {
    const NAME: &str = "corr";
    let x = u::need_matrix(args, 0, NAME)?;
    let y = u::need_matrix(args, 1, NAME)?;
    let vec_like = |m: &Matrix| m.rows() == 1 || m.cols() == 1;
    if vec_like(&x) && vec_like(&y) {
        return corr_vec(&x, &y, NAME);
    }
    if x.rows() == y.rows() && x.cols() == y.cols() && x.cols() > 1 && x.rows() > 1 {
        // ماتریس‌جفت: هم‌بستگی ستون‌به‌ستون → بردار سطری (حداقل مفید)
        let c = x.cols();
        let mut out = Matrix::try_full(1, c, 0.0)?;
        for j in 0..c {
            let cx = Matrix::from_columns(c, 1, (0..x.rows()).map(|i| x.get(i, j)).collect());
            let cy = Matrix::from_columns(c, 1, (0..y.rows()).map(|i| y.get(i, j)).collect());
            if let Value::Double(m) = corr_vec(&cx, &cy, NAME)? {
                out.set(0, j, m.get(0, 0));
            }
        }
        return Ok(Value::Double(out));
    }
    Err(u::err(
        format!("{NAME}: expected two equal-length vectors (matrix pairs: column-wise)."),
        format!("{NAME}: دو بردار هم‌طول لازم است (ماتریس‌ها: ستون‌به‌ستون)."),
    ))
}

// ---------- deal ----------

/// `[a, b] = deal(1, 2)` / `[X, Y] = deal(M, M)` — تعداد آرگومان باید با
/// تعداد خروجی‌ها یکی باشد (مثل متلب). شکل `deal(C{:})` سلولی توسط
/// eval به آرگومان‌های مسطح گسترش می‌یابد؛ اینجا مقادیر عیناً توزیع می‌شوند.
fn bi_deal_multi(args: &[Value], nout: usize) -> Result<Vec<Value>, McError> {
    const NAME: &str = "deal";
    if nout == 0 {
        return Ok(Vec::new());
    }
    // قاعدهٔ تک‌ورودیِ متلب: deal(X) همان X را به همهٔ خروجی‌ها کپی می‌کند
    // (doc: "If X is a single input, deal copies X to each output") — گام
    // 4a.3؛ سناریوی s05: [X, Tss] = deal(zeros(size(T))).
    if args.len() == 1 && nout > 1 {
        return Ok(vec![args[0].clone(); nout]);
    }
    if args.len() != nout {
        return Err(u::err(
            format!(
                "{NAME}: needs as many inputs as outputs ({} vs {}), or one input copied to all.",
                args.len(),
                nout
            ),
            format!(
                "{NAME}: تعداد ورودی‌ها باید با خروجی‌ها برابر باشد ({} در برابر {})، یا تک‌ورودی به همه کپی شود.",
                args.len(),
                nout
            ),
        ));
    }
    // کپی سادهٔ مقدارها — deal در متلب کپی می‌کند نه ارجاع
    Ok(args.to_vec())
}

// ---------- جدول‌ها ----------

static P4A_NUM: &[(&str, crate::registry::Builtin)] = &[("hann", bi_hann), ("corr", bi_corr)];

static P4A_NUM_MULTI: &[(&str, MultiBuiltin)] =
    &[("gradient", bi_gradient_multi), ("deal", bi_deal_multi)];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gradient_central_difference() {
        // Z = X (ستون‌ها) → GX همه‌جا ۱، GY همه‌جا ۰
        let z = u::row_value(vec![1.0, 2.0, 3.0, 4.0]);
        let out = bi_gradient_multi(&[z], 2).unwrap();
        assert_eq!(out.len(), 2);
        match &out[0] {
            Value::Double(m) => {
                // 1×4: یک‌طرفه در لبه‌ها، مرکزی داخل: [1, 1, 1, 1]
                for k in 0..4 {
                    assert!((m.get_linear(k) - 1.0).abs() < 1e-12);
                }
            }
            _ => panic!("gx not double"),
        }
        // GY: سطر واحد → مشتق سطری تعریف‌نشده → صفر (رفتار آموزشی)
        match &out[1] {
            Value::Double(m) => {
                for k in 0..m.numel() {
                    assert!(m.get_linear(k) == 0.0);
                }
            }
            _ => panic!("gy not double"),
        }
    }

    #[test]
    fn gradient_2d_matches_manual() {
        // Z = X²+Y روی شبکهٔ ۵×۵؛ ∂/∂x = 2X؛ ∂/∂y = 1
        let n = 5usize;
        let mut z = Matrix::full(n, n, 0.0);
        for i in 0..n {
            for j in 0..n {
                let (x, y) = (j as f64, i as f64);
                z.set(i, j, x * x + y);
            }
        }
        let out = bi_gradient_multi(&[Value::Double(z), u::scalar_val(1.0)], 2).unwrap();
        match (&out[0], &out[1]) {
            (Value::Double(gx), Value::Double(gy)) => {
                // داخل: gx = 2x ± تلفات لبه؛ gy = 1
                assert!(
                    (gx.get(2, 2) - 4.0).abs() < 1e-12,
                    "gx(2,2)={}",
                    gx.get(2, 2)
                );
                assert!(
                    (gy.get(2, 2) - 1.0).abs() < 1e-12,
                    "gy(2,2)={}",
                    gy.get(2, 2)
                );
            }
            _ => panic!("not doubles"),
        }
    }

    #[test]
    fn hann_symmetric_and_periodic() {
        match bi_hann(&[u::scalar_val(8.0)], 1).unwrap() {
            Value::Double(m) => {
                assert_eq!(m.numel(), 8);
                // symmetric: n-1 = 7 → w(0)=0، w(7)=0، w(4)=۱ (قله)
                assert!(m.get_linear(0).abs() < 1e-12);
                assert!(m.get_linear(7).abs() < 1e-12);
                // نقطهٔ قله در n=8 (n−1=7): 0.5−0.5cos(8π/7) ≈ 0.95048
                assert!((m.get_linear(4) - 0.9504844339512095).abs() < 1e-9);
            }
            _ => panic!("not double"),
        }
        match bi_hann(&[u::scalar_val(8.0), Value::Char("periodic".into())], 1).unwrap() {
            Value::Double(m) => {
                // periodic: آخرین نمونه صفر نیست (k=7 → cos(2π·7/8))
                assert!(m.get_linear(7) > 0.0);
            }
            _ => panic!("not double"),
        }
    }

    #[test]
    fn corr_perfect_and_shape_errors() {
        let x = u::row_value(vec![1.0, 2.0, 3.0, 4.0]);
        let y = u::row_value(vec![2.0, 4.0, 6.0, 8.0]);
        match bi_corr(&[x.clone(), y], 1).unwrap() {
            Value::Double(m) => assert!((m.get(0, 0) - 1.0).abs() < 1e-12),
            _ => panic!("not double"),
        }
        let yb = u::row_value(vec![4.0, 3.0, 2.0, 1.0]);
        match bi_corr(&[x, yb], 1).unwrap() {
            Value::Double(m) => assert!((m.get(0, 0) + 1.0).abs() < 1e-12),
            _ => panic!("not double"),
        }
        // نابرابری طول → خطا
        let z = u::row_value(vec![1.0, 2.0]);
        assert!(bi_corr(&[u::row_value(vec![1.0, 2.0, 3.0]), z], 1).is_err());
    }

    #[test]
    fn deal_pairs_inputs_to_outputs() {
        let a = u::scalar_val(1.0);
        let b = u::row_value(vec![9.0, 8.0]);
        let out = bi_deal_multi(&[a.clone(), b.clone()], 2).unwrap();
        assert_eq!(out.len(), 2);
        match (&out[0], &out[1]) {
            (Value::Double(m1), Value::Double(m2)) => {
                assert_eq!(m1.get(0, 0), 1.0);
                assert_eq!(m2.get_linear(0), 9.0);
            }
            _ => panic!("deal must copy values"),
        }
        // نابرابری تعداد → خطا
        let c = u::scalar_val(3.0);
        assert!(bi_deal_multi(&[a.clone(), b, c], 2).is_err());
        // تک‌ورودی → کپی به همهٔ خروجی‌ها (قاعدهٔ متلب، گام 4a.3)
        let out2 = bi_deal_multi(&[a.clone()], 2).unwrap();
        assert_eq!(out2.len(), 2);
        match (&out2[0], &out2[1]) {
            (Value::Double(m1), Value::Double(m2)) => {
                assert_eq!(m1.get(0, 0), 1.0);
                assert_eq!(m2.get(0, 0), 1.0);
            }
            _ => panic!("single-input deal must copy"),
        }
    }
}
