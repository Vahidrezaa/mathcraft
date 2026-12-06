//! رجیستری تسک ۶۰ — آمار/احتمال/بهینه‌سازی (پوشش سناریوهای دانشجویی).
//!
//! ساختار مثل [`crate::registry_p2`]: [`lookup`] = تک‌خروجی، [`lookup_multi`] =
//! چندخروجی (`[h, p, ci, st] = ttest`، `[p, tbl, stats] = anova1`،
//! `[x, fval, flag, out, lambda] = linprog`). ابزارهای مشترک در `registry_t60_util`.
//!
//! مقادیر مرجع تست‌ها = numpy 2.1.3 / scipy 1.14.1 (اسکریپت
//! `scripts/t60_stats_ref.py`).

use mc_core::{budget, Matrix, McError, StructVal, Value};

use crate::registry_t60_util::{
    err, matrix_of, need_char, need_matrix, need_scalar, need_vector, norm_cdf, row_value,
    scalar_val, unsupported,
};

pub type Builtin = crate::registry::Builtin;
pub type MultiBuiltin = crate::registry_p2::MultiBuiltin;

/// یافتن builtin تک‌خروجی این ماژول.
pub fn lookup(name: &str) -> Option<Builtin> {
    T60_STATS.iter().find(|(n, _)| *n == name).map(|(_, f)| *f)
}

/// یافتن builtin چندخروجی این ماژول.
pub fn lookup_multi(name: &str) -> Option<MultiBuiltin> {
    T60_STATS_MULTI
        .iter()
        .find(|(n, _)| *n == name)
        .map(|(_, f)| *f)
}

static T60_STATS: &[(&str, Builtin)] = &[
    ("prctile", |a, _| prctile_impl(a, "prctile", 100.0)),
    ("quantile", |a, _| prctile_impl(a, "quantile", 1.0)),
    ("iqr", bi_iqr),
    ("skewness", |a, _| moment_stat(a, "skewness", false)),
    ("kurtosis", |a, _| moment_stat(a, "kurtosis", true)),
    ("mode", |a, _| mode_impl(a, "mode").map(|(m, _)| m)),
    ("range", |a, _| spread(a, "range", 0)),
    ("mad", |a, _| spread(a, "mad", 1)),
    ("zscore", bi_zscore),
    ("normpdf", |a, _| {
        dist_map(a, "normpdf", 1, |v| {
            norm_pdf(v[0], arg(v, 1, 0.0), arg(v, 2, 1.0))
        })
    }),
    ("normcdf", |a, _| {
        dist_map(a, "normcdf", 1, |v| {
            norm_cdf_arg(v[0], arg(v, 1, 0.0), arg(v, 2, 1.0))
        })
    }),
    ("norminv", |a, _| {
        dist_map(a, "norminv", 1, |v| {
            norm_inv_arg(v[0], arg(v, 1, 0.0), arg(v, 2, 1.0))
        })
    }),
    ("tpdf", |a, _| dist_map(a, "tpdf", 2, |v| t_pdf(v[0], v[1]))),
    ("tcdf", |a, _| dist_map(a, "tcdf", 2, |v| t_cdf(v[0], v[1]))),
    ("tinv", |a, _| dist_map(a, "tinv", 2, |v| t_inv(v[0], v[1]))),
    ("ttest", |a, _| first_of(ttest_outputs(a, 1))),
    ("anova1", |a, _| first_of(anova1_outputs(a, 1))),
    ("linprog", |a, _| first_of(linprog_outputs(a, 1))),
];

static T60_STATS_MULTI: &[(&str, MultiBuiltin)] = &[
    ("mode", |a, n| mode_multi(a, n)),
    ("ttest", ttest_outputs),
    ("anova1", anova1_outputs),
    ("linprog", linprog_outputs),
    ("corrcoef", corrcoef_outputs),
];

// ---------- ابزارهای مشترک ----------

fn bad_arg(name: &str, en: &str, fa: &str) -> McError {
    err(format!("{name}: {en}"), format!("{name}: {fa}"))
}

fn too_many_outputs(name: &str, max: usize) -> McError {
    bad_arg(
        name,
        &format!("produces at most {max} outputs."),
        &format!("حداکثر {max} خروجی دارد."),
    )
}

/// اولین خروجی یک چندخروجی (مسیر تک‌خروجی: `x = linprog(...)`).
fn first_of(r: Result<Vec<Value>, McError>) -> Result<Value, McError> {
    let outs = r?;
    Ok(outs
        .into_iter()
        .next()
        .unwrap_or(Value::Double(Matrix::full(0, 0, 0.0))))
}

fn flat(m: &Matrix) -> Vec<f64> {
    (0..m.numel()).map(|k| m.get_linear(k)).collect()
}

fn column(m: &Matrix, c: usize) -> Vec<f64> {
    (0..m.rows()).map(|r| m.get(r, c)).collect()
}

fn is_vector(m: &Matrix) -> bool {
    m.rows() == 1 || m.cols() == 1
}

fn mean_of(v: &[f64]) -> f64 {
    if v.is_empty() {
        return f64::NAN;
    }
    v.iter().sum::<f64>() / v.len() as f64
}

fn arg(v: &[f64], i: usize, default: f64) -> f64 {
    v.get(i).copied().unwrap_or(default)
}

/// ساختار از فهرست فیلد (به ترتیب داده‌شده).
fn st(fields: Vec<(&str, Value)>) -> Value {
    let mut s = StructVal::new();
    for (n, v) in fields {
        s.set(n, v);
    }
    Value::Struct(s)
}

fn cmp_f(a: &f64, b: &f64) -> std::cmp::Ordering {
    a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal)
}

/// جهت کاهش: پیش‌فرض ستون‌ها؛ `dim` صریح یا 'all'.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Reduce {
    Cols,
    Rows,
    All,
}

fn reduce_from_dim(d: f64, name: &str) -> Result<Reduce, McError> {
    match d {
        1.0 => Ok(Reduce::Cols),
        2.0 => Ok(Reduce::Rows),
        _ => Err(bad_arg(
            name,
            "dim must be 1, 2 or 'all'.",
            "dim باید ۱، ۲ یا «all» باشد.",
        )),
    }
}

/// پارس آرگومان `i` به‌عنوان dim/'all' (غایب → ستون‌ها).
fn opt_reduce(args: &[Value], i: usize, name: &str) -> Result<Reduce, McError> {
    match args.get(i) {
        None => Ok(Reduce::Cols),
        Some(Value::Char(s)) if s == "all" => Ok(Reduce::All),
        Some(Value::Char(_)) => Ok(Reduce::Cols),
        Some(_) => reduce_from_dim(need_scalar(args, i, name)?, name),
    }
}

/// کاهش روی همهٔ «متغیرها»: بردار → اسکالر، ماتریس → سطر/ستون.
fn reduce_all(m: &Matrix, red: Reduce, f: impl Fn(&[f64]) -> f64) -> Result<Value, McError> {
    if red == Reduce::All || is_vector(m) {
        return Ok(scalar_val(f(&flat(m))));
    }
    let cols = red == Reduce::Cols;
    let (r, c) = if cols { (1, m.cols()) } else { (m.rows(), 1) };
    let mut out = Matrix::try_full(r, c, 0.0)?;
    for k in 0..r * c {
        let v: Vec<f64> = if cols {
            column(m, k)
        } else {
            (0..m.cols()).map(|j| m.get(k, j)).collect()
        };
        out.set_linear(k, f(&v));
    }
    Ok(Value::Double(out))
}

// ---------- صدک‌ها ----------

/// صدک با درون‌یابی خطی: h = (N−1)·p + 1 (روش پیش‌فرض متلب = numpy linear).
fn quantile_sorted(v: &[f64], p: f64) -> f64 {
    let n = v.len();
    if n == 0 || p.is_nan() {
        return f64::NAN;
    }
    let h = (n as f64 - 1.0) * p;
    let lo = h.floor();
    let k = if lo < n as f64 - 1.0 {
        lo as usize
    } else {
        n - 1
    };
    let hi = (k + 1).min(n - 1);
    v[k] + (h - lo) * (v[hi] - v[k])
}

/// مقادیر مرتب و بدون NaN.
fn sorted_finite(v: &[f64]) -> Vec<f64> {
    let mut s: Vec<f64> = v.iter().copied().filter(|x| !x.is_nan()).collect();
    s.sort_by(cmp_f);
    s
}

fn quantiles_of(v: &[f64], probs: &[f64]) -> Vec<f64> {
    let s = sorted_finite(v);
    if s.is_empty() {
        return vec![f64::NAN; probs.len()];
    }
    probs.iter().map(|&p| quantile_sorted(&s, p)).collect()
}

/// prctile (p درصدی) / quantile (p احتمال) — `scale` = ۱۰۰ یا ۱.
/// بردار X → نتیجه هم‌شکل p؛ ماتریس → در طول ستون‌ها (سطرها = numel(p)).
/// NaN مثل متلب حذف می‌شود.
fn prctile_impl(args: &[Value], name: &str, scale: f64) -> Result<Value, McError> {
    if args.len() < 2 {
        return Err(bad_arg(name, "needs X and p.", "به X و p نیاز دارد."));
    }
    if args.len() > 3 {
        return Err(bad_arg(
            name,
            "at most three arguments (X, p [, dim | 'all']) are supported.",
            "حداکثر سه آرگومان (X، p [، dim یا «all»]) پشتیبانی می‌شود.",
        ));
    }
    let xm = need_matrix(args, 0, name)?;
    let pm = matrix_of(&args[1], name)?;
    let red = opt_reduce(args, 2, name)?;
    // فرم مستند متلب quantile(X, n): n صحیح → n صدک در k/n
    let nform = match &args[1] {
        Value::Double(m) if scale == 1.0 && m.is_scalar() => {
            let k = m.get(0, 0);
            if (2.0..=1e6).contains(&k) && k.fract() == 0.0 {
                Some(k as usize)
            } else {
                None
            }
        }
        _ => None,
    };
    let (probs, pr, pc): (Vec<f64>, usize, usize) = match nform {
        Some(k) => ((1..=k).map(|i| i as f64 / k as f64).collect(), k, 1),
        None => {
            if pm.is_empty() {
                return Ok(Value::Double(Matrix::try_full(pm.rows(), pm.cols(), 0.0)?));
            }
            let mut out = Vec::with_capacity(pm.numel());
            for q in flat(&pm) {
                let p = q / scale;
                if p.is_nan() || !(0.0..=1.0).contains(&p) {
                    return Err(err(
                        format!("{name}: probabilities must be between 0 and {scale}."),
                        format!("{name}: احتمال‌ها باید بین ۰ و {scale} باشند."),
                    ));
                }
                out.push(p);
            }
            (out, pm.rows(), pm.cols())
        }
    };
    if red == Reduce::All || (is_vector(&xm) && args.len() < 3) {
        // هم‌شکل p
        return Ok(Value::Double(Matrix::try_full(pr, pc, 0.0).map(
            |mut m| {
                for (k, v) in quantiles_of(&flat(&xm), &probs).into_iter().enumerate() {
                    m.set_linear(k, v);
                }
                m
            },
        )?));
    }
    let np = probs.len();
    Ok(Value::Double(match red {
        Reduce::Cols => {
            let mut out = Matrix::try_full(np, xm.cols(), 0.0)?;
            for c in 0..xm.cols() {
                for (k, v) in quantiles_of(&column(&xm, c), &probs)
                    .into_iter()
                    .enumerate()
                {
                    out.set(k, c, v);
                }
            }
            out
        }
        _ => {
            let mut out = Matrix::try_full(xm.rows(), np, 0.0)?;
            for r in 0..xm.rows() {
                let row: Vec<f64> = (0..xm.cols()).map(|c| xm.get(r, c)).collect();
                for (k, v) in quantiles_of(&row, &probs).into_iter().enumerate() {
                    out.set(r, k, v);
                }
            }
            out
        }
    }))
}

