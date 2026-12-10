//! `[r, c, v] = find`، `[X, Y] = meshgrid`. مکانیزم همان `lookup_multi` در
//! [`crate::registry_p2`] است؛ این‌ها فقط وقتی انتخاب می‌شوند که انتساب
//! چندهدفه باشد (`targets.len() > 1`) و نسخهٔ تک‌خروجی در REGISTRY باقی می‌ماند.
//! سمانتیک متلب (R2024):
//! - `[m, n] = size(A)`؛ `[d1, d2] = size(A, dim)` → بعدِ دیگر ۱.
//! - `max/min` کاهشی: بردار → اسکالر، ماتریس → سطر (اولین بعدِ غیرتک‌عضوی)؛
//!   `max(A, [], dim)`، `max(A, B)` عنصری با گسترش ضمنی؛ پرچم
//!   `'omitnan'` (پیش‌فرض) / `'includenan'`. اندیس گره → نخستین وقوع (متلب).
//! - `find`: `[r, c]` / `[r, c, v]` با ترتیب ستونی؛ `'first'`/`'last'`.
//! - `[X, Y] = meshgrid(x, y)` — X در راستای ستون‌ها، Y در راستای سطرها.

use mc_core::{ids, Matrix, McError, Value};

pub type MultiBuiltin = crate::registry_p2::MultiBuiltin;

/// یافتن builtin چندخروجی این ماژول.
pub fn lookup_multi(name: &str) -> Option<MultiBuiltin> {
    MO_TABLE.iter().find(|(n, _)| *n == name).map(|(_, f)| *f)
}

static MO_TABLE: &[(&str, MultiBuiltin)] = &[
    ("size", mo_size),
    ("max", mo_max),
    ("min", mo_min),
    ("meshgrid", mo_meshgrid),
    ("find", mo_find),
];

// ---------- ابزارهای کوچک ----------

fn err(en: impl Into<String>, fa: impl Into<String>) -> McError {
    McError::new(ids::TYPE_ERROR, 0, 0, en, fa)
}

fn scalar_val(v: f64) -> Value {
    Value::Double(Matrix::scalar(v))
}

fn col_value(v: Vec<f64>) -> Value {
    let n = v.len();
    Value::Double(Matrix::from_columns(n, 1, v))
}

fn row_value(v: Vec<f64>) -> Value {
    let n = v.len();
    Value::Double(Matrix::from_columns(1, n, v))
}

/// ماتریس حقیقی از مقدار (مختلطِ کاملاً حقیقی هم پذیرفته).
fn matrix_of(v: &Value, name: &str) -> Result<Matrix, McError> {
    match v {
        Value::Double(m) => Ok(m.clone()),
        Value::Complex(z) if z.is_all_real() => Ok(z.real_part()),
        _ => Err(err(
            format!("{name}: numeric input expected, got {}.", v.class_name()),
            format!("{name}: ورودی عددی لازم است؛ {} دریافت شد.", v.class_name()),
        )),
    }
}

fn need_matrix(args: &[Value], i: usize, name: &str) -> Result<Matrix, McError> {
    match args.get(i) {
        Some(v) => matrix_of(v, name),
        None => Err(err(
            format!("{name}: argument {} is required.", i + 1),
            format!("{name}: آرگومان {} لازم است.", i + 1),
        )),
    }
}