/// iqr = Q3 − Q1.
fn bi_iqr(args: &[Value], _n: usize) -> Result<Value, McError> {
    let m = need_matrix(args, 0, "iqr")?;
    let red = opt_reduce(args, 1, "iqr")?;
    reduce_all(&m, red, |v| {
        let s = sorted_finite(v);
        if s.is_empty() {
            f64::NAN
        } else {
            quantile_sorted(&s, 0.75) - quantile_sorted(&s, 0.25)
        }
    })
}

// ---------- گشتاورها / مد / پراکندگی ----------

/// skewness / kurtosis با تصحیح سوگیری پیش‌فرض متلب (flag=0).
fn moment_stat(args: &[Value], name: &str, kurt: bool) -> Result<Value, McError> {
    let m = need_matrix(args, 0, name)?;
    let mut flag1 = false;
    let mut red = Reduce::Cols;
    let mut omit = false;
    for i in 1..args.len() {
        match &args[i] {
            Value::Char(s) if s == "omitnan" => omit = true,
            Value::Char(s) if s == "includenan" => omit = false,
            Value::Char(s) if s == "all" => red = Reduce::All,
            Value::Char(s) => {
                return Err(unsupported(
                    format!("{name}: the option '{s}' is not supported."),
                    format!("{name}: گزینهٔ «{s}» پشتیبانی نمی‌شود."),
                ))
            }
            _ => {
                let v = need_scalar(args, i, name)?;
                if i == 1 {
                    if v != 0.0 && v != 1.0 {
                        return Err(bad_arg(
                            name,
                            "flag must be 0 or 1.",
                            "flag باید ۰ یا ۱ باشد.",
                        ));
                    }
                    flag1 = v == 1.0;
                } else {
                    red = reduce_from_dim(v, name)?;
                }
            }
        }
    }
    let min_n = if kurt { 4 } else { 3 };
    reduce_all(&m, red, |v| {
        let data: Vec<f64> = if omit {
            v.iter().copied().filter(|x| !x.is_nan()).collect()
        } else {
            v.to_vec()
        };
        let n = data.len();
        if n < min_n || data.iter().any(|x| x.is_nan()) {
            return f64::NAN;
        }
        let nf = n as f64;
        let mu = mean_of(&data);
        let m2 = data.iter().map(|x| (x - mu).powi(2)).sum::<f64>() / nf;
        if m2 == 0.0 {
            return f64::NAN;
        }
        if kurt {
            if flag1 {
                let m4 = data.iter().map(|x| (x - mu).powi(4)).sum::<f64>() / nf;
                m4 / (m2 * m2) - 3.0
            } else {
                let s = (m2 * nf / (nf - 1.0)).sqrt();
                let sum4 = data.iter().map(|x| ((x - mu) / s).powi(4)).sum::<f64>();
                nf * (nf + 1.0) / ((nf - 1.0) * (nf - 2.0) * (nf - 3.0)) * sum4
                    - 3.0 * (nf - 1.0).powi(2) / ((nf - 2.0) * (nf - 3.0))
            }
        } else {
            let m3 = data.iter().map(|x| (x - mu).powi(3)).sum::<f64>() / nf;
            if flag1 {
                m3 / (m2 * m2).sqrt()
            } else {
                let s = (m2 * nf / (nf - 1.0)).sqrt();
                let sum3 = data.iter().map(|x| ((x - mu) / s).powi(3)).sum::<f64>();
                nf / ((nf - 1.0) * (nf - 2.0)) * sum3
            }
        }
    })
}

/// پرقاعده‌تکرارترین مقدار یک بردار: مساوی‌ها → کوچک‌ترین؛ NaN حذف می‌شود
/// (همه NaN → NaN با فراوانی تعداد NaN — رفتار متلب).
fn mode_run(v: &[f64]) -> (f64, f64) {
    let s = sorted_finite(v);
    if s.is_empty() {
        return (f64::NAN, v.len() as f64);
    }
    let mut best = s[0];
    let mut best_n = 0usize;
    let mut cur = s[0];
    let mut cur_n = 0usize;
    for &x in &s {
        if x == cur {
            cur_n += 1;
        } else {
            if cur_n > best_n {
                best_n = cur_n;
                best = cur;
            }
            cur = x;
            cur_n = 1;
        }
    }
    if cur_n > best_n {
        best_n = cur_n;
        best = cur;
    }
    (best, best_n as f64)
}

/// mode: (مقادیر، فراوانی‌ها) — ماتریس در طول ستون‌ها.
fn mode_impl(args: &[Value], name: &str) -> Result<(Value, Value), McError> {
    let m = need_matrix(args, 0, name)?;
    let red = opt_reduce(args, 1, name)?;
    let cols = red != Reduce::Rows;
    let single = red == Reduce::All || (is_vector(&m) && (cols || m.rows() == 1));
    let (r, c) = if single {
        (1, 1)
    } else if cols {
        (1, m.cols())
    } else {
        (m.rows(), 1)
    };
    let mut mv = Matrix::try_full(r, c, 0.0)?;
    let mut fv = Matrix::try_full(r, c, 0.0)?;
    for k in 0..r * c {
        let v: Vec<f64> = if single {
            flat(&m)
        } else if cols {
            column(&m, k)
        } else {
            (0..m.cols()).map(|j| m.get(k, j)).collect()
        };
        let (a, b) = mode_run(&v);
        mv.set_linear(k, a);
        fv.set_linear(k, b);
    }
    Ok((Value::Double(mv), Value::Double(fv)))
}

fn mode_multi(args: &[Value], nargout: usize) -> Result<Vec<Value>, McError> {
    if nargout == 0 || nargout > 2 {
        return Err(too_many_outputs("mode", 2));
    }
    let (m, f) = mode_impl(args, "mode")?;
    Ok(vec![m, f].into_iter().take(nargout).collect())
}

/// range (max − min) و mad (انحراف مطلق میانگین/میانه) — NaN حذف می‌شود (رفتار متلب).
fn spread(args: &[Value], name: &str, kind: u8) -> Result<Value, McError> {
    let m = need_matrix(args, 0, name)?;
    let mut median = false;
    let mut red = Reduce::Cols;
    for i in 1..args.len() {
        match &args[i] {
            Value::Char(_) => red = opt_reduce(args, i, name)?,
            _ => {
                let v = need_scalar(args, i, name)?;
                if i == 1 && kind == 1 {
                    if v != 0.0 && v != 1.0 {
                        return Err(bad_arg(
                            name,
                            "flag must be 0 or 1.",
                            "flag باید ۰ یا ۱ باشد.",
                        ));
                    }
                    median = v == 1.0;
                } else {
                    red = reduce_from_dim(v, name)?;
                }
            }
        }
    }
    if args.len() > 2 {
        return Err(bad_arg(
            name,
            "at most two arguments are supported.",
            "حداکثر دو آرگومان پشتیبانی می‌شود.",
        ));
    }
    reduce_all(&m, red, |v| {
        let fin = sorted_finite(v);
        if fin.is_empty() {
            return f64::NAN;
        }
        if kind == 0 {
            fin[fin.len() - 1] - fin[0]
        } else {
            let c = if median {
                quantile_sorted(&fin, 0.5)
            } else {
                mean_of(&fin)
            };
            fin.iter().map(|x| (x - c).abs()).sum::<f64>() / fin.len() as f64
        }
    })
}

/// zscore = (x − mean)/std (n−1) در طول ستون‌ها؛ 'omitnan' NaNها را کنار می‌گذارد.
fn bi_zscore(args: &[Value], _n: usize) -> Result<Value, McError> {
    const NAME: &str = "zscore";
    let m = need_matrix(args, 0, NAME)?;
    let mut omit = false;
    let mut red = Reduce::Cols;
    let mut n1 = true;
    for i in 1..args.len() {
        match &args[i] {
            Value::Char(s) if s == "omitnan" => omit = true,
            Value::Char(s) if s == "includenan" => omit = false,
            Value::Char(_) => red = opt_reduce(args, i, NAME)?,
            _ => {
                let v = need_scalar(args, i, NAME)?;
                if i == 1 {
                    n1 = v == 0.0;
                } else {
                    red = reduce_from_dim(v, NAME)?;
                }
            }
        }
    }
    if m.numel() == 0 {
        return Ok(Value::Double(m));
    }
    let cols = red != Reduce::Rows;
    let mut out = Matrix::try_full(m.rows(), m.cols(), 0.0)?;
    // شمار سطرها بیرون از بسته‌ها گرفته می‌شود تا `m` move نشود
    let nr = m.rows();
    let groups: Vec<Vec<usize>> = if red == Reduce::All {
        vec![(0..m.numel()).collect()]
    } else if cols {
        (0..m.cols())
            .map(|c| (0..nr).map(move |r| r + c * nr).collect())
            .collect()
    } else {
        (0..m.rows())
            .map(|r| (0..m.cols()).map(move |c| r + c * nr).collect())
            .collect()
    };
    for idx in groups {
        let v: Vec<f64> = idx.iter().map(|&k| m.get_linear(k)).collect();
        for (k, z) in zscore_col(&v, omit, n1).into_iter().enumerate() {
            out.set_linear(idx[k], z);
        }
    }
    Ok(Value::Double(out))
}

fn zscore_col(v: &[f64], omit: bool, n1: bool) -> Vec<f64> {
    let fin: Vec<f64> = v.iter().copied().filter(|x| !x.is_nan()).collect();
    let mu = mean_of(&fin);
    let n = fin.len();
    let denom = if n1 { n.saturating_sub(1) } else { n } as f64;
    let var = fin.iter().map(|x| (x - mu).powi(2)).sum::<f64>() / denom;
    let s = var.sqrt();
    v.iter()
        .map(|x| {
            if x.is_nan() && !omit {
                f64::NAN
            } else {
                (x - mu) / s
            }
        })
        .collect()
}

// ---------- توزیع‌ها ----------

/// عنصری روی آرگومان‌های عددی با گسترش اسکالر (شکل اولین آرگومان غیراسکالر).
fn dist_map(
    args: &[Value],
    name: &str,
    nreq: usize,
    f: impl Fn(&[f64]) -> f64,
) -> Result<Value, McError> {
    if args.len() < nreq {
        return Err(bad_arg(
            name,
            &format!("needs {nreq} numeric arguments (later ones may be omitted)."),
            &format!("به {nreq} آرگومان عددی نیاز دارد (آخرین‌ها را می‌توان حذف کرد)."),
        ));
    }
    let mut mats = Vec::new();
    for a in args {
        mats.push(matrix_of(a, name)?);
    }
    let mut shape = (1, 1);
    for m in &mats {
        if !m.is_scalar() {
            shape = (m.rows(), m.cols());
        }
    }
    if mats
        .iter()
        .any(|m| !m.is_scalar() && (m.rows(), m.cols()) != shape)
    {
        return Err(bad_arg(
            name,
            "arguments must be scalars or arrays of the same size.",
            "آرگومان‌ها باید اسکالر یا آرایه‌های هم‌اندازه باشند.",
        ));
    }
    let mut out = Matrix::try_full(shape.0, shape.1, 0.0)?;
    for k in 0..shape.0 * shape.1 {
        let vals: Vec<f64> = mats
            .iter()
            .map(|m| {
                if m.is_scalar() {
                    m.get(0, 0)
                } else {
                    m.get_linear(k)
                }
            })
            .collect();
        out.set_linear(k, f(&vals));
    }
    Ok(Value::Double(out))
}