fn need_scalar(args: &[Value], i: usize, name: &str) -> Result<f64, McError> {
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

/// بردار تخت (هر جهتی).
fn flat(m: &Matrix) -> Vec<f64> {
    (0..m.numel()).map(|k| m.get_linear(k)).collect()
}

fn is_vector(m: &Matrix) -> bool {
    m.rows() == 1 || m.cols() == 1
}

// ---------- size ----------

/// [m, n] = size(A) / [d1, d2] = size(A, dim)
fn mo_size(args: &[Value], nargout: usize) -> Result<Vec<Value>, McError> {
    const NAME: &str = "size";
    if !(1..=3).contains(&nargout) {
        return Err(err(
            format!("{NAME}: needs one to three outputs."),
            format!("{NAME}: یک تا سه خروجی لازم است."),
        ));
    }
    // سه‌خروجی (گام 4a.3 پارک‌شده): X/Y دوبعدی ساخته می‌شوند؛ Z تنسور
    // سه‌بعدی است که موتور v1 (ماتریس 2D) نمی‌تواند حمل کند — انحراف
    // مستند؛ سناریوهای حجمی در 4a.4 با تنسور/قطع بازمی‌گردند.
    if nargout == 3 {
        return Err(err(
            format!("{NAME}: 3-D form [X,Y,Z] needs tensor support — coming in the volumetric step (doc 16 §3.3)."),
            format!("{NAME}: شکل سه‌بعدی [X,Y,Z] تنسور لازم دارد — در گام حجمی (سند ۱۶ §۳.۳)."),
        ));
    }
    // ساختار ۱×۱ (ROADMAP 2.9)
    if let Some(Value::Struct(_)) = args.first() {
        let (d1, d2) = match args.len() {
            1 => (1.0, 1.0),
            2 => {
                let dim = need_scalar(args, 1, NAME)?;
                if dim == 0.0 {
                    (2.0, 1.0)
                } else {
                    (1.0, 1.0)
                }
            }
            _ => return Err(arity(NAME)),
        };
        return Ok(vec![scalar_val(d1), scalar_val(d2)]
            .into_iter()
            .take(nargout)
            .collect());
    }
    let m = need_matrix(args, 0, NAME)?;
    let (d1, d2) = match args.len() {
        1 => (m.rows() as f64, m.cols() as f64),
        2 => {
            let dim = need_scalar(args, 1, NAME)?;
            match dim {
                1.0 => (m.rows() as f64, 1.0),
                2.0 => (1.0, m.cols() as f64),
                0.0 => (2.0, 1.0), // ابعاد بالاتر از ۲ یک‌بعدی‌اند
                _ => (1.0, 1.0),
            }
        }
        _ => return Err(arity(NAME)),
    };
    Ok(vec![scalar_val(d1), scalar_val(d2)]
        .into_iter()
        .take(nargout)
        .collect())
}

fn arity(name: &str) -> McError {
    err(
        format!("{name}: too many arguments."),
        format!("{name}: آرگومان بیش از حد."),
    )
}

// ---------- max / min (کاهشی + عنصری) ----------

#[derive(Clone, Copy, PartialEq)]
enum Reduce {
    /// max(x) روی بردار؛ ماتریس → راستای ستون‌ها (سطر خروجی)
    Default,
    /// dim = 1 → ستون‌ها (سطر خروجی)؛ dim = 2 → سطرها (ستون خروجی)
    Dim(u8),
    /// عنصری max(A, B) با گسترش ضمنی
    Elem,
}

fn parse_reduce(args: &[Value], name: &str) -> Result<(Reduce, bool), McError> {
    // پرچم‌های انتهایی جدا می‌شوند: 'omitnan'/'omitmissing' (پیش‌فرض) و
    // 'includenan'/'includemissing' — بعد از حذف پرچم‌ها آرگومان‌های باقی
    // مانده شکل را تعیین می‌کنند: [] ، dim یا B عنصری
    let mut omitnan = true;
    let mut rest: Vec<&Value> = Vec::new();
    for a in &args[1..] {
        match a {
            Value::Char(s)
                if matches!(
                    s.as_str(),
                    "omitnan" | "omitmissing" | "includenan" | "includemissing"
                ) =>
            {
                omitnan = matches!(s.as_str(), "omitnan" | "omitmissing");
            }
            other => rest.push(other),
        }
    }
    let red = match rest.len() {
        0 => Reduce::Default,
        1 => match rest[0] {
            Value::Double(m) if m.is_empty() => Reduce::Default, // max(A, [])
            _ => Reduce::Elem,                                   // max(A, B) عنصری
        },
        2 => {
            // [A, [], dim] یا [A, B, 'omitnan'] (پرچم حذف شده → ۱ عضو)
            match (rest[0], rest[1]) {
                (Value::Double(m), _) if m.is_empty() => {
                    let dim = matrix_of(rest[1], name)?;
                    if !dim.is_scalar() {
                        return Err(err(
                            format!("{name}: dim must be a numeric scalar."),
                            format!("{name}: dim باید اسکالر عددی باشد."),
                        ));
                    }
                    match dim.get(0, 0) {
                        1.0 => Reduce::Dim(1),
                        2.0 => Reduce::Dim(2),
                        _ => {
                            return Err(err(
                                format!("{name}: only dim 1/2 in this milestone."),
                                format!("{name}: در این مایل‌استون فقط dim 1 یا 2."),
                            ))
                        }
                    }
                }
                (_, Value::Char(_)) => Reduce::Elem, // [A, B, پرچم]
                _ => {
                    return Err(err(
                        format!("{name}: use max(A, [], dim) for a dimension or max(A, B) elementwise."),
                        format!("{name}: برای بُعد از max(A, [], dim) و برای عنصری از max(A, B) استفاده کنید."),
                    ))
                }
            }
        }
        _ => {
            return Err(err(
                format!("{name}: at most three arguments (A, B | [], dim)."),
                format!("{name}: حداکثر سه آرگومان (A, B | [], dim)."),
            ))
        }
    };
    Ok((red, omitnan))
}

/// کاهش max/min روی یک خط؛ برمی‌گرداند (مقدار، اندیس ۱-مبنای نخستین وقوع).
fn reduce_line(v: &[f64], is_max: bool, omitnan: bool) -> (f64, usize) {
    // includenan: حضور NaN کل خط را NaN می‌کند (رفتار متلب)
    if !omitnan {
        if let Some(k) = v.iter().position(|x| x.is_nan()) {
            return (f64::NAN, k + 1);
        }
    }
    let mut best = f64::NAN;
    let mut idx = 0usize;
    let mut have = false;
    for (k, &x) in v.iter().enumerate() {
        if x.is_nan() {
            continue;
        }
        if !have || (is_max && x > best) || (!is_max && x < best) {
            best = x;
            idx = k + 1;
            have = true;
        }
    }
    (best, if have { idx } else { 0 })
}

/// کاهش ستونی — برمی‌گرداند (مقادیر، اندیس‌ها).
fn reduce_cols(a: &Matrix, is_max: bool, omitnan: bool) -> (Vec<f64>, Vec<f64>) {
    let mut vv = Vec::with_capacity(a.cols());
    let mut ii = Vec::with_capacity(a.cols());
    for c in 0..a.cols() {
        let line: Vec<f64> = (0..a.rows()).map(|r| a.get(r, c)).collect();
        let (v, i) = reduce_line(&line, is_max, omitnan);
        vv.push(v);
        ii.push(i as f64);
    }
    (vv, ii)
}

/// مسیر مشترک max/min چندخروجی — خروجی‌ها به تعداد nargout.
fn mo_maxmin(args: &[Value], nargout: usize, is_max: bool) -> Result<Vec<Value>, McError> {
    let name = if is_max { "max" } else { "min" };
    if !(1..=2).contains(&nargout) {
        return Err(err(
            format!("{name}: needs one or two outputs."),
            format!("{name}: یک یا دو خروجی لازم است."),
        ));
    }
    let (red, omitnan) = parse_reduce(args, name)?;
    let a = need_matrix(args, 0, name)?;
    let mut vals: Vec<Value> = Vec::new();
    match red {
        Reduce::Elem => {
            // عنصری max(A, B) با گسترش ضمنی؛ NaN هر طرف نتیجه را NaN می‌کند
            let b = need_matrix(args, 1, name)?;
            let m = crate::registry::broadcast2(&a, &b, name, |x, y| {
                if x.is_nan() {
                    x
                } else if y.is_nan() {
                    y
                } else if is_max {
                    x.max(y)
                } else {
                    x.min(y)
                }
            })?;
            vals.push(Value::Double(m));
            if nargout > 1 {
                // متلب برای max(A, B) اندیس نمی‌دهد — همان شکل یک‌ها
                vals.push(Value::Double(Matrix::full(a.rows(), a.cols(), 1.0)));
            }
        }
        Reduce::Default => {
            if is_vector(&a) {
                let (v, i) = reduce_line(&flat(&a), is_max, omitnan);
                vals.push(scalar_val(v));
                if nargout > 1 {
                    vals.push(scalar_val(i as f64));
                }
            } else {
                let (vv, ii) = reduce_cols(&a, is_max, omitnan);
                vals.push(row_value(vv));
                if nargout > 1 {
                    vals.push(row_value(ii));
                }
            }
        }
        Reduce::Dim(d) => {
            if d == 1 {
                let (vv, ii) = reduce_cols(&a, is_max, omitnan);
                vals.push(row_value(vv));
                if nargout > 1 {
                    vals.push(row_value(ii));
                }
            } else {
                let mut vv = Vec::with_capacity(a.rows());
                let mut ii = Vec::with_capacity(a.rows());
                for r in 0..a.rows() {
                    let line: Vec<f64> = (0..a.cols()).map(|c| a.get(r, c)).collect();
                    let (v, i) = reduce_line(&line, is_max, omitnan);
                    vv.push(v);
                    ii.push(i as f64);
                }
                vals.push(col_value(vv));
                if nargout > 1 {
                    vals.push(col_value(ii));
                }
            }
        }
    }
    Ok(vals.into_iter().take(nargout).collect())
}

fn mo_max(args: &[Value], nargout: usize) -> Result<Vec<Value>, McError> {
    mo_maxmin(args, nargout, true)
}

fn mo_min(args: &[Value], nargout: usize) -> Result<Vec<Value>, McError> {
    mo_maxmin(args, nargout, false)
}

// ---------- meshgrid ----------

fn mo_meshgrid(args: &[Value], nargout: usize) -> Result<Vec<Value>, McError> {
    const NAME: &str = "meshgrid";
    if !(1..=3).contains(&nargout) {
        return Err(err(
            format!("{NAME}: needs one to three outputs."),
            format!("{NAME}: یک تا سه خروجی لازم است."),
        ));
    }
    // سه‌خروجی (گام 4a.3 پارک‌شده): X/Y دوبعدی ساخته می‌شوند؛ Z تنسور
    // سه‌بعدی است که موتور v1 (ماتریس 2D) نمی‌تواند حمل کند — انحراف
    // مستند؛ سناریوهای حجمی در 4a.4 با تنسور/قطع بازمی‌گردند.
    if nargout == 3 {
        return Err(err(
            format!("{NAME}: 3-D form [X,Y,Z] needs tensor support — coming in the volumetric step (doc 16 §3.3)."),
            format!("{NAME}: شکل سه‌بعدی [X,Y,Z] تنسور لازم دارد — در گام حجمی (سند ۱۶ §۳.۳)."),
        ));
    }
    let vec_of = |v: &Value| -> Result<Vec<f64>, McError> {
        // گام 4a.3 (سند ۱۶ §۳.۳): متلب ورودی ماتریسی meshgrid را به‌صورت
        // بردارِ محتویات می‌پذیرد (doc: matrix inputs are used as vectors);
        // s08: meshgrid(X(k,k), Y(k,k)) — مسطح‌سازی به‌جای رد.
        let m = matrix_of(v, NAME)?;
        Ok(flat(&m))
    };
    let xv = match args.first() {
        Some(v) => vec_of(v)?,
        None => {
            return Err(err(
                format!("{NAME}: argument 1 is required."),
                format!("{NAME}: آرگومان ۱ لازم است."),
            ))
        }
    };
    let yv = match args.get(1) {
        Some(v) => vec_of(v)?,
        None => xv.clone(),
    };
    if xv.is_empty() || yv.is_empty() {
        return Err(err(
            format!("{NAME}: inputs must be non-empty vectors."),
            format!("{NAME}: ورودی‌ها باید بردارهای ناخالی باشند."),
        ));
    }
    let (rows, cols) = (yv.len(), xv.len());
    if args.len() > 2 {
        return Err(err(
            format!("{NAME}: the 3-D form meshgrid(x, y, z) needs tensor support — coming in the volumetric step (doc 16 §3.3)."),
            format!("{NAME}: شکل سه‌بعدی meshgrid(x, y, z) تنسور لازم دارد — در گام حجمی (سند ۱۶ §۳.۳)."),
        ));
    }
    mc_core::budget::check_elements(rows, cols)?;
    let mut x = Matrix::try_full(rows, cols, 0.0)?;
    let mut y = Matrix::try_full(rows, cols, 0.0)?;
    for (r, &yk) in yv.iter().enumerate() {
        for (c, &xk) in xv.iter().enumerate() {
            x.set(r, c, xk);
            y.set(r, c, yk);
        }
    }
    Ok(vec![Value::Double(x), Value::Double(y)]
        .into_iter()
        .take(nargout)
        .collect())
}

// ---------- find ----------

/// [r, c] = find(x) / [r, c, v] = find(x) — ترتیب ستونی؛ `'first'`/`'last'` و k
/// (نسخهٔ تک‌خروجی در registry::bi_find جداگانه k می‌گیرد).
fn mo_find(args: &[Value], nargout: usize) -> Result<Vec<Value>, McError> {
    const NAME: &str = "find";
    if !(2..=3).contains(&nargout) {
        return Err(err(
            format!("{NAME}: needs two or three outputs."),
            format!("{NAME}: دو یا سه خروجی لازم است."),
        ));
    }
    let m = need_matrix(args, 0, NAME)?;
    let rows = m.rows();
    let mut idxs: Vec<usize> = (0..m.numel())
        .filter(|&k| {
            let x = m.get_linear(k);
            x != 0.0 && !x.is_nan()
        })
        .collect();
    let mut last = false;
    let mut k: Option<usize> = None;
    for a in args.iter().skip(1) {
        match a {
            Value::Char(s) => match s.as_str() {
                "first" => last = false,
                "last" => last = true,
                other => {
                    return Err(err(
                        format!("{NAME}: unknown direction '{other}' (only 'first'/'last')."),
                        format!("{NAME}: جهت ناشناخته «{other}» (فقط 'first'/'last')."),
                    ))
                }
            },
            v => {
                let mv = matrix_of(v, NAME)?;
                if !mv.is_scalar() {
                    return Err(err(
                        format!("{NAME}: k must be a numeric scalar."),
                        format!("{NAME}: k باید اسکالر عددی باشد."),
                    ));
                }
                let kk = mv.get(0, 0);
                if kk < 0.0 || kk.fract() != 0.0 {
                    return Err(err(
                        format!("{NAME}: k must be a non-negative integer."),
                        format!("{NAME}: k باید صحیح نامنفی باشد."),
                    ));
                }
                k = Some(kk as usize);
            }
        }
    }
    if last {
        idxs.reverse();
    }
    if let Some(k) = k {
        idxs.truncate(k);
    }
    let mut r = Vec::with_capacity(idxs.len());
    let mut c = Vec::with_capacity(idxs.len());
    let mut v = Vec::with_capacity(idxs.len());
    for &kk in &idxs {
        // بردار سطری: اندیس در c می‌آید (رفتار متلب)
        let (rr, cc) = if rows == 1 {
            (1usize, kk + 1)
        } else {
            (kk % rows + 1, kk / rows + 1)
        };
        r.push(rr as f64);
        c.push(cc as f64);
        v.push(m.get_linear(kk));
    }
    let mut out = vec![col_value(r), col_value(c)];
    out.push(col_value(v));
    Ok(out.into_iter().take(nargout).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mat(r: usize, c: usize, v: Vec<f64>) -> Value {
        Value::Double(Matrix::from_columns(r, c, v))
    }
    fn col(v: Vec<f64>) -> Value {
        Value::Double(Matrix::from_columns(v.len(), 1, v))
    }
    fn flatv(v: &Value) -> Vec<f64> {
        match v {
            Value::Double(m) => flat(m),
            other => panic!("not double: {other:?}"),
        }
    }

    #[test]
    fn size_two_outputs_matches_matlab() {
        let o = mo_size(&[mat(3, 4, vec![0.0; 12])], 2).unwrap();
        assert_eq!(flatv(&o[0]), [3.0]);
        assert_eq!(flatv(&o[1]), [4.0]);
        // size(A, 2) با دو خروجی → (۱، ستون‌ها)
        let o = mo_size(&[mat(3, 4, vec![0.0; 12]), scalar_val(2.0)], 2).unwrap();
        assert_eq!(flatv(&o[0]), [1.0]);
        assert_eq!(flatv(&o[1]), [4.0]);
    }

    #[test]
    fn max_min_indices_and_elementwise() {
        // [m, i] = max([3 1 4 1 5]) → 5 در اندیس ۵
        let o = mo_max(&[row_value(vec![3.0, 1.0, 4.0, 1.0, 5.0])], 2).unwrap();
        assert_eq!(flatv(&o[0]), [5.0]);
        assert_eq!(flatv(&o[1]), [5.0]);
        // ماتریس → کاهش ستونی؛ اندیس نخستین وقوع — A = [1 9 3; 2 4 8]
        let a = mat(2, 3, vec![1.0, 2.0, 9.0, 4.0, 3.0, 8.0]);
        let o = mo_max(std::slice::from_ref(&a), 2).unwrap();
        assert_eq!(flatv(&o[0]), [2.0, 9.0, 8.0]);
        assert_eq!(flatv(&o[1]), [2.0, 1.0, 2.0]);
        // max(A, [], 2) → ستون خروجی؛ سطرها [1 9 3] و [2 4 8]
        let o = mo_max(
            &[
                a.clone(),
                Value::Double(Matrix::full(0, 0, 0.0)),
                scalar_val(2.0),
            ],
            2,
        )
        .unwrap();
        assert_eq!(flatv(&o[0]), [9.0, 8.0]);
        assert_eq!(flatv(&o[1]), [2.0, 3.0]);
        // max(A, B) عنصری با گسترش ضمنی 2×1 با 1×3 → [5 7 5; 2 7 1]
        let x = col(vec![5.0, 1.0]);
        let y = row_value(vec![2.0, 7.0, 0.0]);
        let o = mo_max(&[x, y], 1).unwrap();
        assert_eq!(flatv(&o[0]), [5.0, 2.0, 7.0, 7.0, 5.0, 1.0]);
        // min با NaN نادیده (پیش‌فرض) و includenan
        let o = mo_min(&[row_value(vec![3.0, f64::NAN, 1.0])], 2).unwrap();
        assert_eq!(flatv(&o[0]), [1.0]);
        assert_eq!(flatv(&o[1]), [3.0]);
        let o = mo_min(
            &[
                row_value(vec![3.0, f64::NAN, 1.0]),
                Value::Char("includenan".into()),
            ],
            1,
        )
        .unwrap();
        assert!(flatv(&o[0])[0].is_nan());
    }

    #[test]
    fn meshgrid_two_outputs() {
        let o = mo_meshgrid(&[row_value(vec![1.0, 2.0, 3.0]), col(vec![10.0, 20.0])], 2).unwrap();
        let x = match &o[0] {
            Value::Double(m) => m.clone(),
            other => panic!("{other:?}"),
        };
        assert_eq!((x.rows(), x.cols()), (2, 3));
        assert_eq!(flatv(&o[0]), [1.0, 1.0, 2.0, 2.0, 3.0, 3.0]);
        assert_eq!(flatv(&o[1]), [10.0, 20.0, 10.0, 20.0, 10.0, 20.0]);
    }

    #[test]
    fn find_row_column_values() {
        // x = [0 9 0; 7 0 8] — ترتیب ستونی: (2,1)=7، (1,2)=9، (2,3)=8
        let x = mat(2, 3, vec![0.0, 7.0, 9.0, 0.0, 0.0, 8.0]);
        let o = mo_find(std::slice::from_ref(&x), 2).unwrap();
        assert_eq!(flatv(&o[0]), [2.0, 1.0, 2.0]);
        assert_eq!(flatv(&o[1]), [1.0, 2.0, 3.0]);
        let o = mo_find(std::slice::from_ref(&x), 3).unwrap();
        assert_eq!(flatv(&o[2]), [7.0, 9.0, 8.0]);
        // k = 1
        let o = mo_find(&[col(vec![0.0, 5.0, 0.0, 6.0]), scalar_val(1.0)], 2).unwrap();
        assert_eq!(flatv(&o[0]), [2.0]);
        assert_eq!(flatv(&o[1]), [1.0]);
        // 'last' با k
        let o = mo_find(
            &[
                col(vec![0.0, 5.0, 0.0, 6.0]),
                scalar_val(1.0),
                Value::Char("last".into()),
            ],
            2,
        )
        .unwrap();
        assert_eq!(flatv(&o[0]), [4.0]);
        // بردار سطری → اندیس در c (رفتار متلب)
        let o = mo_find(&[row_value(vec![0.0, 9.0, 0.0, 8.0])], 2).unwrap();
        assert_eq!(flatv(&o[0]), [1.0, 1.0]);
        assert_eq!(flatv(&o[1]), [2.0, 4.0]);
    }
}