fn norm_pdf(x: f64, mu: f64, sg: f64) -> f64 {
    if sg.is_nan() || sg <= 0.0 {
        return f64::NAN;
    }
    let z = (x - mu) / sg;
    (-0.5 * z * z).exp() / (sg * 2.5066282746310002)
}

fn norm_cdf_arg(x: f64, mu: f64, sg: f64) -> f64 {
    if sg.is_nan() || sg <= 0.0 {
        return f64::NAN;
    }
    norm_cdf((x - mu) / sg)
}

fn norm_inv_arg(p: f64, mu: f64, sg: f64) -> f64 {
    if p.is_nan() || !(0.0..=1.0).contains(&p) || sg.is_nan() || sg <= 0.0 {
        return f64::NAN;
    }
    if p == 0.0 {
        return f64::NEG_INFINITY;
    }
    if p == 1.0 {
        return f64::INFINITY;
    }
    mu + sg * norm_inv_std(p)
}

/// وارون Φ استاندارد: تقریب Acklam + دو گام هالی با erfc (دقت ≈ ۱e-۱۵)؛
/// دم پایین با تقارن محاسبه می‌شود تا ارقام کوچک p حفظ شود.
fn norm_inv_std(p: f64) -> f64 {
    const A: [f64; 6] = [
        -3.969683028665376e+01,
        2.209460984245205e+02,
        -2.759285104469687e+02,
        1.383_577_518_672_69e2,
        -3.066479806614716e+01,
        2.506628277459239e+00,
    ];
    const B: [f64; 5] = [
        -5.447609879822406e+01,
        1.615858368580409e+02,
        -1.556989798598866e+02,
        6.680131188771972e+01,
        -1.328068155288572e+01,
    ];
    const C: [f64; 6] = [
        -7.784894002430293e-03,
        -3.223964580411365e-01,
        -2.400758277161838e+00,
        -2.549732539343734e+00,
        4.374664141464968e+00,
        2.938163982698783e+00,
    ];
    const D: [f64; 4] = [
        7.784695709041462e-03,
        3.224671290700398e-01,
        2.445134137142996e+00,
        3.754408661907416e+00,
    ];
    let (q, neg) = if p < 0.5 { (p, true) } else { (1.0 - p, false) };
    let mut x = if q < 0.02425 {
        let r = (-2.0 * q.ln()).sqrt();
        (((((C[0] * r + C[1]) * r + C[2]) * r + C[3]) * r + C[4]) * r + C[5])
            / ((((D[0] * r + D[1]) * r + D[2]) * r + D[3]) * r + 1.0)
    } else {
        let h = q - 0.5;
        let r = h * h;
        (((((A[0] * r + A[1]) * r + A[2]) * r + A[3]) * r + A[4]) * r + A[5]) * h
            / (((((B[0] * r + B[1]) * r + B[2]) * r + B[3]) * r + B[4]) * r + 1.0)
    };
    for _ in 0..2 {
        let e = 0.5 * crate::registry_t60_util::erfc(-x / std::f64::consts::SQRT_2) - q;
        let pdf = 0.3989422804014327 * (-0.5 * x * x).exp();
        if pdf > 0.0 {
            let u = e / pdf;
            x -= u / (1.0 + 0.5 * x * u);
        }
    }
    if neg {
        x
    } else {
        -x
    }
}

/// ln Γ(x) — Lanczos (g=7)؛ بازتاب برای x < ½.
fn lgamma(x: f64) -> f64 {
    const C: [f64; 9] = [
        0.999_999_999_999_809_9,
        676.5203681218851,
        -1259.1392167224028,
        771.323_428_777_653_1,
        -176.615_029_162_140_6,
        12.507343278686905,
        -0.13857109526572012,
        9.984_369_578_019_572e-6,
        1.5056327351493116e-7,
    ];
    let pi = std::f64::consts::PI;
    if x.is_nan() {
        return x;
    }
    if x < 0.5 {
        let s = (pi * x).sin();
        if s == 0.0 {
            return f64::INFINITY;
        }
        (pi / s).abs().ln() - lgamma(1.0 - x)
    } else {
        let y = x - 1.0;
        let mut a = C[0];
        let t = y + 7.5;
        for (i, &ci) in C.iter().enumerate().take(9).skip(1) {
            a += ci / (y + i as f64);
        }
        0.5 * (2.0 * pi).ln() + (y + 0.5) * t.ln() - t + a.ln()
    }
}

/// کسر ادامه‌دار بتا (Numerical Recipes، Lentz اصلاح‌شده).
fn betacf(a: f64, b: f64, x: f64) -> f64 {
    const FPMIN: f64 = 1e-300;
    let qab = a + b;
    let qap = a + 1.0;
    let qam = a - 1.0;
    let mut c = 1.0;
    let mut d = 1.0 - qab * x / qap;
    if d.abs() < FPMIN {
        d = FPMIN;
    }
    d = 1.0 / d;
    let mut h = d;
    for m in 1..400 {
        let m = m as f64;
        let m2 = 2.0 * m;
        let aa = m * (b - m) * x / ((qam + m2) * (a + m2));
        d = 1.0 + aa * d;
        if d.abs() < FPMIN {
            d = FPMIN;
        }
        c = 1.0 + aa / c;
        if c.abs() < FPMIN {
            c = FPMIN;
        }
        d = 1.0 / d;
        h *= d * c;
        let aa = -(a + m) * (qab + m) * x / ((a + m2) * (qap + m2));
        d = 1.0 + aa * d;
        if d.abs() < FPMIN {
            d = FPMIN;
        }
        c = 1.0 + aa / c;
        if c.abs() < FPMIN {
            c = FPMIN;
        }
        d = 1.0 / d;
        let del = d * c;
        h *= del;
        if (del - 1.0).abs() < 1e-16 {
            break;
        }
    }
    h
}

/// بتای ناقص منظم I_x(a,b) — دقت ≈ ۱e-۱۴ نسبی (خودِ مقدار کوچک مستقیم محاسبه می‌شود).
fn betainc(a: f64, b: f64, x: f64) -> f64 {
    if a.is_nan() || b.is_nan() || x.is_nan() || a <= 0.0 || b <= 0.0 {
        return f64::NAN;
    }
    if x <= 0.0 {
        return 0.0;
    }
    if x >= 1.0 {
        return 1.0;
    }
    let bt = (lgamma(a + b) - lgamma(a) - lgamma(b) + a * x.ln() + b * (1.0 - x).ln()).exp();
    if x < (a + 1.0) / (a + b + 2.0) {
        bt * betacf(a, b, x) / a
    } else {
        1.0 - bt * betacf(b, a, 1.0 - x) / b
    }
}

fn t_pdf(x: f64, nu: f64) -> f64 {
    if x.is_nan() || nu.is_nan() || nu <= 0.0 {
        return f64::NAN;
    }
    if x.is_infinite() {
        return 0.0;
    }
    let t1 = (nu + 1.0) / 2.0;
    ((lgamma(t1) - lgamma(nu / 2.0))
        - 0.5 * (nu * std::f64::consts::PI).ln()
        - t1 * (1.0 + x * x / nu).ln())
    .exp()
}

/// جرم دم بالا: P(T > |t|) = ½·I_{ν/(ν+t²)}(ν/2, ½).
fn t_tail(t: f64, nu: f64) -> f64 {
    if t.is_nan() || nu.is_nan() || nu <= 0.0 {
        return f64::NAN;
    }
    if t.is_infinite() {
        return 0.0;
    }
    if t == 0.0 {
        return 0.5;
    }
    // I_x(a,b) با x = ν/(ν+t²)، a = ν/2، b = ½ — ترتیب درست آرگومان‌ها
    0.5 * betainc(nu / 2.0, 0.5, nu / (nu + t * t))
}

fn t_cdf(x: f64, nu: f64) -> f64 {
    if x.is_nan() || nu.is_nan() || nu <= 0.0 {
        return f64::NAN;
    }
    if x == f64::INFINITY {
        return 1.0;
    }
    if x == f64::NEG_INFINITY {
        return 0.0;
    }
    let tail = t_tail(x, nu);
    if x > 0.0 {
        1.0 - tail
    } else {
        tail
    }
}

/// وارون CDF تی‌بودا (ν>0): براکت‌بندی + نیوتن حفاظت‌شده روی ln(دم).
fn t_inv(p: f64, nu: f64) -> f64 {
    if p.is_nan() || nu.is_nan() || nu <= 0.0 || !(0.0..=1.0).contains(&p) {
        return f64::NAN;
    }
    if p == 0.0 {
        return f64::NEG_INFINITY;
    }
    if p == 1.0 {
        return f64::INFINITY;
    }
    if p == 0.5 {
        return 0.0;
    }
    if p < 0.5 {
        return -t_inv(1.0 - p, nu);
    }
    let target = 1.0 - p;
    let mut lo = 0.0;
    let mut hi = 1.0;
    while t_tail(hi, nu) > target && hi < 1e300 {
        hi *= 4.0;
    }
    let mut x = hi;
    for _ in 0..200 {
        let tl = t_tail(x, nu);
        let pdf = t_pdf(x, nu);
        let f = tl.ln() - target.ln();
        if f < 0.0 {
            hi = x;
        } else {
            lo = x;
        }
        let mut nxt = if tl > 0.0 && pdf > 0.0 {
            x + f * tl / pdf
        } else {
            f64::NAN
        };
        // گام همگرا (nxt == x == لبهٔ بازه) هم مجاز — با شرط اکید، گام صفرِ
        // نیوتن رد می‌شد و نقطهٔ میانی دوگانیِ ۳e-۸ دور از ریشه برمی‌گشت
        if !(nxt >= lo && nxt <= hi) {
            nxt = 0.5 * (lo + hi);
        }
        let done = f.abs() < 1e-15 || (nxt - x).abs() <= 1e-15 * x.abs().max(1.0);
        x = nxt;
        if done {
            break;
        }
    }
    x
}

// ---------- ttest ----------

/// [h, p, ci, stats] = ttest(x, m | y, 'Alpha', a, 'Tail', t) — یک‌نمونه‌ای یا جفت‌شده.
fn ttest_outputs(args: &[Value], nargout: usize) -> Result<Vec<Value>, McError> {
    const NAME: &str = "ttest";
    if nargout == 0 || nargout > 4 {
        return Err(too_many_outputs(NAME, 4));
    }
    let xm = need_matrix(args, 0, NAME)?;
    if !is_vector(&xm) {
        return Err(bad_arg(
            NAME,
            "x must be a vector (test each column separately).",
            "x باید بردار باشد (هر ستون را جداگانه بیازمایید).",
        ));
    }
    let xs = flat(&xm);
    let mut d = xs.clone();
    let mut i = 1;
    match args.get(1) {
        None | Some(Value::Char(_)) => {}
        Some(_) => {
            let ym = matrix_of(&args[1], NAME)?;
            let ys = flat(&ym);
            if ym.is_scalar() {
                let mv = ym.get(0, 0);
                for v in d.iter_mut() {
                    *v -= mv;
                }
            } else if is_vector(&ym) && ys.len() == xs.len() {
                for (a, b) in d.iter_mut().zip(&ys) {
                    *a -= b;
                }
            } else {
                return Err(bad_arg(
                    NAME,
                    "the second argument must be a scalar mean or a vector of the same length as x.",
                    "آرگومان دوم باید میانگین اسکالر یا برداری هم‌طول x باشد.",
                ));
            }
            i = 2;
        }
    }
    let mut alpha = 0.05;
    let mut left = false;
    let mut right = false;
    while i < args.len() {
        if i + 1 >= args.len() {
            return Err(bad_arg(
                NAME,
                "options must come as 'Name', VALUE pairs ('Alpha', 'Tail').",
                "گزینه‌ها باید جفت «Name»، VALUE بیایند («Alpha»، «Tail»).",
            ));
        }
        let key = need_char(args, i, NAME)?;
        match key.as_str() {
            "Alpha" => alpha = need_scalar(args, i + 1, NAME)?,
            "Tail" => match need_char(args, i + 1, NAME)?.as_str() {
                "both" => {}
                "left" => left = true,
                "right" => right = true,
                other => {
                    return Err(unsupported(
                        format!("ttest: Tail must be 'both', 'left' or 'right', got '{other}'."),
                        format!(
                            "ttest: Tail باید «both»، «left» یا «right» باشد؛ «{other}» دریافت شد."
                        ),
                    ))
                }
            },
            "Dim" => {}
            other => {
                return Err(unsupported(
                    format!(
                        "ttest: the option '{other}' is not supported (use 'Alpha' or 'Tail')."
                    ),
                    format!(
                    "ttest: گزینهٔ «{other}» پشتیبانی نمی‌شود (از «Alpha» یا «Tail» استفاده کنید)."
                ),
                ))
            }
        }
        i += 2;
    }
    if alpha.is_nan() || alpha <= 0.0 || alpha >= 1.0 {
        return Err(bad_arg(
            NAME,
            "Alpha must be between 0 and 1.",
            "Alpha باید بین ۰ و ۱ باشد.",
        ));
    }
    // مشاهدات NaN حذف می‌شوند (رفتار متلب)
    let d: Vec<f64> = d.into_iter().filter(|v| !v.is_nan()).collect();
    let n = d.len();
    let nf = n as f64;
    let mean = mean_of(&d);
    let sd = if n >= 2 {
        (d.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / (nf - 1.0)).sqrt()
    } else {
        f64::NAN
    };
    let df = nf - 1.0;
    // مرکز فاصلهٔ اطمینان: متلب CI را روی میانگینِ نمونه می‌بندد نه روی
    // x̄ − m (برای جفت‌شده روی میانگین تفاوت‌ها) — آمارهٔ t روی d می‌ماند
    let center = if n == xs.len()
        && d.len() == xs.len()
        && args
            .get(1)
            .is_some_and(|v| matches!(v, Value::Double(m) if m.is_scalar()))
    {
        mean_of(
            &xs.iter()
                .copied()
                .filter(|v| !v.is_nan())
                .collect::<Vec<_>>(),
        )
    } else {
        mean
    };
    let half_sd = sd / nf.sqrt();
    let t = mean / half_sd;
    let tail_abs = t_tail(t.abs(), df);
    let p = if left {
        if t <= 0.0 {
            tail_abs
        } else {
            1.0 - tail_abs
        }
    } else if right {
        if t >= 0.0 {
            tail_abs
        } else {
            1.0 - tail_abs
        }
    } else {
        2.0 * tail_abs
    };
    let crit = if left || right {
        t_inv(1.0 - alpha, df)
    } else {
        t_inv(1.0 - alpha / 2.0, df)
    };
    let half = crit * half_sd;
    let (lo, hi) = if left {
        (f64::NEG_INFINITY, center + half)
    } else if right {
        (center - half, f64::INFINITY)
    } else {
        (center - half, center + half)
    };
    let h = p < alpha;
    let outs = vec![
        Value::Double(Matrix::scalar(if h { 1.0 } else { 0.0 }).as_logical()),
        scalar_val(p),
        Value::Double(Matrix::from_columns(1, 2, vec![lo, hi])),
        st(vec![
            ("tstat", scalar_val(t)),
            ("df", scalar_val(df)),
            ("sd", scalar_val(sd)),
            ("mean", scalar_val(center)),
        ]),
    ];
    Ok(outs.into_iter().take(nargout).collect())
}

// ---------- anova1 ----------

/// [p, tbl, stats] = anova1(y, group, displayopt) — ANOVA یک‌عاملی.
/// tbl = سلول ۶×۴ ستونی (۲۴ خانه): ستون‌ها Source/SS/df/MS/F/Prob>F و
/// Groups/Error/Total؛ F و p به‌صورت رشتهٔ قالب‌شده (p کوچک → '<0.0001').
fn anova1_outputs(args: &[Value], nargout: usize) -> Result<Vec<Value>, McError> {
    const NAME: &str = "anova1";
    if nargout == 0 || nargout > 3 {
        return Err(too_many_outputs(NAME, 3));
    }
    if args.len() > 3 {
        return Err(bad_arg(
            NAME,
            "at most three arguments (y, group, displayopt) are supported.",
            "حداکثر سه آرگومان (y، group، displayopt) پشتیبانی می‌شود.",
        ));
    }
    let ym = need_matrix(args, 0, NAME)?;
    let mut groups: Vec<Vec<f64>> = Vec::new();
    let mut labels: Vec<String> = Vec::new();
    match args.get(1) {
        None => {}
        Some(Value::Double(m)) if m.is_empty() => {}
        Some(_) => {
            if !is_vector(&ym) {
                return Err(bad_arg(
                    NAME,
                    "with a group vector, y must be a vector.",
                    "با بردار گروه، y باید بردار باشد.",
                ));
            }
            let g = need_vector(args, 1, NAME)?;
            if g.len() != ym.numel() {
                return Err(bad_arg(
                    NAME,
                    "group must have the same length as y.",
                    "group باید هم‌طول y باشد.",
                ));
            }
            let ys = flat(&ym);
            let mut labs = g.clone();
            labs.sort_by(cmp_f);
            labs.dedup();
            for lab in labs {
                let members: Vec<f64> = ys
                    .iter()
                    .zip(&g)
                    .filter(|(_, l)| **l == lab)
                    .map(|(y, _)| *y)
                    .filter(|y| !y.is_nan())
                    .collect();
                groups.push(members);
                labels.push(format!("{lab}"));
            }
        }
    }
    if groups.is_empty() {
        for c in 0..ym.cols() {
            groups.push(column(&ym, c).into_iter().filter(|y| !y.is_nan()).collect());
        }
        labels = (1..=groups.len()).map(|i| i.to_string()).collect();
    }
    let keep: Vec<usize> = (0..groups.len())
        .filter(|&k| !groups[k].is_empty())
        .collect();
    groups = keep.iter().map(|&k| groups[k].clone()).collect();
    labels = keep.iter().map(|&k| labels[k].clone()).collect();
    let means: Vec<f64> = groups.iter().map(|g| mean_of(g)).collect();
    let counts: Vec<f64> = groups.iter().map(|g| g.len() as f64).collect();
    let ntot: f64 = counts.iter().sum();
    let grand = groups
        .iter()
        .zip(&means)
        .map(|(g, m)| g.len() as f64 * m)
        .sum::<f64>()
        / ntot;
    let ss_g: f64 = counts
        .iter()
        .zip(&means)
        .map(|(&c, m)| c * (m - grand).powi(2))
        .sum();
    let ss_e: f64 = groups
        .iter()
        .zip(&means)
        .map(|(g, m)| g.iter().map(|x| (x - m).powi(2)).sum::<f64>())
        .sum();
    let ss_t = ss_g + ss_e;
    let df1 = counts.len() as f64 - 1.0;
    let df2 = ntot - counts.len() as f64;
    let msg = ss_g / df1;
    let mse = ss_e / df2;
    let f = msg / mse;
    // P(F > f) = I_x(a,b) با x = ν2/(ν2+ν1f)، a = ν2/2، b = ν1/2
    let p = betainc(df2 / 2.0, df1 / 2.0, df2 / (df2 + df1 * f));
    let sds: Vec<f64> = groups
        .iter()
        .zip(&means)
        .map(|(g, m)| {
            if g.len() >= 2 {
                (g.iter().map(|x| (x - m).powi(2)).sum::<f64>() / (g.len() as f64 - 1.0)).sqrt()
            } else {
                f64::NAN
            }
        })
        .collect();
    let k = groups.len();
    let emp = Value::Double(Matrix::full(0, 0, 0.0));
    let txt = |v: f64| {
        Value::Char(if v.is_nan() {
            "NaN".to_owned()
        } else {
            format!("{v:.4}")
        })
    };
    let ptxt = if p.is_nan() {
        Value::Char("NaN".to_owned())
    } else if p < 0.0001 {
        Value::Char("<0.0001".to_owned())
    } else {
        Value::Char(format!("{p:.4}"))
    };
    let cell = vec![
        Value::Char("Source".to_owned()),
        Value::Char("SS".to_owned()),
        Value::Char("df".to_owned()),
        Value::Char("MS".to_owned()),
        Value::Char("F".to_owned()),
        Value::Char("Prob>F".to_owned()),
        Value::Char("Groups".to_owned()),
        scalar_val(ss_g),
        scalar_val(df1),
        scalar_val(msg),
        txt(f),
        ptxt,
        Value::Char("Error".to_owned()),
        scalar_val(ss_e),
        scalar_val(df2),
        scalar_val(mse),
        emp.clone(),
        emp.clone(),
        Value::Char("Total".to_owned()),
        scalar_val(ss_t),
        scalar_val(df1 + df2),
        emp.clone(),
        emp.clone(),
        emp,
    ];
    let empty_means = Matrix::try_full(1, k, 0.0)?;
    let mut means_m = empty_means.clone();
    let mut sd_m = empty_means;
    for i in 0..k {
        means_m.set(0, i, means[i]);
        sd_m.set(0, i, sds[i]);
    }
    let stats = st(vec![
        ("fstat", scalar_val(f)),
        ("df", row_value(vec![df1, df2])),
        ("means", Value::Double(means_m)),
        ("s", Value::Double(sd_m)),
        (
            "gnames",
            Value::List(labels.into_iter().map(Value::Char).collect()),
        ),
    ]);
    let outs = vec![scalar_val(p), Value::List(cell), stats];
    Ok(outs.into_iter().take(nargout).collect())
}

// ---------- corrcoef (چندخروجی) ----------

/// [r, p] = corrcoef(x) / corrcoef(x, y) — پیرسون + p-مقدار (t با n−۲ درجه).
/// NaN در هر جفت → r و p همان جفت NaN (Rows='all' متلب).
fn corrcoef_outputs(args: &[Value], nargout: usize) -> Result<Vec<Value>, McError> {
    const NAME: &str = "corrcoef";
    if nargout == 0 || nargout > 2 {
        return Err(too_many_outputs(NAME, 2));
    }
    let xm = need_matrix(args, 0, NAME)?;
    let mut cols: Vec<Vec<f64>> = (0..xm.cols()).map(|c| column(&xm, c)).collect();
    if xm.rows() == 1 {
        cols = vec![flat(&xm)];
    }
    match args.get(1) {
        None => {}
        Some(Value::Double(m)) if m.is_empty() => {}
        Some(_) => {
            let ym = matrix_of(&args[1], NAME)?;
            let mut yc: Vec<Vec<f64>> = (0..ym.cols()).map(|c| column(&ym, c)).collect();
            if ym.rows() == 1 {
                yc = vec![flat(&ym)];
            }
            let rows = cols.first().map(Vec::len).unwrap_or(0);
            if yc.first().map(Vec::len) != Some(rows) {
                return Err(bad_arg(
                    NAME,
                    "x and y must have the same number of rows.",
                    "x و y باید تعداد سطر برابر داشته باشند.",
                ));
            }
            cols.extend(yc);
        }
    }
    let n = cols.first().map(Vec::len).unwrap_or(0);
    let k = cols.len();
    if k == 0 {
        return Ok(vec![Value::Double(Matrix::full(0, 0, 0.0)); nargout]);
    }
    let mut r = Matrix::try_full(k, k, 0.0)?;
    let mut p = Matrix::try_full(k, k, 0.0)?;
    for i in 0..k {
        for j in 0..k {
            let nan = cols[i].iter().chain(&cols[j]).any(|x| x.is_nan());
            let rij = if nan {
                f64::NAN
            } else if i == j {
                1.0
            } else {
                let mx = mean_of(&cols[i]);
                let my = mean_of(&cols[j]);
                let sxy: f64 = cols[i]
                    .iter()
                    .zip(&cols[j])
                    .map(|(a, b)| (a - mx) * (b - my))
                    .sum();
                let sxx: f64 = cols[i].iter().map(|a| (a - mx).powi(2)).sum();
                let syy: f64 = cols[j].iter().map(|b| (b - my).powi(2)).sum();
                sxy / (sxx * syy).sqrt()
            };
            let pval = if rij.is_nan() || n < 3 {
                f64::NAN
            } else if rij.abs() >= 1.0 {
                0.0
            } else {
                let tval = rij.abs() * ((n - 2) as f64 / (1.0 - rij * rij)).sqrt();
                2.0 * t_tail(tval, (n - 2) as f64)
            };
            r.set(i, j, rij);
            p.set(i, j, pval);
        }
    }
    Ok(vec![Value::Double(r), Value::Double(p)]
        .into_iter()
        .take(nargout)
        .collect())
}

// ---------- linprog ----------

/// ماتریس قید به‌صورت سطری (داخل حلگر) + سمت راست.
#[derive(Clone)]
struct Lin {
    rows: usize,
    cols: usize,
    d: Vec<f64>,
    rhs: Vec<f64>,
}

impl Lin {
    fn empty(cols: usize) -> Self {
        Lin {
            rows: 0,
            cols,
            d: Vec::new(),
            rhs: Vec::new(),
        }
    }

    fn at(&self, r: usize, c: usize) -> f64 {
        self.d[r * self.cols + c]
    }

    fn mul(&self, x: &[f64]) -> Vec<f64> {
        (0..self.rows)
            .map(|r| (0..self.cols).map(|c| self.at(r, c) * x[c]).sum())
            .collect()
    }

    fn tmul(&self, y: &[f64]) -> Vec<f64> {
        let mut out = vec![0.0; self.cols];
        for (r, &yr) in y.iter().enumerate().take(self.rows) {
            for (c, oc) in out.iter_mut().enumerate() {
                *oc += self.at(r, c) * yr;
            }
        }
        out
    }
}

fn is_empty_arg(v: Option<&Value>) -> bool {
    match v {
        None => true,
        Some(Value::Double(m)) => m.is_empty(),
        _ => false,
    }
}

fn parse_lin(
    args: &[Value],
    ia: usize,
    ib: usize,
    n: usize,
    name: &str,
    an: &str,
    bn: &str,
) -> Result<Lin, McError> {
    let (ea, eb) = (is_empty_arg(args.get(ia)), is_empty_arg(args.get(ib)));
    if ea != eb {
        return Err(bad_arg(
            name,
            &format!("{an} and {bn} must both be empty ([] or omitted) or both be given."),
            &format!("{an} و {bn} یا هر دو خالی ([] یا حذف‌شده) یا هر دو داده شوند."),
        ));
    }
    if ea {
        return Ok(Lin::empty(n));
    }
    let a = need_matrix(args, ia, name)?;
    if a.cols() != n {
        return Err(bad_arg(
            name,
            &format!("{an} must have {n} columns (one per variable)."),
            &format!("{an} باید {n} ستون داشته باشد (یکی برای هر متغیر)."),
        ));
    }
    let b = need_vector(args, ib, name)?;
    if b.len() != a.rows() {
        return Err(bad_arg(
            name,
            &format!(
                "{bn} must have {} elements (one per row of {an}).",
                a.rows()
            ),
            &format!(
                "{bn} باید {} عنصر داشته باشد (یکی برای هر سطر {an}).",
                a.rows()
            ),
        ));
    }
    if flat(&a).iter().chain(&b).any(|v| !v.is_finite()) {
        return Err(bad_arg(
            name,
            "A and b must contain only finite numbers.",
            "A و b باید فقط شامل اعداد متناهی باشند.",
        ));
    }
    let mut d = Vec::with_capacity(a.rows() * n);
    for r in 0..a.rows() {
        for c in 0..n {
            d.push(a.get(r, c));
        }
    }
    Ok(Lin {
        rows: a.rows(),
        cols: n,
        d,
        rhs: b,
    })
}

/// lb/ub: خالی → مقدار پیش‌فرض (−Inf/+Inf)؛ اسکالر → گسترش؛ بردار → طول n.
fn parse_bounds(
    args: &[Value],
    i: usize,
    n: usize,
    name: &str,
    which: &str,
    default: f64,
) -> Result<Vec<f64>, McError> {
    if is_empty_arg(args.get(i)) {
        budget::check_elements(n, 1)?;
        return Ok(vec![default; n]);
    }
    let m = matrix_of(&args[i], name)?;
    if m.is_scalar() {
        budget::check_elements(n, 1)?;
        return Ok(vec![m.get(0, 0); n]);
    }
    let v = flat(&m);
    if v.len() != n {
        return Err(bad_arg(
            name,
            &format!("{which} must be empty or have {n} elements."),
            &format!("{which} باید خالی یا {n} عنصری باشد."),
        ));
    }
    if v.iter().any(|x| x.is_nan()) {
        return Err(bad_arg(
            name,
            "Bounds must not contain NaN.",
            "کران‌ها نباید NaN داشته باشند.",
        ));
    }
    Ok(v)
}

/// حل دستگاه مربع با LU و پیوت جزئی — None اگر پیوت صفر شود.
fn lu_solve(mut a: Vec<f64>, dim: usize, b: &[f64]) -> Option<Vec<f64>> {
    let mut x = b.to_vec();
    for k in 0..dim {
        let mut piv = k;
        let mut best = a[k * dim + k].abs();
        for i in k + 1..dim {
            let v = a[i * dim + k].abs();
            if v > best {
                best = v;
                piv = i;
            }
        }
        if best <= 1e-300 {
            return None;
        }
        if piv != k {
            for j in 0..dim {
                a.swap(k * dim + j, piv * dim + j);
            }
            x.swap(k, piv);
        }
        let akk = a[k * dim + k];
        for i in k + 1..dim {
            let fct = a[i * dim + k] / akk;
            if fct != 0.0 {
                for j in k..dim {
                    a[i * dim + j] -= fct * a[k * dim + j];
                }
                x[i] -= fct * x[k];
            }
        }
    }
    for i in (0..dim).rev() {
        let mut s = x[i];
        for j in i + 1..dim {
            s -= a[i * dim + j] * x[j];
        }
        x[i] = s / a[i * dim + i];
    }
    Some(x)
}

/// وضعیت نقطهٔ داخلی اولیه-دوگانه (Mehrotra) برای LP با کرانه‌ها:
/// x آزاد در [l,u]، اسلک s ≥ 0 برای Ax ≤ b، y ≥ 0، ν (تساوی)، z ≥ 0 (کران پایین)،
/// w ≥ 0 (کران بالا). ایستایی: f + Aᵀy + Aeqᵀν − z + w = 0.
struct LpCtx<'a> {
    f: &'a [f64],
    a: &'a Lin,
    ae: &'a Lin,
    l: &'a [f64],
    u: &'a [f64],
    x: Vec<f64>,
    s: Vec<f64>,
    y: Vec<f64>,
    nu: Vec<f64>,
    z: Vec<f64>,
    w: Vec<f64>,
    lof: Vec<bool>,
    upf: Vec<bool>,
}

struct LpDir {
    dx: Vec<f64>,
    ds: Vec<f64>,
    dy: Vec<f64>,
    dnu: Vec<f64>,
    dz: Vec<f64>,
    dw: Vec<f64>,
}

impl<'a> LpCtx<'a> {
    fn n(&self) -> usize {
        self.f.len()
    }

    /// مانده‌ها: (Ax + s − b، Aeq x − beq، f + Aᵀy + Aeqᵀν − z + w).
    fn resid(&self) -> (Vec<f64>, Vec<f64>, Vec<f64>) {
        let aty = self.a.tmul(&self.y);
        let aety = self.ae.tmul(&self.nu);
        let rps: Vec<f64> = self
            .a
            .mul(&self.x)
            .iter()
            .zip(&self.s)
            .zip(&self.a.rhs)
            .map(|((&v, &s), &b)| v + s - b)
            .collect();
        let rpe: Vec<f64> = self
            .ae
            .mul(&self.x)
            .iter()
            .zip(&self.ae.rhs)
            .map(|(&v, &b)| v - b)
            .collect();
        let rd: Vec<f64> = (0..self.n())
            .map(|i| {
                self.f[i] + aty[i] + aety[i] - if self.lof[i] { self.z[i] } else { 0.0 }
                    + if self.upf[i] { self.w[i] } else { 0.0 }
            })
            .collect();
        (rps, rpe, rd)
    }

    /// جمله‌های مکمل جاری: (s∘y، (x−l)∘z، (u−x)∘w).
    fn comp(&self) -> (Vec<f64>, Vec<f64>, Vec<f64>) {
        let m = self.s.len();
        let rcs: Vec<f64> = (0..m).map(|i| self.s[i] * self.y[i]).collect();
        let rcz: Vec<f64> = (0..self.n())
            .map(|i| {
                if self.lof[i] {
                    (self.x[i] - self.l[i]) * self.z[i]
                } else {
                    0.0
                }
            })
            .collect();
        let rcw: Vec<f64> = (0..self.n())
            .map(|i| {
                if self.upf[i] {
                    (self.u[i] - self.x[i]) * self.w[i]
                } else {
                    0.0
                }
            })
            .collect();
        (rcs, rcz, rcw)
    }

    /// میانگین مکمل بودن μ.
    fn mu(&self) -> f64 {
        let (rcs, rcz, rcw) = self.comp();
        let mut cnt = 0.0;
        let mut sum = 0.0;
        for v in rcs.iter().chain(&rcz).chain(&rcw) {
            sum += v;
            cnt += 1.0;
        }
        if cnt > 0.0 {
            sum / cnt
        } else {
            0.0
        }
    }

    /// جهت نیوتن برای جمله‌های مکمل داده‌شده (None = دستگاه منفرد).
    fn step(&self, rcs: &[f64], rcz: &[f64], rcw: &[f64]) -> Option<LpDir> {
        let (rps, rpe, rd) = self.resid();
        let (n, m, p) = (self.n(), self.s.len(), self.nu.len());
        let dim = n + p;
        let g: Vec<f64> = (0..m)
            .map(|i| (self.y[i] * rps[i] - rcs[i]) / self.s[i])
            .collect();
        let atg = self.a.tmul(&g);
        let mut mat = vec![0.0; dim * dim];
        for i in 0..n {
            let e = if self.lof[i] {
                self.z[i] / (self.x[i] - self.l[i])
            } else {
                0.0
            } + if self.upf[i] {
                self.w[i] / (self.u[i] - self.x[i])
            } else {
                0.0
            };
            mat[i * dim + i] += e + 1e-10;
        }
        for k in 0..m {
            let dk = self.y[k] / self.s[k];
            for i in 0..n {
                let aki = self.a.at(k, i);
                if aki != 0.0 {
                    for j in 0..n {
                        mat[i * dim + j] += aki * dk * self.a.at(k, j);
                    }
                }
            }
        }
        for r in 0..p {
            for i in 0..n {
                let v = self.ae.at(r, i);
                mat[i * dim + n + r] += v;
                mat[(n + r) * dim + i] += v;
            }
            mat[(n + r) * dim + n + r] = -1e-10;
        }
        let mut rhs = vec![0.0; dim];
        for i in 0..n {
            let t = if self.lof[i] {
                rcz[i] / (self.x[i] - self.l[i])
            } else {
                0.0
            } - if self.upf[i] {
                rcw[i] / (self.u[i] - self.x[i])
            } else {
                0.0
            };
            rhs[i] = -rd[i] - atg[i] - t;
        }
        for r in 0..p {
            rhs[n + r] = -rpe[r];
        }
        let sol = lu_solve(mat, dim, &rhs)?;
        let dx = &sol[..n];
        let dnu = &sol[n..];
        let ds: Vec<f64> = self
            .a
            .mul(dx)
            .iter()
            .zip(&rps)
            .map(|(&v, &r)| -r - v)
            .collect();
        let dy: Vec<f64> = (0..m)
            .map(|i| (-rcs[i] - self.y[i] * ds[i]) / self.s[i])
            .collect();
        let dz: Vec<f64> = (0..n)
            .map(|i| {
                if self.lof[i] {
                    (-rcz[i] - self.z[i] * dx[i]) / (self.x[i] - self.l[i])
                } else {
                    0.0
                }
            })
            .collect();
        let dw: Vec<f64> = (0..n)
            .map(|i| {
                if self.upf[i] {
                    (-rcw[i] + self.w[i] * dx[i]) / (self.u[i] - self.x[i])
                } else {
                    0.0
                }
            })
            .collect();
        Some(LpDir {
            dx: dx.to_vec(),
            ds,
            dy,
            dnu: dnu.to_vec(),
            dz,
            dw,
        })
    }

    /// بزرگ‌ترین گام ممکن بدون خروج از مخروط‌های مثبت.
    fn ratio(&self, d: &LpDir) -> f64 {
        let mut best = f64::INFINITY;
        let mut t = |v: f64, dv: f64| {
            if dv < 0.0 {
                best = best.min(-v / dv);
            }
        };
        for i in 0..self.s.len() {
            t(self.s[i], d.ds[i]);
            t(self.y[i], d.dy[i]);
        }
        for i in 0..self.n() {
            if self.lof[i] {
                t(self.z[i], d.dz[i]);
                t(self.x[i] - self.l[i], d.dx[i]);
            }
            if self.upf[i] {
                t(self.w[i], d.dw[i]);
                t(self.u[i] - self.x[i], -d.dx[i]);
            }
        }
        best
    }
}

struct LpSol {
    flag: i32,
    iters: usize,
    x: Vec<f64>,
    y: Vec<f64>,
    nu: Vec<f64>,
    z: Vec<f64>,
    w: Vec<f64>,
}

/// حل min fᵀx s.t. Ax ≤ b، Aeq x = beq، l ≤ x ≤ u — پیش‌بین‌یاب/تصحیح‌دهندهٔ
/// Mehrotra با شروع غیرممکن. پرچم: ۱ بهینه، −۲ غیرممکن، −۳ نامحدود، ۰ حد تکرار.
fn lp_solve(f: &[f64], a: &Lin, ae: &Lin, l: &[f64], u: &[f64]) -> Result<LpSol, McError> {
    let n = f.len();
    let (m, p) = (a.rows, ae.rows);
    budget::check_elements((n + p).max(1), (n + p).max(1))?;
    budget::check_elements(n.max(1), n.max(1) * m.max(1))?;
    let lof: Vec<bool> = (0..n).map(|i| l[i].is_finite() && l[i] < u[i]).collect();
    let upf: Vec<bool> = (0..n).map(|i| u[i].is_finite() && l[i] < u[i]).collect();
    let x: Vec<f64> = (0..n)
        .map(|i| {
            // شروع اکیداً داخل کرانه‌ها — روی کرانه (مثل x=0 با l=0) تقسیمِ
            // مانع z/(x−l) بی‌نهایت می‌شود و حلگر NaN می‌دهد
            if l[i].is_finite() && u[i].is_finite() {
                0.5 * (l[i] + u[i])
            } else if l[i].is_finite() {
                l[i] + 1.0
            } else if u[i].is_finite() {
                u[i] - 1.0
            } else {
                0.0
            }
        })
        .collect();
    let s: Vec<f64> = a
        .mul(&x)
        .iter()
        .zip(&a.rhs)
        .map(|(&v, &b)| (b - v).max(1.0))
        .collect();
    let mut ctx = LpCtx {
        f,
        a,
        ae,
        l,
        u,
        x,
        s,
        y: vec![1.0; m],
        nu: vec![0.0; p],
        z: vec![1.0; n],
        w: vec![1.0; n],
        lof,
        upf,
    };
    for i in 0..n {
        if !ctx.lof[i] {
            ctx.z[i] = 0.0;
        }
        if !ctx.upf[i] {
            ctx.w[i] = 0.0;
        }
    }
    let sc_p = 1.0
        + a.rhs
            .iter()
            .chain(&ae.rhs)
            .fold(0.0, |acc: f64, v: &f64| acc.max(v.abs()));
    let sc_d = 1.0 + f.iter().fold(0.0, |acc: f64, v: &f64| acc.max(v.abs()));
    let mut flag = 0;
    let mut iters = 0;
    for it in 0..200 {
        iters = it + 1;
        let (rps, rpe, rd) = ctx.resid();
        let pn = rps
            .iter()
            .chain(&rpe)
            .fold(0.0, |acc: f64, v: &f64| acc.max(v.abs()));
        let dn = rd.iter().fold(0.0, |acc: f64, v: &f64| acc.max(v.abs()));
        let obj: f64 = f.iter().zip(&ctx.x).map(|(&c, &v)| c * v).sum();
        let dual: f64 = -a
            .rhs
            .iter()
            .zip(&ctx.y)
            .map(|(&b, &yv)| b * yv)
            .sum::<f64>()
            - ae.rhs
                .iter()
                .zip(&ctx.nu)
                .map(|(&b, &v)| b * v)
                .sum::<f64>()
            + (0..n)
                .filter(|&i| ctx.lof[i])
                .map(|i| l[i] * ctx.z[i])
                .sum::<f64>()
            - (0..n)
                .filter(|&i| ctx.upf[i])
                .map(|i| u[i] * ctx.w[i])
                .sum::<f64>();
        let gap = (obj - dual).abs() / (1.0 + obj.abs());
        let xn = ctx.x.iter().fold(0.0, |acc: f64, v: &f64| acc.max(v.abs()));
        let yn = ctx
            .y
            .iter()
            .chain(&ctx.nu)
            .fold(0.0, |acc: f64, v: &f64| acc.max(v.abs()));
        if pn <= 1e-9 * sc_p && dn <= 1e-9 * sc_d && gap <= 1e-9 {
            flag = 1;
            break;
        }
        if !xn.is_finite() || !yn.is_finite() || xn > 1e14 || yn > 1e14 {
            break;
        }
        let mu = ctx.mu();
        let (rcs, rcz, rcw) = ctx.comp();
        let d1 = match ctx.step(&rcs, &rcz, &rcw) {
            Some(d) => d,
            None => break,
        };
        let a1 = ctx.ratio(&d1);
        let mut sa = 0.0;
        let mut cnt = 0.0;
        for i in 0..m {
            sa += (ctx.s[i] + a1 * d1.ds[i]) * (ctx.y[i] + a1 * d1.dy[i]);
            cnt += 1.0;
        }
        for i in 0..n {
            if ctx.lof[i] {
                sa += (ctx.x[i] - l[i] + a1 * d1.dx[i]) * (ctx.z[i] + a1 * d1.dz[i]);
                cnt += 1.0;
            }
            if ctx.upf[i] {
                sa += (u[i] - ctx.x[i] - a1 * d1.dx[i]) * (ctx.w[i] + a1 * d1.dw[i]);
                cnt += 1.0;
            }
        }
        let mu_aff = if cnt > 0.0 { sa / cnt } else { 0.0 };
        let sigma = if mu > 0.0 {
            (mu_aff / mu).powi(3).clamp(0.0, 1.0)
        } else {
            0.0
        };
        let cc = sigma * mu;
        let rcs2: Vec<f64> = (0..m)
            .map(|i| ctx.s[i] * ctx.y[i] + d1.ds[i] * d1.dy[i] - cc)
            .collect();
        let rcz2: Vec<f64> = (0..n)
            .map(|i| {
                if ctx.lof[i] {
                    (ctx.x[i] - l[i]) * ctx.z[i] + d1.dx[i] * d1.dz[i] - cc
                } else {
                    0.0
                }
            })
            .collect();
        let rcw2: Vec<f64> = (0..n)
            .map(|i| {
                if ctx.upf[i] {
                    (u[i] - ctx.x[i]) * ctx.w[i] - d1.dx[i] * d1.dw[i] - cc
                } else {
                    0.0
                }
            })
            .collect();
        let d = match ctx.step(&rcs2, &rcz2, &rcw2) {
            Some(d) => d,
            None => break,
        };
        let alpha = (0.995 * ctx.ratio(&d)).min(1.0);
        if alpha <= 0.0 || alpha.is_nan() {
            break;
        }
        for i in 0..n {
            ctx.x[i] += alpha * d.dx[i];
            ctx.z[i] += alpha * d.dz[i];
            ctx.w[i] += alpha * d.dw[i];
        }
        for i in 0..m {
            ctx.s[i] += alpha * d.ds[i];
            ctx.y[i] += alpha * d.dy[i];
        }
        for i in 0..p {
            ctx.nu[i] += alpha * d.dnu[i];
        }
    }
    if flag == 0 {
        // تشخیص با euristics: ماندهٔ اولیهٔ بزرگ → غیرممکن؛ x منفجر با q اولیه کوچک → نامحدود
        let (rps, rpe, _rd) = ctx.resid();
        let pn = rps
            .iter()
            .chain(&rpe)
            .fold(0.0, |acc: f64, v: &f64| acc.max(v.abs()));
        let xn = ctx.x.iter().fold(0.0, |acc: f64, v: &f64| acc.max(v.abs()));
        let bsc = 1.0
            + l.iter()
                .chain(u.iter())
                .filter(|v| v.is_finite())
                .fold(0.0, |acc: f64, v: &f64| acc.max(v.abs()));
        if pn > 1e-6 * sc_p {
            flag = -2;
        } else if xn > 1e8 * bsc {
            flag = -3;
        }
    }
    for i in 0..n {
        if l[i] == u[i] {
            ctx.x[i] = l[i];
        }
    }
    Ok(LpSol {
        flag,
        iters,
        x: ctx.x,
        y: ctx.y,
        nu: ctx.nu,
        z: ctx.z,
        w: ctx.w,
    })
}

/// [x, fval, exitflag, output, lambda] = linprog(f, A, b, Aeq, beq, lb, ub) — مسیر چندخروجی.
/// علامت‌ها: lambda.ineqlin = y ≥ 0، lambda.eqlin = ν، lambda.lower = z ≥ 0،
/// lambda.upper = −w ≤ 0؛ ایستایی f + Aᵀy + Aeqᵀν − λ_lower − λ_upper = 0.
fn linprog_outputs(args: &[Value], nargout: usize) -> Result<Vec<Value>, McError> {
    const NAME: &str = "linprog";
    if nargout == 0 || nargout > 5 {
        return Err(too_many_outputs(NAME, 5));
    }
    if args.len() >= 8 {
        return Err(unsupported(
            "linprog: the options argument (argument 8) is not supported yet.",
            "linprog: آرگومان گزینه‌ها (آرگومان ۸) هنوز پشتیبانی نمی‌شود.",
        ));
    }
    let f = need_vector(args, 0, NAME)?;
    if f.is_empty() || f.iter().any(|v| !v.is_finite()) {
        return Err(bad_arg(
            NAME,
            "f must be a non-empty finite vector.",
            "f باید بردار ناخالی متناهی باشد.",
        ));
    }
    let n = f.len();
    let a = parse_lin(args, 1, 2, n, NAME, "A", "b")?;
    let ae = parse_lin(args, 3, 4, n, NAME, "Aeq", "beq")?;
    let lb = parse_bounds(args, 5, n, NAME, "lb", f64::NEG_INFINITY)?;
    let ub = parse_bounds(args, 6, n, NAME, "ub", f64::INFINITY)?;
    let bad_bounds = (0..n).any(|i| lb[i] > ub[i]);
    let sol = if bad_bounds {
        LpSol {
            flag: -2,
            iters: 0,
            x: vec![f64::NAN; n],
            y: vec![0.0; a.rows],
            nu: vec![0.0; ae.rows],
            z: vec![f64::NAN; n],
            w: vec![f64::NAN; n],
        }
    } else {
        lp_solve(&f, &a, &ae, &lb, &ub)?
    };
    let fval: f64 = f.iter().zip(&sol.x).map(|(&c, &v)| c * v).sum();
    let outs = vec![
        Value::Double(Matrix::from_columns(n, 1, sol.x.clone())),
        scalar_val(fval),
        scalar_val(sol.flag as f64),
        st(vec![
            ("iterations", scalar_val(sol.iters as f64)),
            ("algorithm", Value::Char("interior-point".to_owned())),
        ]),
        st(vec![
            (
                "ineqlin",
                Value::Double(Matrix::from_columns(a.rows, 1, sol.y.clone())),
            ),
            (
                "eqlin",
                Value::Double(Matrix::from_columns(ae.rows, 1, sol.nu.clone())),
            ),
            (
                "lower",
                Value::Double(Matrix::from_columns(n, 1, sol.z.clone())),
            ),
            (
                "upper",
                Value::Double(Matrix::from_columns(
                    n,
                    1,
                    sol.w.iter().map(|v| -v).collect(),
                )),
            ),
        ]),
    ];
    Ok(outs.into_iter().take(nargout).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn col(v: Vec<f64>) -> Value {
        Value::Double(Matrix::from_columns(v.len(), 1, v))
    }

    fn nums(v: &[f64]) -> Value {
        Value::Double(Matrix::from_columns(1, v.len(), v.to_vec()))
    }

    fn mat(r: usize, c: usize, v: Vec<f64>) -> Value {
        Value::Double(Matrix::from_columns(r, c, v))
    }

    fn empty() -> Value {
        Value::Double(Matrix::full(0, 0, 0.0))
    }

    fn sc(x: f64) -> Value {
        scalar_val(x)
    }

    fn vals(v: &Value) -> Vec<f64> {
        match v {
            Value::Double(m) => flat(m),
            _ => panic!("expected double"),
        }
    }

    fn one(v: &Value) -> f64 {
        vals(v)[0]
    }

    fn is_char(v: &Value, s: &str) -> bool {
        matches!(v, Value::Char(c) if c == s)
    }

    fn call(name: &str, args: &[Value]) -> Value {
        lookup(name).unwrap()(args, 1).unwrap()
    }

    fn multi(name: &str, args: &[Value], n: usize) -> Vec<Value> {
        lookup_multi(name).unwrap()(args, n).unwrap()
    }

    fn field<'a>(s: &'a Value, name: &str) -> &'a Value {
        match s {
            Value::Struct(sv) => sv.get(name).unwrap(),
            _ => panic!("expected struct"),
        }
    }

    fn near(a: f64, b: f64, tol: f64) -> bool {
        (a - b).abs() <= tol * b.abs().max(1.0)
    }

    fn check(tag: &str, got: &[f64], want: &[f64], tol: f64) {
        assert_eq!(got.len(), want.len(), "{tag}: length");
        for (g, w) in got.iter().zip(want) {
            assert!(near(*g, *w, tol), "{tag}: got {g}, want {w}");
        }
    }

    /// همان ۸۰ نمرهٔ scripts/t60_stats_ref.py — همهٔ اعداد مرجع زیر از
    /// scipy 1.14.1 (numpy percentile، stats.*, optimize.linprog(method="highs")) آمده‌اند.
    fn grades() -> Vec<f64> {
        vec![
            78.0, 85.0, 92.0, 65.0, 74.0, 88.0, 91.0, 73.0, 69.0, 84.0, 77.0, 90.0, 66.0, 71.0,
            83.0, 79.0, 86.0, 95.0, 61.0, 70.0, 82.0, 87.0, 75.0, 93.0, 68.0, 80.0, 89.0, 72.0,
            76.0, 84.0, 67.0, 81.0, 94.0, 70.0, 77.0, 85.0, 62.0, 88.0, 74.0, 91.0, 79.0, 83.0,
            69.0, 90.0, 73.0, 86.0, 78.0, 66.0, 92.0, 71.0, 84.0, 80.0, 87.0, 63.0, 75.0, 89.0,
            68.0, 82.0, 94.0, 72.0, 85.0, 76.0, 90.0, 64.0, 81.0, 88.0, 77.0, 93.0, 70.0, 83.0,
            79.0, 67.0, 86.0, 88.0, 91.0, 79.0, 84.0, 66.0, 72.0, 85.0,
        ]
    }

    #[test]
    fn quantiles_match_scipy() {
        let g = col(grades());
        let q = call("prctile", &[g.clone(), nums(&[25.0, 50.0, 75.0, 90.0])]);
        assert_eq!(q.shape(), (1, 4));
        check("prctile", &vals(&q), &[72.0, 80.0, 87.0, 91.0], 1e-12);
        let q = call("quantile", &[g.clone(), col(vec![0.1, 0.33, 0.66, 0.95])]);
        assert_eq!(q.shape(), (4, 1));
        check("quantile", &vals(&q), &[66.9, 75.0, 85.0, 93.0], 1e-12);
        assert!(near(
            one(&call("iqr", std::slice::from_ref(&g))),
            15.0,
            1e-12
        ));
        let m = mat(4, 2, vec![1.0, 2.0, 3.0, 4.0, 10.0, 20.0, 30.0, 40.0]);
        let q = call("prctile", &[m, nums(&[10.0, 50.0])]);
        assert_eq!(q.shape(), (2, 2));
        check("prctile matrix", &vals(&q), &[1.3, 2.5, 13.0, 25.0], 1e-12);
        assert!(lookup("prctile").unwrap()(&[g.clone(), sc(150.0)], 1).is_err());
        assert!(lookup("quantile").unwrap()(&[g, sc(-0.1)], 1).is_err());
    }

    #[test]
    fn moments_and_mode_match_scipy() {
        let g = col(grades());
        assert!(near(
            one(&call("skewness", std::slice::from_ref(&g))),
            -0.19563237943884315,
            1e-10
        ));
        assert!(near(
            one(&call("kurtosis", std::slice::from_ref(&g))),
            -1.0421390486732507,
            1e-10
        ));
        let s = col(vec![1.0, 2.0, 3.0, 4.0, 5.0, 100.0]);
        assert!(near(
            one(&call("skewness", std::slice::from_ref(&s))),
            2.4424726389451163,
            1e-10
        ));
        assert!(near(one(&call("kurtosis", &[s])), 5.973275097072857, 1e-10));
        assert!(one(&call("skewness", &[col(vec![1.0, 2.0])])).is_nan());
        assert!(near(
            one(&call("mode", std::slice::from_ref(&g))),
            79.0,
            1e-12
        ));
        let o = multi("mode", &[g], 2);
        assert_eq!(o.len(), 2);
        assert!(near(one(&o[0]), 79.0, 1e-12));
        assert!(near(one(&o[1]), 4.0, 1e-12));
        let o = multi("mode", &[col(vec![1.0, 2.0, 2.0, 3.0, 3.0, 9.0])], 2);
        assert!(near(one(&o[0]), 2.0, 1e-12) && near(one(&o[1]), 2.0, 1e-12));
        let o = multi(
            "mode",
            &[mat(4, 2, vec![1.0, 1.0, 5.0, 5.0, 7.0, 7.0, 7.0, 8.0])],
            2,
        );
        check("mode cols", &vals(&o[0]), &[1.0, 7.0], 1e-12);
        check("mode counts", &vals(&o[1]), &[2.0, 3.0], 1e-12);
    }

    #[test]
    fn spread_and_zscore_match_scipy() {
        let w = col(vec![2.0, 4.0, 6.0, 12.0, -3.0, 5.0]);
        assert!(near(
            one(&call("range", std::slice::from_ref(&w))),
            15.0,
            1e-12
        ));
        assert!(near(
            one(&call("mad", std::slice::from_ref(&w))),
            3.3333333333333335,
            1e-12
        ));
        check(
            "zscore",
            &vals(&call("zscore", &[w])),
            &[
                -0.47366546671567084,
                -0.06766649524509578,
                0.3383324762254793,
                1.5563293906372044,
                -1.4886628953921086,
                0.13533299049019176,
            ],
            1e-10,
        );
    }

    #[test]
    fn distributions_match_scipy() {
        let x = nums(&[-2.5, 0.0, 1.3]);
        check(
            "normpdf",
            &vals(&call("normpdf", &[x.clone(), sc(0.5), sc(2.0)])),
            &[
                0.06475879783294587,
                0.19333405840142465,
                0.18413507015166167,
            ],
            1e-10,
        );
        check(
            "normcdf",
            &vals(&call("normcdf", &[x, sc(0.5), sc(2.0)])),
            &[0.06680720126885807, 0.4012936743170763, 0.6554217416103242],
            1e-10,
        );
        check(
            "norminv",
            &vals(&call(
                "norminv",
                &[nums(&[0.01, 0.25, 0.5, 0.8, 0.999]), sc(1.0), sc(3.0)],
            )),
            &[
                -5.979043622122522,
                -1.0234692505882452,
                1.0,
                3.524863700718743,
                10.27069691850344,
            ],
            1e-9,
        );
        let e = vals(&call("norminv", &[nums(&[0.0, 1.0, 1.5])]));
        assert_eq!(e[0], f64::NEG_INFINITY);
        assert_eq!(e[1], f64::INFINITY);
        assert!(e[2].is_nan());
        check(
            "tpdf",
            &vals(&call("tpdf", &[nums(&[-3.0, 0.0, 1.5]), sc(4.0)])),
            &[0.019693498090836533, 0.375, 0.12288000000000003],
            1e-10,
        );
        check(
            "tcdf",
            &vals(&call("tcdf", &[nums(&[-3.0, 0.0, 1.5]), sc(4.0)])),
            &[0.019970984035859413, 0.5, 0.896],
            1e-10,
        );
        check(
            "tcdf df1",
            &vals(&call("tcdf", &[nums(&[-12.5, 0.4]), sc(1.0)])),
            &[0.025410673666115897, 0.6211189415908434],
            1e-10,
        );
        check(
            "tcdf df30",
            &vals(&call("tcdf", &[nums(&[-2.5, 2.5]), sc(30.0)])),
            &[0.009057824534033353, 0.9909421754659666],
            1e-10,
        );
        check(
            "tinv",
            &vals(&call(
                "tinv",
                &[nums(&[0.05, 0.5, 0.95, 0.975, 0.9995]), sc(9.0)],
            )),
            &[
                -1.8331129326536337,
                0.0,
                1.8331129326536335,
                2.2621571628540993,
                4.7809125859335495,
            ],
            1e-9,
        );
        check(
            "tinv df1",
            &vals(&call("tinv", &[nums(&[0.6, 0.99]), sc(1.0)])),
            &[0.32491969623407446, 31.82051595375758],
            1e-9,
        );
    }

    #[test]
    fn ttest_matches_scipy() {
        let o = multi("ttest", &[col(grades()), sc(70.0)], 4);
        assert_eq!(o.len(), 4);
        assert!(matches!(&o[0], Value::Double(m) if m.is_logical()));
        assert!(near(one(&o[0]), 1.0, 0.0));
        assert!(near(one(&o[1]), 2.7029085368198054e-14, 1e-10));
        check(
            "ci",
            &vals(&o[2]),
            &[77.43400779191548, 81.49099220808453],
            1e-9,
        );
        assert!(near(one(field(&o[3], "tstat")), 9.28504188442893, 1e-10));
        assert!(near(one(field(&o[3], "df")), 79.0, 0.0));
        assert!(near(one(field(&o[3], "sd")), 9.115217141917343, 1e-10));
        assert!(near(one(field(&o[3], "mean")), 79.4625, 1e-12));
        let g = grades();
        let d = [2.0, -1.0, 4.0, 0.0, 3.0, -2.0, 1.0, 5.0, -3.0, 2.0];
        let y: Vec<f64> = (0..10).map(|i| g[i] + d[i]).collect();
        let o = multi("ttest", &[col(g[..10].to_vec()), col(y)], 3);
        assert!(near(one(&o[0]), 0.0, 0.0));
        assert!(near(one(&o[1]), 0.21396011317404626, 1e-10));
        check(
            "paired ci",
            &vals(&o[2]),
            &[-2.9608448538041157, 0.7608448538041155],
            1e-9,
        );
        let z = col(g[..10].to_vec());
        assert!(lookup_multi("ttest").unwrap()(&[z.clone(), z], 5).is_err());
        assert!(lookup("corrcoef").is_none());
    }

    #[test]
    fn anova1_matches_scipy() {
        let y = col(vec![
            72.0, 74.0, 68.0, 70.0, 71.0, 80.0, 82.0, 75.0, 78.0, 69.0, 73.0, 81.0, 72.0, 79.0,
            71.0,
        ]);
        let gr = col(vec![
            1.0, 1.0, 2.0, 2.0, 2.0, 3.0, 3.0, 1.0, 3.0, 2.0, 1.0, 3.0, 2.0, 3.0, 1.0,
        ]);
        let o = multi("anova1", &[y, gr], 3);
        assert_eq!(o.len(), 3);
        assert!(near(one(&o[0]), 1.1443503946751e-06, 1e-10));
        match &o[1] {
            Value::List(c) => {
                assert_eq!(c.len(), 24);
                assert!(is_char(&c[0], "Source") && is_char(&c[5], "Prob>F"));
                assert!(
                    is_char(&c[6], "Groups")
                        && is_char(&c[12], "Error")
                        && is_char(&c[18], "Total")
                );
                check(
                    "tbl df",
                    &[one(&c[8]), one(&c[14]), one(&c[20])],
                    &[2.0, 12.0, 14.0],
                    0.0,
                );
            }
            other => panic!("tbl must be a cell array, got {}", other.class_name()),
        }
        assert!(near(one(field(&o[2], "fstat")), 52.66666666666667, 1e-10));
        check("stats df", &vals(field(&o[2], "df")), &[2.0, 12.0], 0.0);
        check(
            "means",
            &vals(field(&o[2], "means")),
            &[73.0, 70.0, 80.0],
            1e-12,
        );
        assert!(matches!(field(&o[2], "gnames"), Value::List(g) if g.len() == 3));
    }

    #[test]
    fn corrcoef_matches_scipy() {
        let g = grades();
        let x = col(g[..12].to_vec());
        let y = col(vec![
            3.0, 7.0, 4.0, 9.0, 2.0, 8.0, 5.0, 1.0, 6.0, 0.0, 11.0, 3.0,
        ]);
        let o = multi("corrcoef", &[x, y], 2);
        assert_eq!(o.len(), 2);
        let r = vals(&o[0]);
        assert_eq!(r.len(), 4);
        assert!(near(r[0], 1.0, 1e-12) && near(r[3], 1.0, 1e-12));
        assert!(near(r[1], -0.16748621415860016, 1e-10));
        assert!(near(r[2], -0.16748621415860016, 1e-10));
        assert!(near(vals(&o[1])[1], 0.6028590325466533, 1e-10));
        let o = multi("corrcoef", &[col(g)], 2);
        assert!(near(vals(&o[0])[0], 1.0, 0.0) && near(vals(&o[1])[0], 0.0, 0.0));
    }

    #[test]
    fn linprog_matches_scipy_highs() {
        let f = col(vec![-30.0, -45.0, -25.0]);
        let a = mat(3, 3, vec![1.0, 1.5, 0.5, 2.0, 1.0, 1.5, 0.5, 1.0, 2.0]);
        let b = col(vec![240.0, 300.0, 360.0]);
        let lb = col(vec![0.0, 0.0, 0.0]);
        let o = multi(
            "linprog",
            &[
                f,
                a,
                b,
                empty(),
                empty(),
                lb.clone(),
                col(vec![100.0, 80.0, 120.0]),
            ],
            5,
        );
        assert_eq!(o.len(), 5);
        check("mix x", &vals(&o[0]), &[90.0, 45.0, 120.0], 1e-6);
        assert!(near(one(&o[1]), -7725.0, 1e-6));
        assert!(near(one(&o[2]), 1.0, 0.0));
        assert!(one(field(&o[3], "iterations")) >= 1.0);
        assert!(is_char(field(&o[3], "algorithm"), "interior-point"));
        check(
            "mix ineqlin",
            &vals(field(&o[4], "ineqlin")),
            &[18.75, 7.5, 0.0],
            1e-5,
        );
        assert_eq!(vals(field(&o[4], "eqlin")).len(), 0);
        check(
            "mix lower",
            &vals(field(&o[4], "lower")),
            &[0.0, 0.0, 0.0],
            1e-5,
        );
        check(
            "mix upper",
            &vals(field(&o[4], "upper")),
            &[0.0, 0.0, -8.125],
            1e-5,
        );
        // ایستایی KKT: f + Aᵀy − λ_lower − λ_upper = 0 — A ستونی‌است (av[i*3+k] = A(k,i))
        let (xv, yv) = (vals(&o[0]), vals(field(&o[4], "ineqlin")));
        let (lo, up) = (vals(field(&o[4], "lower")), vals(field(&o[4], "upper")));
        let (fv, av) = (
            [-30.0, -45.0, -25.0],
            [1.0, 1.5, 0.5, 2.0, 1.0, 1.5, 0.5, 1.0, 2.0],
        );
        for i in 0..3 {
            let s = fv[i] + (0..3).map(|k| av[i * 3 + k] * yv[k]).sum::<f64>() - lo[i] - up[i];
            assert!(s.abs() < 1e-5, "stationarity {i}: {s}");
        }
        assert!(xv.iter().all(|v| v.is_finite()));

        let o = multi(
            "linprog",
            &[
                col(vec![1.0, 2.0, 3.0]),
                empty(),
                empty(),
                mat(1, 3, vec![1.0, 1.0, 1.0]),
                col(vec![10.0]),
                lb,
            ],
            5,
        );
        check("eq x", &vals(&o[0]), &[10.0, 0.0, 0.0], 1e-6);
        assert!(near(one(&o[1]), 10.0, 1e-6));
        assert!(near(one(&o[2]), 1.0, 0.0));
        assert_eq!(vals(field(&o[4], "ineqlin")).len(), 0);
        check("eq eqlin", &vals(field(&o[4], "eqlin")), &[-1.0], 1e-5);
        check(
            "eq lower",
            &vals(field(&o[4], "lower")),
            &[0.0, 1.0, 2.0],
            1e-5,
        );

        let o = multi(
            "linprog",
            &[
                col(vec![2.0, -3.0, 1.0]),
                empty(),
                empty(),
                empty(),
                empty(),
                col(vec![1.0, -2.0, 0.0]),
                col(vec![5.0, 4.0, 3.0]),
            ],
            5,
        );
        check("bounds x", &vals(&o[0]), &[1.0, 4.0, 0.0], 1e-6);
        assert!(near(one(&o[1]), -10.0, 1e-6));
        check(
            "bounds lower",
            &vals(field(&o[4], "lower")),
            &[2.0, 0.0, 1.0],
            1e-5,
        );
        check(
            "bounds upper",
            &vals(field(&o[4], "upper")),
            &[0.0, -3.0, 0.0],
            1e-5,
        );

        // مسئلهٔ بی‌همانها (A = [[1,2],[1,1],[2,0]]، مرجع scipy highs):
        // x = [1.5, 1.25]، fval = −۲.۷۵، دوگان‌ها y = [0.5, 0, 0.25] ≥ ۰ (قرارداد متلب)
        let o = multi(
            "linprog",
            &[
                col(vec![-1.0, -1.0]),
                mat(3, 2, vec![1.0, 1.0, 2.0, 2.0, 1.0, 0.0]),
                col(vec![4.0, 8.0, 3.0]),
                empty(),
                empty(),
                col(vec![0.0, 0.0]),
            ],
            5,
        );
        check("degenerate x", &vals(&o[0]), &[1.5, 1.25], 1e-6);
        assert!(near(one(&o[1]), -2.75, 1e-6));
        assert!(near(one(&o[2]), 1.0, 0.0));
        check(
            "degenerate y",
            &vals(field(&o[4], "ineqlin")),
            &[0.5, 0.0, 0.25],
            1e-5,
        );

        let o = multi(
            "linprog",
            &[
                col(vec![1.0, 1.0]),
                mat(1, 2, vec![1.0, 1.0]),
                col(vec![-1.0]),
                empty(),
                empty(),
                col(vec![0.0, 0.0]),
            ],
            3,
        );
        assert_eq!(one(&o[2]), -2.0);
        let o = multi("linprog", &[col(vec![-1.0, -1.0])], 3);
        assert_eq!(one(&o[2]), -3.0);
        assert!(lookup_multi("linprog").unwrap()(&[col(vec![1.0])], 6).is_err());
        assert!(lookup("linprog").is_some());
        assert!(lookup("ttest").is_some());
    }
}
