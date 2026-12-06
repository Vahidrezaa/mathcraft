//! رجیستری تسک ۶۰ — توابع ریاضی/سیگنال عددی (پوشش سناریوهای دانشجویی).
//!
//! ساختار مثل [`crate::registry_p2`]: [`lookup`] = تک‌خروجی، [`lookup_multi`] =
//! چندخروجی (`[pks, locs] = findpeaks`). ابزارهای مشترک در `registry_t60_util`.
//!
//! قراردادها: بدون panic/unwrap؛ هر خطا `McError` دوزبانه؛ ابعاد آمده از ورودی
//! کاربر قبل از تخصیص از بودجهٔ حافظه (`Matrix::try_full`) می‌گذرند.

use mc_core::{budget, ComplexMatrix, Matrix, McError, Value};

use crate::registry_t60_util as u;

/// دو برابر π — دورهٔ امواج square/sawtooth و دامنهٔ پرشِ unwrap.
const TAU: f64 = 2.0 * std::f64::consts::PI;
/// ۲/√π — مشتق erf در صفر (برای رفینمنت نیوتنی).
const TWO_OVER_SQRT_PI: f64 = std::f64::consts::FRAC_2_SQRT_PI;

pub type Builtin = crate::registry::Builtin;
pub type MultiBuiltin = crate::registry_p2::MultiBuiltin;

/// یافتن builtin تک‌خروجی این ماژول.
pub fn lookup(name: &str) -> Option<Builtin> {
    T60_NUM.iter().find(|(n, _)| *n == name).map(|(_, f)| *f)
}

/// یافتن builtin چندخروجی این ماژول.
pub fn lookup_multi(name: &str) -> Option<MultiBuiltin> {
    T60_NUM_MULTI
        .iter()
        .find(|(n, _)| *n == name)
        .map(|(_, f)| *f)
}

// ---------- ابزارهای مشترک این ماژول ----------

/// اجزای حقیقی/موهومی یک آرگومان عددی (double یا مختلط) به ترتیب ستونی.
fn numeric_parts(args: &[Value], i: usize, name: &str) -> Result<(Matrix, Vec<f64>), McError> {
    match args.get(i) {
        Some(Value::Double(m)) => Ok((m.clone(), vec![0.0; m.numel()])),
        Some(Value::Complex(z)) => Ok((z.real_part(), z.im_column_slice().to_vec())),
        Some(other) => Err(u::err(
            format!(
                "{name}: numeric input expected, got {}.",
                other.class_name()
            ),
            format!(
                "{name}: ورودی عددی لازم است؛ {} دریافت شد.",
                other.class_name()
            ),
        )),
        None => Err(u::err(
            format!("{name}: argument {} is required.", i + 1),
            format!("{name}: آرگومان {} لازم است.", i + 1),
        )),
    }
}

/// بسته‌بندی نتیجه: مختلطِ کاملاً حقیقی مثل double برگردانده می‌شود.
fn complex_or_real(re: Vec<f64>, im: Vec<f64>, rows: usize, cols: usize) -> Value {
    if im.iter().all(|v| *v == 0.0) {
        Value::Double(Matrix::from_columns(rows, cols, re))
    } else {
        Value::Complex(ComplexMatrix::from_columns(rows, cols, re, im))
    }
}

/// اعمال عنصری یک تابع حقیقی روی آرگومان اول (شکل حفظ می‌شود).
fn map_arg0(args: &[Value], name: &str, f: impl Fn(f64) -> f64) -> Result<Value, McError> {
    let m = u::need_matrix(args, 0, name)?;
    let data: Vec<f64> = (0..m.numel()).map(|k| f(m.get_linear(k))).collect();
    Ok(Value::Double(Matrix::from_columns(
        m.rows(),
        m.cols(),
        data,
    )))
}

/// بُعد اول غیرتک‌عضوی (قانون پیش‌فرض متلب).
fn first_non_singleton(m: &Matrix) -> usize {
    if m.rows() != 1 {
        1
    } else if m.cols() != 1 {
        2
    } else {
        1
    }
}

/// خواندن آرگومان بُعد (۱ یا ۲) با خطای صادقانه.
fn dim_arg(args: &[Value], i: usize, name: &str) -> Result<usize, McError> {
    let d = u::need_scalar(args, i, name)?;
    match d {
        1.0 => Ok(1),
        2.0 => Ok(2),
        _ => Err(u::err(
            format!("{name}: dim must be 1 or 2, got {d}."),
            format!("{name}: dim باید ۱ یا ۲ باشد؛ {d} دریافت شد."),
        )),
    }
}

/// اعمال تابعی بردار→بردار (هم‌طول) روی هر خط ماتریس در راستای `dim`.
fn apply_along(m: &Matrix, dim: usize, f: impl Fn(&[f64]) -> Vec<f64>) -> Matrix {
    let (rows, cols) = (m.rows(), m.cols());
    let mut out = Matrix::full(rows, cols, 0.0);
    if dim == 1 {
        for c in 0..cols {
            let v: Vec<f64> = (0..rows).map(|r| m.get(r, c)).collect();
            for (r, x) in f(&v).into_iter().enumerate() {
                if r < rows {
                    out.set(r, c, x);
                }
            }
        }
    } else {
        for r in 0..rows {
            let v: Vec<f64> = (0..cols).map(|c| m.get(r, c)).collect();
            for (c, x) in f(&v).into_iter().enumerate() {
                if c < cols {
                    out.set(r, c, x);
                }
            }
        }
    }
    out
}

// ---------- FFT ----------

/// هستهٔ radix-2 تکراری درجا روی طول ۲^k (علامت مثبت برای وارون). جدول
/// twiddle با ضرب مکرر بازسازی می‌شود (خطای O(log n) ulp). طول بافرها باید
/// توان ۲ باشد — قرارداد برنامه‌نویس، فقط از مسیرهای همین ماژول.
fn fft_pow2(re: &mut [f64], im: &mut [f64], inverse: bool) {
    let n = re.len();
    if n < 2 {
        return;
    }
    let bits = n.trailing_zeros() as usize; // log2(n) بیت — برای n = 2^k
    for i in 0..n {
        let j = ((i as u64).reverse_bits() >> (u64::BITS - bits as u32)) as usize;
        if j > i {
            re.swap(i, j);
            im.swap(i, j);
        }
    }
    let mut len = 2usize;
    while len <= n {
        let half = len / 2;
        let ang = if inverse {
            TAU / len as f64
        } else {
            -TAU / len as f64
        };
        let (wr0, wi0) = (ang.cos(), ang.sin());
        let mut start = 0;
        while start < n {
            let (mut wr, mut wi) = (1.0, 0.0);
            for k in 0..half {
                let a = start + k;
                let b = a + half;
                let (br, bi) = (re[b], im[b]);
                let tr = br * wr - bi * wi;
                let ti = br * wi + bi * wr;
                re[b] = re[a] - tr;
                im[b] = im[a] - ti;
                re[a] += tr;
                im[a] += ti;
                let nwr = wr * wr0 - wi * wi0;
                wi = wr * wi0 + wi * wr0;
                wr = nwr;
            }
            start += len;
        }
        len *= 2;
    }
}

/// FFT طول دلخواه: توان ۲ → هستهٔ مستقیم؛ غیر آن → الگوریتم Bluestein
/// (chirp-z) روی هستهٔ توان ۲. اندازهٔ کاری m ≥ 2n−1 از بودجه می‌گذرد.
fn fft_1d(re: &mut [f64], im: &mut [f64], inverse: bool) -> Result<(), McError> {
    let n = re.len();
    if n.is_power_of_two() {
        fft_pow2(re, im, inverse);
        return Ok(());
    }
    if n < 2 {
        return Ok(());
    }
    let m = n
        .saturating_mul(2)
        .checked_sub(1)
        .and_then(|v| v.checked_next_power_of_two())
        .ok_or_else(|| budget::out_of_memory_error(n, 2))?;
    budget::check_elements(m, 1)?;
    let sign = if inverse { 1.0 } else { -1.0 };
    let (mut w_re, mut w_im) = (vec![0.0; n], vec![0.0; n]);
    let two_n = 2 * n;
    let mut k2 = 0usize;
    for k in 0..n {
        // زاویهٔ π·k²/n با k² به پیمانهٔ 2n (بدون سرریز و با آرگومان کوچک)
        let ang = sign * std::f64::consts::PI * (k2 as f64) / (n as f64);
        w_re[k] = ang.cos();
        w_im[k] = ang.sin();
        k2 = (k2 + 2 * k + 1) % two_n;
    }
    let (mut a_re, mut a_im) = (vec![0.0; m], vec![0.0; m]);
    let (mut b_re, mut b_im) = (vec![0.0; m], vec![0.0; m]);
    for k in 0..n {
        let (wr, wi) = (w_re[k], w_im[k]);
        let (x, y) = (re[k], im[k]);
        // a = x·w ،  b = conj(w) (قرینه برای بسته‌شدن کانولوشن دایره‌ای)
        a_re[k] = x * wr - y * wi;
        a_im[k] = x * wi + y * wr;
        b_re[k] = wr;
        b_im[k] = -wi;
        if k > 0 {
            b_re[m - k] = wr;
            b_im[m - k] = -wi;
        }
    }
    fft_pow2(&mut a_re, &mut a_im, false);
    fft_pow2(&mut b_re, &mut b_im, false);
    for k in 0..m {
        let (ar, ai) = (a_re[k], a_im[k]);
        a_re[k] = ar * b_re[k] - ai * b_im[k];
        a_im[k] = ar * b_im[k] + ai * b_re[k];
    }
    fft_pow2(&mut a_re, &mut a_im, true);
    let inv_m = 1.0 / m as f64;
    for k in 0..n {
        let cr = a_re[k] * inv_m;
        let ci = a_im[k] * inv_m;
        re[k] = cr * w_re[k] - ci * w_im[k];
        im[k] = cr * w_im[k] + ci * w_re[k];
    }
    Ok(())
}

/// بدنهٔ مشترک fft/ifft: fft(x) ، fft(x,n) (صفرپر/برش)، fft(x,n,dim)؛ `n` خالی
/// (`[]`) یعنی طول فعلی. بُعد پیش‌فرض = اولین بُعد غیرتک‌عضوی (اسکالر مثل
/// بردار سطری رفتار می‌کند). ifft با 1/n مقیاس می‌شود.
fn fft_common(args: &[Value], name: &str, inverse: bool) -> Result<Value, McError> {
    if args.len() > 3 {
        return Err(u::err(
            format!("{name}: at most three arguments (x, n, dim) are accepted."),
            format!("{name}: حداکثر سه آرگومان (x, n, dim) پذیرفته می‌شود."),
        ));
    }
    let (xr, xi) = numeric_parts(args, 0, name)?;
    let (rows, cols) = (xr.rows(), xr.cols());
    let n_opt: Option<usize> = match args.get(1) {
        None => None,
        Some(Value::Double(m)) if m.is_empty() => None,
        Some(Value::Complex(z)) if z.is_empty() => None,
        Some(_) => {
            let v = u::need_scalar(args, 1, name)?;
            if !v.is_finite() || v < 0.0 || v.fract() != 0.0 {
                return Err(u::err(
                    format!("{name}: n must be a non-negative integer, got {v}."),
                    format!("{name}: n باید صحیح نامنفی باشد؛ {v} دریافت شد."),
                ));
            }
            Some(v as usize)
        }
    };
    let dim = match args.get(2) {
        None if rows != 1 => 1,
        None => 2,
        Some(_) => dim_arg(args, 2, name)?,
    };
    let (in_len, lines) = if dim == 1 { (rows, cols) } else { (cols, rows) };
    let len = n_opt.unwrap_or(in_len);
    if len == 0 && n_opt.is_some() {
        // fft(x,0) در متلب ماتریس خالی می‌دهد
        return Ok(Value::Double(Matrix::try_full(0, 0, 0.0)?));
    }
    let (out_r, out_c) = if dim == 1 { (len, cols) } else { (rows, len) };
    let mut or = Matrix::try_full(out_r, out_c, 0.0)?;
    let mut oi = Matrix::try_full(out_r, out_c, 0.0)?;
    let src = |j: usize, line: usize| -> (f64, f64) {
        let idx = if dim == 1 {
            line * rows + j
        } else {
            j * rows + line
        };
        (xr.get_linear(idx), xi.get(idx).copied().unwrap_or(0.0))
    };
    for line in 0..lines {
        let mut vr = vec![0.0; len];
        let mut vi = vec![0.0; len];
        for j in 0..len.min(in_len) {
            let (r, i) = src(j, line);
            vr[j] = r;
            vi[j] = i;
        }
        fft_1d(&mut vr, &mut vi, inverse)?;
        if inverse {
            let s = 1.0 / len as f64;
            for k in 0..len {
                vr[k] *= s;
                vi[k] *= s;
            }
        }
        for k in 0..len {
            let idx = if dim == 1 {
                line * out_r + k
            } else {
                k * out_r + line
            };
            or.set_linear(idx, vr[k]);
            oi.set_linear(idx, vi[k]);
        }
    }
    Ok(complex_or_real(
        or.as_column_slice().to_vec(),
        oi.as_column_slice().to_vec(),
        out_r,
        out_c,
    ))
}

fn bi_fft(args: &[Value], _n: usize) -> Result<Value, McError> {
    fft_common(args, "fft", false)
}

fn bi_ifft(args: &[Value], _n: usize) -> Result<Value, McError> {
    fft_common(args, "ifft", true)
}

/// جابه‌جایی حلقوی نصفه‌ها در هر دو بُعد (یا فقط `dim`). fftshift نیمهٔ دوم را جلو می‌آورد (خروجی از
/// عنصر ⌊n/2⌋ شروع می‌شود) و ifftshift نیمهٔ اول را (از ⌈n/2⌉)؛ در طول‌های فرد
/// معکوس یکدیگرند.
fn shift_pair(
    re: &mut [f64],
    im: &mut [f64],
    rows: usize,
    cols: usize,
    up: bool,
    dim: Option<usize>,
) {
    let do_rows = rows > 1 && dim.is_none_or(|d| d == 1);
    let do_cols = cols > 1 && dim.is_none_or(|d| d == 2);
    if do_rows {
        let p = if up { rows / 2 } else { rows - rows / 2 };
        for c in 0..cols {
            let sre: Vec<f64> = (0..rows).map(|r| re[c * rows + r]).collect();
            let sim: Vec<f64> = (0..rows).map(|r| im[c * rows + r]).collect();
            for r in 0..rows {
                let s = (r + p) % rows;
                re[c * rows + r] = sre[s];
                im[c * rows + r] = sim[s];
            }
        }
    }
    if do_cols {
        let p = if up { cols / 2 } else { cols - cols / 2 };
        for r in 0..rows {
            let sre: Vec<f64> = (0..cols).map(|c| re[c * rows + r]).collect();
            let sim: Vec<f64> = (0..cols).map(|c| im[c * rows + r]).collect();
            for c in 0..cols {
                let s = (c + p) % cols;
                re[c * rows + r] = sre[s];
                im[c * rows + r] = sim[s];
            }
        }
    }
}

fn shift_common(args: &[Value], name: &str, up: bool) -> Result<Value, McError> {
    if args.len() > 2 {
        return Err(u::err(
            format!("{name}: at most two arguments (x, dim) are accepted."),
            format!("{name}: حداکثر دو آرگومان (x, dim) پذیرفته می‌شود."),
        ));
    }
    let (re_m, mut im) = numeric_parts(args, 0, name)?;
    let mut re = re_m.as_column_slice().to_vec();
    let dim = match args.get(1) {
        None => None,
        Some(_) => Some(dim_arg(args, 1, name)?),
    };
    let (rows, cols) = (re_m.rows(), re_m.cols());
    shift_pair(&mut re, &mut im, rows, cols, up, dim);
    Ok(complex_or_real(re, im, rows, cols))
}

fn bi_fftshift(args: &[Value], _n: usize) -> Result<Value, McError> {
    shift_common(args, "fftshift", false)
}

fn bi_ifftshift(args: &[Value], _n: usize) -> Result<Value, McError> {
    shift_common(args, "ifftshift", true)
}

// ---------- unwrap ----------

/// یک خط فاز: پرش‌های بزرگ‌تر از tol با ±2π صاف می‌شوند. dp2 = پرشِ تا شده
/// به بازهٔ [−π,π)؛ فقط جایی اصلاح می‌شود که تا شدن پرش را عوض کند، پس
/// tol < π اثری مثل tol = π دارد (رفتار مستند متلب). پرش دقیقاً ±π دست
/// نمی‌خورد. NaN بدون اصلاح منتقل می‌شود.
fn unwrap_line(p: &[f64], tol: f64) -> Vec<f64> {
    let mut q = p.to_vec();
    let mut corr = 0.0;
    for i in 1..p.len() {
        let dp = p[i] - p[i - 1];
        let h = (dp + std::f64::consts::PI) / TAU;
        let dp2 = (h - h.floor()) * TAU - std::f64::consts::PI;
        if dp2 != dp && dp.abs() > tol {
            corr += TAU * (dp / TAU).round();
        }
        q[i] = p[i] - corr;
    }
    q
}

fn bi_unwrap(args: &[Value], _n: usize) -> Result<Value, McError> {
    const NAME: &str = "unwrap";
    if args.len() > 3 {
        return Err(u::err(
            "unwrap: at most three arguments (P, tol, dim) are accepted.",
            "unwrap: حداکثر سه آرگومان (P, tol, dim) پذیرفته می‌شود.",
        ));
    }
    let m = u::need_matrix(args, 0, NAME)?;
    let tol = match args.get(1) {
        None => std::f64::consts::PI,
        Some(Value::Double(t)) if t.is_empty() => std::f64::consts::PI,
        Some(_) => {
            let t = u::need_scalar(args, 1, NAME)?;
            if !t.is_finite() {
                return Err(u::err(
                    "unwrap: tol must be a finite scalar.",
                    "unwrap: tol باید اسکالر متناهی باشد.",
                ));
            }
            t
        }
    };
    let dim = match args.get(2) {
        None => first_non_singleton(&m),
        Some(_) => dim_arg(args, 2, NAME)?,
    };
    Ok(Value::Double(apply_along(&m, dim, |v| unwrap_line(v, tol))))
}

// ---------- square / sawtooth ----------

/// square(t, duty): فاز = mod(t,2π)؛ خروجی +1 تا وقتی فاز < 2π·duty/100.
/// duty درصد دورهٔ مثبت است (پیش‌فرض ۵۰)؛ square(0)=1 و square(pi)=-1.
fn bi_square(args: &[Value], _n: usize) -> Result<Value, McError> {
    const NAME: &str = "square";
    let duty = match args.get(1) {
        None => 50.0,
        Some(_) => u::need_scalar(args, 1, NAME)?,
    };
    if !duty.is_finite() || duty < 0.0 || duty > 100.0 {
        return Err(u::err(
            format!("square: duty must be a scalar in [0, 100], got {duty}."),
            format!("square: duty باید اسکالری در [0, 100] باشد؛ {duty} دریافت شد."),
        ));
    }
    let edge = TAU * duty / 100.0;
    map_arg0(args, NAME, |t| {
        if t.rem_euclid(TAU) < edge {
            1.0
        } else {
            -1.0
        }
    })
}

/// sawtooth(t, width): فاز = mod(t,2π)؛ شیب صعودی از −1 (t=0) تا +1 (t=2π·width)
/// و سپس نزولی تا −1. width=1: اره‌ای خالص (شیب 1/π؛ مقدار در مضارب 2π
/// برابر −1 طبق تعریف متلب)؛ width=0: شیب نزولی خالص.
fn bi_sawtooth(args: &[Value], _n: usize) -> Result<Value, McError> {
    const NAME: &str = "sawtooth";
    let width = match args.get(1) {
        None => 1.0,
        Some(_) => u::need_scalar(args, 1, NAME)?,
    };
    if !width.is_finite() || width < 0.0 || width > 1.0 {
        return Err(u::err(
            format!("sawtooth: width must be a scalar in [0, 1], got {width}."),
            format!("sawtooth: width باید اسکالری در [0, 1] باشد؛ {width} دریافت شد."),
        ));
    }
    let edge = TAU * width;
    map_arg0(args, NAME, move |t| {
        let ph = t.rem_euclid(TAU);
        if width == 1.0 {
            ph / std::f64::consts::PI - 1.0
        } else if ph < edge {
            ph / (std::f64::consts::PI * width) - 1.0
        } else {
            (TAU - ph) / (std::f64::consts::PI * (1.0 - width)) - 1.0
        }
    })
}

// ---------- conv2 ----------

/// مقصدِ برش نتیجهٔ کامل برای شکل‌های same/valid: (سطر شروع، ستون شروع،
/// سطرها، ستون‌ها).
fn conv2_crop(
    a_rows: usize,
    a_cols: usize,
    b_rows: usize,
    b_cols: usize,
    shape: &str,
) -> (usize, usize, usize, usize) {
    match shape {
        "same" => (b_rows / 2, b_cols / 2, a_rows, a_cols),
        // فقط جایی که هر دو ورودی کاملاً روی هم می‌افتند (بدون لبهٔ صفر)
        "valid" => (
            a_rows.min(b_rows) - 1,
            a_cols.min(b_cols) - 1,
            a_rows.abs_diff(b_rows) + 1,
            a_cols.abs_diff(b_cols) + 1,
        ),
        _ => (0, 0, a_rows + b_rows - 1, a_cols + b_cols - 1),
    }
}

/// conv2(A, B [, shape]) — کانولوشن دوبعدی حقیقی (کرنل وارونه)، «full»
/// پیش‌فرض. «same» بخش مرکزی هم‌اندازهٔ A؛ «valid» بخش بدون لبهٔ صفر. اگر
/// دو بردار جهت مخالف داشته باشند متلب حاصل‌ضرب خارجی می‌دهد نه کانولوشن —
/// اینجا خطای صادقانه. اندازهٔ خروجی از بودجهٔ حافظه می‌گذرد.
fn bi_conv2(args: &[Value], _n: usize) -> Result<Value, McError> {
    const NAME: &str = "conv2";
    if !(2..=3).contains(&args.len()) {
        return Err(u::err(
            format!(
                "{NAME}: two or three arguments (A, B, shape) are accepted; got {}.",
                args.len()
            ),
            format!(
                "{NAME}: دو یا سه آرگومان (A, B, shape) پذیرفته می‌شود؛ {} دریافت شد.",
                args.len()
            ),
        ));
    }
    let a = u::need_matrix(args, 0, NAME)?;
    let b = u::need_matrix(args, 1, NAME)?;
    let shape = match args.get(2) {
        None => "full".to_owned(),
        Some(_) => {
            let s = u::need_char(args, 2, NAME)?;
            if matches!(s.as_str(), "full" | "same" | "valid") {
                s
            } else {
                return Err(u::err(
                    format!("{NAME}: unknown shape '{s}' (only 'full', 'same' or 'valid')."),
                    format!("{NAME}: شکل «{s}» ناشناخته است (فقط 'full'، 'same' یا 'valid')."),
                ));
            }
        }
    };
    let (ma, na, mb, nb) = (a.rows(), a.cols(), b.rows(), b.cols());
    if ma == 0 || na == 0 || mb == 0 || nb == 0 {
        return Err(u::err(
            format!("{NAME}: inputs must be non-empty numeric arrays."),
            format!("{NAME}: ورودی‌ها باید آرایه‌های عددی غیرخالی باشند."),
        ));
    }
    let mixed =
        (ma == 1 && nb == 1 && na > 1 && mb > 1) || (mb == 1 && na == 1 && nb > 1 && ma > 1);
    if mixed {
        return Err(u::unsupported(
            format!(
                "{NAME}: a row vector and a column vector give the outer product in MATLAB, not a convolution; use matching orientations (or conv) instead."
            ),
            format!(
                "{NAME}: بردار سطری و بردار ستونی در متلب حاصل‌ضرب خارجی می‌دهند نه کانولوشن؛ جهت‌ها را یکسان کنید (یا از conv استفاده کنید)."
            ),
        ));
    }
    let full_size = ma
        .checked_add(mb)
        .and_then(|v| v.checked_sub(1))
        .zip(na.checked_add(nb).and_then(|v| v.checked_sub(1)));
    let (fr, fc) = match full_size {
        Some(v) => v,
        None => return Err(budget::out_of_memory_error(ma, na)),
    };
    let mut full = Matrix::try_full(fr, fc, 0.0)?;
    for k in 0..ma {
        for l in 0..na {
            let av = a.get(k, l);
            for i in 0..mb {
                for j in 0..nb {
                    let idx = (k + i) + fr * (l + j);
                    full.set_linear(idx, full.get_linear(idx) + av * b.get(i, j));
                }
            }
        }
    }
    let (r0, c0, nr, nc) = conv2_crop(ma, na, mb, nb, &shape);
    let mut data = Vec::with_capacity(nr.saturating_mul(nc));
    for c in 0..nc {
        for r in 0..nr {
            data.push(full.get(r0 + r, c0 + c));
        }
    }
    Ok(Value::Double(Matrix::from_columns(nr, nc, data)))
}

// ---------- nnz / nonzeros ----------

/// آیا عنصر نامنفی‌صفر است؟ NaN «غیرصفر» شمرده می‌شود (رفتار متلب nnz/nonzeros).
fn is_nonzero(re: f64, im: f64) -> bool {
    re != 0.0 || im != 0.0
}

fn bi_nnz(args: &[Value], _n: usize) -> Result<Value, McError> {
    let (re, im) = numeric_parts(args, 0, "nnz")?;
    let c = (0..re.numel())
        .filter(|&k| is_nonzero(re.get_linear(k), im.get(k).copied().unwrap_or(0.0)))
        .count();
    Ok(u::scalar_val(c as f64))
}

fn bi_nonzeros(args: &[Value], _n: usize) -> Result<Value, McError> {
    let (re, im) = numeric_parts(args, 0, "nonzeros")?;
    let mut vr = Vec::new();
    let mut vi = Vec::new();
    for k in 0..re.numel() {
        let (r, i) = (re.get_linear(k), im.get(k).copied().unwrap_or(0.0));
        if is_nonzero(r, i) {
            vr.push(r);
            vi.push(i);
        }
    }
    let n = vr.len();
    Ok(complex_or_real(vr, vi, n, 1))
}

// ---------- trapz / cumtrapz ----------

/// بدنهٔ مشترک trapz/cumtrapz: fاصله‌ها از x (بردار هم‌طول خط، یا گام اسکالر؛
/// پیش‌فرض ۱). انتگرال هر خط در راستای بُعد اول غیرتک‌عضوی (یا dim صریح).
fn trapz_common(args: &[Value], name: &str, cumulative: bool) -> Result<Value, McError> {
    let (ym, x, dim_given) = match args.len() {
        1 => (u::need_matrix(args, 0, name)?, None, None),
        2 => (u::need_matrix(args, 1, name)?, args.first().cloned(), None),
        3 => (
            u::need_matrix(args, 1, name)?,
            args.first().cloned(),
            Some(u::need_scalar(args, 2, name)?),
        ),
        n => {
            return Err(u::err(
                format!("{name}: one to three arguments are accepted; got {n}."),
                format!("{name}: یک تا سه آرگومان پذیرفته می‌شود؛ {n} دریافت شد."),
            ))
        }
    };
    // متلب: trapz([]) = 0 (اسکالر)، اما cumtrapz([]) = [] (۱×۰)
    if ym.numel() == 0 && !cumulative {
        return Ok(u::scalar_val(0.0));
    }
    let dim = match dim_given {
        None => first_non_singleton(&ym),
        Some(1.0) => 1,
        Some(2.0) => 2,
        Some(d) => {
            return Err(u::err(
                format!("{name}: dim must be 1 or 2, got {d}."),
                format!("{name}: dim باید ۱ یا ۲ باشد؛ {d} دریافت شد."),
            ))
        }
    };
    let (rows, cols) = (ym.rows(), ym.cols());
    let (n, lines) = if dim == 1 { (rows, cols) } else { (cols, rows) };
    // فاصله‌های مجاور: gام اسکالر یا diff(x)
    let h: Vec<f64> = match &x {
        None => vec![1.0; n.saturating_sub(1)],
        Some(xv) => {
            let xe = u::numeric_elements(xv).ok_or_else(|| {
                u::err(
                    format!("{name}: X must be a real numeric vector or scalar."),
                    format!("{name}: X باید بردار یا اسکالر عددی حقیقی باشد."),
                )
            })?;
            if xe.len() == 1 {
                let g = xe.first().copied().unwrap_or(0.0);
                vec![g; n.saturating_sub(1)]
            } else if xe.len() == n {
                (1..n)
                    .map(|i| {
                        xe.get(i).copied().unwrap_or(0.0) - xe.get(i - 1).copied().unwrap_or(0.0)
                    })
                    .collect()
            } else {
                return Err(u::err(
                    format!(
                        "{name}: length(X) must equal the size of the first non-singleton dimension of Y ({n} vs {}).",
                        xe.len()
                    ),
                    format!(
                        "{name}: طول X باید با اندازهٔ بُعد اول غیرتک‌عضوی Y برابر باشد ({n} در برابر {}).",
                        xe.len()
                    ),
                ));
            }
        }
    };
    // شکل خروجی: trapz → بردار/اسکالر؛ cumtrapz → هم‌شکل Y
    let (out_r, out_c) = if cumulative {
        (rows, cols)
    } else if dim == 1 {
        (1, cols)
    } else {
        (rows, 1)
    };
    let mut out = Matrix::full(out_r, out_c, 0.0);
    for line in 0..lines {
        // v[i] = عنصر i-ام خط؛ محور j روی بُعد می‌پیامد
        let v: Vec<f64> = (0..n)
            .map(|j| {
                if dim == 1 {
                    ym.get(j, line)
                } else {
                    ym.get(line, j)
                }
            })
            .collect();
        let mut acc = 0.0;
        if !cumulative {
            for i in 0..v.len().saturating_sub(1) {
                acc += (v[i] + v[i + 1]) * h[i];
            }
            if dim == 1 {
                out.set(0, line, acc / 2.0);
            } else {
                out.set(line, 0, acc / 2.0);
            }
        } else {
            for i in 0..n {
                if i > 0 {
                    acc += (v[i - 1] + v[i]) * h[i - 1] / 2.0;
                }
                if dim == 1 {
                    out.set(i, line, acc);
                } else {
                    out.set(line, i, acc);
                }
            }
        }
    }
    Ok(Value::Double(out))
}

fn bi_trapz(args: &[Value], _n: usize) -> Result<Value, McError> {
    trapz_common(args, "trapz", false)
}

fn bi_cumtrapz(args: &[Value], _n: usize) -> Result<Value, McError> {
    trapz_common(args, "cumtrapz", true)
}

// ---------- erf / erfc / erfinv / erfcinv ----------

// ---------- erfinv / erfcinv ----------

/// نیوتن با بُنش: f در lo و hi علامت مخالف دارد؛ گامِ بیرون از بازه با
/// نیم‌بندی جایگزین می‌شود — همگرایی تضمینی، مستقل از کیفیت حدس اولیه.
fn solve_bracketed(
    lo: f64,
    hi: f64,
    z0: f64,
    f: impl Fn(f64) -> f64,
    df: impl Fn(f64) -> f64,
) -> f64 {
    let mut lo = lo;
    let mut hi = hi;
    let lo_pos = f(lo) > 0.0;
    let mut z = if z0 > lo && z0 < hi {
        z0
    } else {
        0.5 * (lo + hi)
    };
    for _ in 0..200 {
        let fz = f(z);
        if !fz.is_finite() {
            z = 0.5 * (lo + hi);
            continue;
        }
        let dfz = df(z);
        if fz == 0.0 || dfz == 0.0 {
            return z;
        }
        let next = z - fz / dfz;
        if (fz > 0.0) == lo_pos {
            lo = z;
        } else {
            hi = z;
        }
        if !next.is_finite() || next <= lo || next >= hi {
            z = 0.5 * (lo + hi);
        } else {
            let done = (next - z).abs() <= 4.0 * f64::EPSILON * z.abs().max(1e-300);
            z = next;
            if done {
                return z;
            }
        }
    }
    z
}

/// erfinv(y): |y| ≤ 0.9 با نیوتن روی erf، نزدیک ۱ با نیوتن روی erfc (۱−y
/// دقیق است)؛ خارج از [−1,1] → NaN، ±۱ → ±Inf (رفتار متلب).
fn erfinv_scalar(y: f64) -> f64 {
    if y.is_nan() {
        return f64::NAN;
    }
    if y == 1.0 {
        return f64::INFINITY;
    }
    if y == -1.0 {
        return f64::NEG_INFINITY;
    }
    if y > 1.0 || y < -1.0 {
        return f64::NAN;
    }
    if y < 0.0 {
        return -erfinv_scalar(-y);
    }
    if y == 0.0 {
        return 0.0;
    }
    if y <= 0.9 {
        // حدس اولیهٔ گویا (رفتار خطی در مبدأ، تقریب نزدیک ۰.۹)
        let y2 = y * y;
        let z0 = y * (0.886226925452758 + 0.3 * y2) / (1.0 - 0.45 * y2);
        solve_bracketed(
            0.0,
            1.3,
            z0,
            |z| u::erf(z) - y,
            |z| TWO_OVER_SQRT_PI * (-z * z).exp(),
        )
    } else {
        let c = 1.0 - y;
        solve_bracketed(
            1.0,
            9.0,
            1.5,
            |z| u::erfc(z) - c,
            |z| -TWO_OVER_SQRT_PI * (-z * z).exp(),
        )
    }
}

fn bi_erf(args: &[Value], _n: usize) -> Result<Value, McError> {
    map_arg0(args, "erf", u::erf)
}

fn bi_erfc(args: &[Value], _n: usize) -> Result<Value, McError> {
    map_arg0(args, "erfc", u::erfc)
}

fn bi_erfinv(args: &[Value], _n: usize) -> Result<Value, McError> {
    map_arg0(args, "erfinv", erfinv_scalar)
}

/// ضریب کسر ادامه‌دار Lentz برای erfc: erfc(z) = exp(−z² + ln z − ½lnπ)·h
/// (همان تکرار `gamma_q_contfrac` با a=½؛ برای z ≥ 1.25 همگراست). در دامنهٔ
/// لگاریتمی لازم است چون erfc برای z > 27 صفر می‌شود.
fn lentz_h(z: f64) -> f64 {
    const FPMIN: f64 = 1e-300;
    let mut b = z * z + 0.5;
    let mut c = 1.0 / FPMIN;
    let mut d = 1.0 / b;
    let mut h = d;
    for i in 1..1000 {
        let fi = i as f64;
        let an = -fi * (fi - 0.5);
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
    h
}

/// ln(erfc(z)) و مشتقش — بدون زیررفتِ erfc در دنبالهٔ بزرگ.
fn log_erfc(z: f64) -> f64 {
    if z >= 1.25 {
        -z * z + z.ln() - 0.5 * std::f64::consts::PI.ln() + lentz_h(z).ln()
    } else {
        u::erfc(z).ln()
    }
}

fn dlog_erfc(z: f64) -> f64 {
    if z >= 1.25 {
        -2.0 * z - 2.0 / (z * lentz_h(z))
    } else {
        -TWO_OVER_SQRT_PI * (-z * z).exp() / u::erfc(z)
    }
}

/// erfcinv برای t < 0.5: حل در دامنهٔ لگاریتمی (دقت کامل تا t ~ 1e-300).
/// حدس اولیه از تقریب مجانبی erfc ≈ e^{−z²}/(z√π) با تکرار نقطهٔ ثابت.
fn erfcinv_small(t: f64) -> f64 {
    let lt = t.ln();
    let l = -lt;
    let mut z = l.sqrt();
    for _ in 0..30 {
        let arg = (l - z.ln() - 0.5 * std::f64::consts::PI.ln()).max(1e-300);
        z = arg.sqrt();
    }
    let mut hi = 1.5 * z + 0.5;
    let mut guard = 0;
    while log_erfc(hi) > lt && guard < 400 {
        hi *= 2.0;
        guard += 1;
    }
    solve_bracketed(0.0, hi, z, |v| log_erfc(v) - lt, dlog_erfc)
}

/// erfcinv(x): دامنهٔ (0,2)؛ x=0 → −Inf، x=2 → +Inf، بیرون دامنه → NaN.
fn erfcinv_scalar(x: f64) -> f64 {
    if x.is_nan() {
        return f64::NAN;
    }
    if x < 0.0 || x > 2.0 {
        return f64::NAN;
    }
    if x == 0.0 {
        return f64::NEG_INFINITY;
    }
    if x == 2.0 {
        return f64::INFINITY;
    }
    if x > 1.0 {
        return -erfcinv_scalar(2.0 - x);
    }
    if x >= 0.5 {
        erfinv_scalar(1.0 - x)
    } else {
        erfcinv_small(x)
    }
}

fn bi_erfcinv(args: &[Value], _n: usize) -> Result<Value, McError> {
    map_arg0(args, "erfcinv", erfcinv_scalar)
}

// ---------- arrayfun ----------

/// arrayfun(f, A): فراخوانی هندل تابع روی هر عنصر A به ترتیب ستونی؛ خروجی
/// هم‌شکل A. هر فراخوانی باید اسکالر عددی برگرداند (UniformOutput=true).
fn bi_arrayfun(args: &[Value], _n: usize) -> Result<Value, McError> {
    const NAME: &str = "arrayfun";
    let f = match args.first() {
        Some(Value::Anon(f)) => f.clone(),
        Some(other) => {
            return Err(u::err(
                format!(
                    "{NAME}: first argument must be a function handle like @(x) x^2; got {}.",
                    other.class_name()
                ),
                format!(
                    "{NAME}: آرگومان اول باید هندل تابع باشد مثل @(x) x^2؛ {} دریافت شد.",
                    other.class_name()
                ),
            ))
        }
        None => {
            return Err(u::err(
                format!("{NAME}: a function handle and an array are required."),
                format!("{NAME}: هندل تابع و یک آرایه لازم است."),
            ))
        }
    };
    let complex_in = matches!(args.get(1), Some(Value::Complex(_)));
    let (re, im) = numeric_parts(args, 1, NAME)?;
    let n = re.numel();
    let mut or = Vec::with_capacity(n);
    let mut oi = Vec::with_capacity(n);
    for k in 0..n {
        let arg = if complex_in {
            Value::Complex(ComplexMatrix::scalar(
                re.get_linear(k),
                im.get(k).copied().unwrap_or(0.0),
            ))
        } else {
            u::scalar_val(re.get_linear(k))
        };
        match (f.call)(&[arg])? {
            Value::Double(m) if m.is_scalar() => {
                or.push(m.get(0, 0));
                oi.push(0.0);
            }
            Value::Complex(z) if z.is_scalar() => {
                let (r, i) = z.get(0, 0);
                or.push(r);
                oi.push(i);
            }
            other => {
                return Err(u::err(
                    format!(
                        "{NAME}: f must return a scalar numeric value for every element; got {}.",
                        other.class_name()
                    ),
                    format!(
                        "{NAME}: f باید برای هر عنصر اسکالر عددی برگرداند؛ {} دریافت شد.",
                        other.class_name()
                    ),
                ))
            }
        }
    }
    Ok(complex_or_real(or, oi, re.rows(), re.cols()))
}

// ---------- factorial / nchoosek / nthroot ----------

fn factorial_val(k: f64) -> Result<f64, McError> {
    if !k.is_finite() || k < 0.0 || k.fract() != 0.0 {
        return Err(u::err(
            format!("factorial: N must be a non-negative integer, got {k}."),
            format!("factorial: N باید صحیح نامنفی باشد؛ {k} دریافت شد."),
        ));
    }
    if k >= 171.0 {
        // 171! از realmax فراتر می‌رود — متلب Inf می‌دهد
        return Ok(f64::INFINITY);
    }
    let mut f = 1.0;
    for i in 2..=(k as u32) {
        f *= f64::from(i);
    }
    Ok(f)
}

fn bi_factorial(args: &[Value], _n: usize) -> Result<Value, McError> {
    let m = u::need_matrix(args, 0, "factorial")?;
    let mut out = m.clone();
    for k in 0..m.numel() {
        out.set_linear(k, factorial_val(m.get_linear(k))?);
    }
    Ok(Value::Double(out))
}

/// nchoosek(n, k) = n!/(k!(n−k)!) برای اسکالرهای صحیح نامنفی؛ حاصل‌ضرب پله‌ای
/// (دقیق تا 2^53، نسبی ~1e-15 فراتر از آن، Inf بعد از realmax).
fn bi_nchoosek(args: &[Value], _n: usize) -> Result<Value, McError> {
    const NAME: &str = "nchoosek";
    let n = u::need_scalar(args, 0, NAME)?;
    let k = u::need_scalar(args, 1, NAME)?;
    let flint = 9007199254740992.0;
    if !n.is_finite()
        || !k.is_finite()
        || n < 0.0
        || k < 0.0
        || n.fract() != 0.0
        || k.fract() != 0.0
        || n >= flint
        || k >= flint
    {
        return Err(u::err(
            format!("{NAME}: N and K must be non-negative integers (got n={n}, k={k})."),
            format!("{NAME}: N و K باید صحیح نامنفی باشند (n={n}، k={k} دریافت شد)."),
        ));
    }
    if k > n {
        return Err(u::err(
            format!("{NAME}: K must not exceed N (got n={n}, k={k})."),
            format!("{NAME}: K نباید از N بزرگ‌تر باشد (n={n}، k={k} دریافت شد)."),
        ));
    }
    let kk = k.min(n - k);
    let mut c = 1.0;
    for i in 1..=(kk as u64) {
        c = c * (n - kk + (i as f64)) / (i as f64);
        if c.is_infinite() {
            break;
        }
    }
    Ok(u::scalar_val(c))
}

/// nthroot(x, n): ریشهٔ حقیقی n-اُم؛ x منفی فقط با n فرد صحیح جواب حقیقی
/// منفی می‌دهد (متلب در بقیهٔ حالت‌ها مختلط برمی‌گرداند → خطای صادقانه).
fn nthroot_val(x: f64, n: f64) -> Result<f64, McError> {
    if n == 0.0 {
        return Ok(f64::NAN);
    }
    if x < 0.0 {
        let odd = n.fract() == 0.0 && (n.abs() % 2.0) == 1.0;
        if !odd {
            return Err(u::unsupported(
                format!("nthroot: real nth root of a negative number needs an odd integer n (got x={x}, n={n}); MATLAB returns a complex result here."),
                format!("nthroot: ریشهٔ حقیقی از عدد منفی فقط با n فرد صحیح ممکن است (x={x}، n={n} دریافت شد)؛ متلب اینجا جواب مختلط می‌دهد."),
            ));
        }
        return Ok(-((-x).powf(1.0 / n)));
    }
    Ok(x.powf(1.0 / n))
}

fn bi_nthroot(args: &[Value], _n: usize) -> Result<Value, McError> {
    const NAME: &str = "nthroot";
    let x = u::need_matrix(args, 0, NAME)?;
    let nv = u::need_matrix(args, 1, NAME)?;
    let mut out = Matrix::full(x.rows(), x.cols(), 0.0);
    for k in 0..x.numel() {
        // n اسکالر یا هم‌شکل x
        let n = if nv.is_scalar() {
            nv.get(0, 0)
        } else if nv.rows() == x.rows() && nv.cols() == x.cols() {
            nv.get_linear(k)
        } else {
            return Err(u::err(
                format!("{NAME}: N must be a scalar or the same size as X."),
                format!("{NAME}: N باید اسکالر یا هم‌اندازهٔ X باشد."),
            ));
        };
        out.set_linear(k, nthroot_val(x.get_linear(k), n)?);
    }
    Ok(Value::Double(out))
}

// ---------- درجه / رادیان و همزادهای log ----------

fn deg_reduce(x: f64) -> Option<(i64, f64)> {
    if !x.is_finite() || x.abs() > 1e15 {
        return None;
    }
    let n = (x / 90.0).round();
    Some((n as i64, x - 90.0 * n))
}

/// کاهش زاویه به ربع (x = 90·n + m، |m| ≤ 45) — صفرهای دقیق مثل sind(180)=0.
fn quarter(x: f64) -> Option<(i64, f64)> {
    deg_reduce(x)
}

fn sind_val(x: f64) -> f64 {
    match quarter(x) {
        None => (x * (std::f64::consts::PI / 180.0)).sin(),
        Some((n, m)) => {
            let r = std::f64::consts::PI * m / 180.0;
            match n.rem_euclid(4) {
                0 => r.sin(),
                1 => r.cos(),
                2 => -r.sin(),
                _ => -r.cos(),
            }
        }
    }
}

fn cosd_val(x: f64) -> f64 {
    match quarter(x) {
        None => (x * (std::f64::consts::PI / 180.0)).cos(),
        Some((n, m)) => {
            let r = std::f64::consts::PI * m / 180.0;
            match n.rem_euclid(4) {
                0 => r.cos(),
                1 => -r.sin(),
                2 => -r.cos(),
                _ => r.sin(),
            }
        }
    }
}

/// tand: کاهش ربع + دورهٔ ۱۸۰ درجه؛ tan(90n+m) برای n زوج = tan(m) و برای
/// n فرد = −cot(m). مضرب دقیق ۹۰ از sin/cos دقیق می‌آید (tand(90)=Inf،
/// tand(270)=−Inf مثل متلب با cosd(90)=0 علامت‌دار).
fn tand_val(x: f64) -> f64 {
    let Some((n, m)) = deg_reduce(x) else {
        return (x * (std::f64::consts::PI / 180.0)).tan();
    };
    if m == 0.0 {
        let (s, c) = (sind_val(x), cosd_val(x));
        return s / c;
    }
    let r = std::f64::consts::PI * m / 180.0;
    match n.rem_euclid(4) {
        1 | 3 => -1.0 / r.tan(),
        _ => r.tan(),
    }
}

fn asind_val(x: f64) -> f64 {
    x.asin() * (180.0 / std::f64::consts::PI)
}

fn acosd_val(x: f64) -> f64 {
    x.acos() * (180.0 / std::f64::consts::PI)
}

fn atand_val(x: f64) -> f64 {
    x.atan() * (180.0 / std::f64::consts::PI)
}

fn bi_deg2rad(args: &[Value], _n: usize) -> Result<Value, McError> {
    map_arg0(args, "deg2rad", |x| x * (std::f64::consts::PI / 180.0))
}

fn bi_rad2deg(args: &[Value], _n: usize) -> Result<Value, McError> {
    map_arg0(args, "rad2deg", |x| x * (180.0 / std::f64::consts::PI))
}

fn bi_sind(args: &[Value], _n: usize) -> Result<Value, McError> {
    map_arg0(args, "sind", sind_val)
}

fn bi_cosd(args: &[Value], _n: usize) -> Result<Value, McError> {
    map_arg0(args, "cosd", cosd_val)
}

fn bi_tand(args: &[Value], _n: usize) -> Result<Value, McError> {
    map_arg0(args, "tand", tand_val)
}

fn bi_asind(args: &[Value], _n: usize) -> Result<Value, McError> {
    map_arg0(args, "asind", asind_val)
}

fn bi_acosd(args: &[Value], _n: usize) -> Result<Value, McError> {
    map_arg0(args, "acosd", acosd_val)
}

fn bi_atand(args: &[Value], _n: usize) -> Result<Value, McError> {
    map_arg0(args, "atand", atand_val)
}

fn bi_expm1(args: &[Value], _n: usize) -> Result<Value, McError> {
    map_arg0(args, "expm1", f64::exp_m1)
}

fn bi_log1p(args: &[Value], _n: usize) -> Result<Value, McError> {
    map_arg0(args, "log1p", f64::ln_1p)
}

/// hypot(x, y): اسکالر با ماتریس (پخش) یا دو هم‌شکل؛ بدون سرریز/زیررفت.
fn bi_hypot(args: &[Value], _n: usize) -> Result<Value, McError> {
    const NAME: &str = "hypot";
    let a = u::need_matrix(args, 0, NAME)?;
    let b = u::need_matrix(args, 1, NAME)?;
    if a.is_scalar() && !b.is_scalar() {
        let x = a.get(0, 0);
        return Ok(Value::Double(Matrix::from_columns(
            b.rows(),
            b.cols(),
            b.as_column_slice().iter().map(|y| x.hypot(*y)).collect(),
        )));
    }
    if b.is_scalar() || (a.rows() == b.rows() && a.cols() == b.cols()) {
        return Ok(Value::Double(Matrix::from_columns(
            a.rows(),
            a.cols(),
            (0..a.numel())
                .map(|k| {
                    let y = if b.is_scalar() {
                        b.get(0, 0)
                    } else {
                        b.get_linear(k)
                    };
                    a.get_linear(k).hypot(y)
                })
                .collect(),
        )));
    }
    Err(u::err(
        format!(
            "{NAME}: X and Y must be scalars or the same size (got {}x{} and {}x{}).",
            a.rows(),
            a.cols(),
            b.rows(),
            b.cols()
        ),
        format!(
            "{NAME}: X و Y باید اسکالر یا هم‌اندازه باشند ({}×{} و {}×{} دریافت شد).",
            a.rows(),
            a.cols(),
            b.rows(),
            b.cols()
        ),
    ))
}

// ---------- findpeaks ----------

/// برجستگی قله در p (تعریف متلب): از قله به هر سو تا اولین نمونهٔ بلندتر
/// (یا لبه) می‌رویم؛ کمینهٔ هر سو؛ برجستگی = ارتفاع بالای بلندترِ دو کمینه.
fn prominence_of(x: &[f64], p: usize) -> f64 {
    let v = x[p];
    let mut l = p;
    while l > 0 && x[l - 1] <= v {
        l -= 1;
    }
    let mut left = f64::INFINITY;
    for &xi in &x[l..p] {
        left = left.min(xi);
    }
    let mut r = p;
    while r + 1 < x.len() && x[r + 1] <= v {
        r += 1;
    }
    let mut right = f64::INFINITY;
    for &xi in &x[p + 1..=r] {
        right = right.min(xi);
    }
    v - left.max(right)
}

/// درهٔ مجاور یک سو: پایین‌ترین نقطهٔ قبل از اولین صعود؛ اگر به لبه برسیم
/// (دره وجود ندارد) آن سو «برقرار» شمرده می‌شود.
fn side_ok(x: &[f64], p: usize, thr: f64, left: bool) -> bool {
    let n = x.len();
    let mut j = p;
    if left {
        while j > 0 && x[j - 1] <= x[j] {
            j -= 1;
        }
        if j == 0 {
            return true;
        }
    } else {
        while j + 1 < n && x[j + 1] <= x[j] {
            j += 1;
        }
        if j + 1 == n {
            return true;
        }
    }
    x[p] - x[j] >= thr
}

/// منطق مشترک findpeaks: نامزدها (قلهٔ سخت، یا فلات که یک‌بار در چپ‌ترین
/// نمونه گزارش می‌شود؛ دو سر هرگز قله نیستند)، سپس صافی‌ها به ترتیب
/// MinPeakHeight، MinPeakDistance، MinPeakProminence، Threshold.
fn findpeaks_core(args: &[Value]) -> Result<(Vec<f64>, Vec<f64>), McError> {
    const NAME: &str = "findpeaks";
    let x = u::need_vector(args, 0, NAME)?;
    let mut min_h = f64::NEG_INFINITY;
    let mut min_d = 0.0f64;
    let mut min_p = 0.0f64;
    let mut thr = 0.0f64;
    let mut i = 1;
    while i < args.len() {
        let key = u::need_char(args, i, NAME)?;
        let v = u::need_scalar(args, i + 1, NAME)?;
        if v.is_nan() {
            return Err(u::err(
                format!("{NAME}: value for '{key}' must not be NaN."),
                format!("{NAME}: مقدار «{key}» نباید NaN باشد."),
            ));
        }
        match key.as_str() {
            "MinPeakHeight" => min_h = v,
            "MinPeakDistance" => {
                if !v.is_finite() || v < 0.0 {
                    return Err(u::err(
                        format!("{NAME}: MinPeakDistance must be a finite non-negative scalar, got {v}."),
                        format!("{NAME}: MinPeakDistance باید اسکالر متناهی نامنفی باشد؛ {v} دریافت شد."),
                    ));
                }
                min_d = v;
            }
            "MinPeakProminence" => min_p = v,
            "Threshold" => thr = v,
            other => {
                return Err(u::unsupported(
                    format!(
                        "{NAME}: unsupported option '{other}' (MinPeakHeight | MinPeakDistance | MinPeakProminence | Threshold)."
                    ),
                    format!(
                        "{NAME}: گزینهٔ «{other}» پشتیبانی نمی‌شود (MinPeakHeight | MinPeakDistance | MinPeakProminence | Threshold)."
                    ),
                ))
            }
        }
        i += 2;
    }
    let n = x.len();
    let mut cands: Vec<(usize, f64)> = Vec::new();
    let mut i = 1;
    while i + 1 < n {
        if x[i - 1] < x[i] {
            let mut j = i;
            while j + 1 < n && x[j + 1] == x[j] {
                j += 1;
            }
            if j + 1 < n && x[j + 1] < x[j] {
                cands.push((i, x[i]));
            }
            i = j + 1;
        } else {
            i += 1;
        }
    }
    cands.retain(|(_, v)| *v >= min_h);
    // فاصله: چپ به راست؛ اگر فاصله کمتر از d بود بلندتر می‌ماند (تساوی: اولی)
    let mut kept: Vec<(usize, f64)> = Vec::new();
    for c in cands {
        match kept.last().copied() {
            Some(last) if ((c.0 - last.0) as f64) < min_d => {
                if c.1 > last.1 {
                    kept.pop();
                    kept.push(c);
                }
            }
            _ => kept.push(c),
        }
    }
    kept.retain(|(idx, _)| prominence_of(&x, *idx) >= min_p);
    kept.retain(|(idx, _)| side_ok(&x, *idx, thr, true) && side_ok(&x, *idx, thr, false));
    let pks = kept.iter().map(|(_, v)| *v).collect();
    let locs = kept.iter().map(|(k, _)| (*k + 1) as f64).collect();
    Ok((pks, locs))
}

/// شکل تک‌خروجی `pks = findpeaks(x)` (همچنین نمایش بدون انتساب).
fn bi_findpeaks(args: &[Value], _n: usize) -> Result<Value, McError> {
    let (pks, _) = findpeaks_core(args)?;
    Ok(u::col_value(pks))
}

/// شکل چندخروجی `[pks, locs] = findpeaks(...)` — دقیقاً nargout خروجی.
fn bi_findpeaks_multi(args: &[Value], nargout: usize) -> Result<Vec<Value>, McError> {
    if nargout > 2 {
        return Err(u::err(
            "findpeaks: at most two outputs (pks, locs) are available.",
            "findpeaks: حداکثر دو خروجی (pks, locs) وجود دارد.",
        ));
    }
    let (pks, locs) = findpeaks_core(args)?;
    let mut out = vec![u::col_value(pks)];
    if nargout >= 2 {
        out.push(u::col_value(locs));
    }
    Ok(out)
}

// ---------- جداول ----------

static T60_NUM: &[(&str, Builtin)] = &[
    ("fft", bi_fft),
    ("ifft", bi_ifft),
    ("fftshift", bi_fftshift),
    ("ifftshift", bi_ifftshift),
    ("unwrap", bi_unwrap),
    ("square", bi_square),
    ("sawtooth", bi_sawtooth),
    ("conv2", bi_conv2),
    ("nnz", bi_nnz),
    ("nonzeros", bi_nonzeros),
    ("trapz", bi_trapz),
    ("cumtrapz", bi_cumtrapz),
    ("erf", bi_erf),
    ("erfc", bi_erfc),
    ("erfinv", bi_erfinv),
    ("erfcinv", bi_erfcinv),
    ("arrayfun", bi_arrayfun),
    ("factorial", bi_factorial),
    ("nchoosek", bi_nchoosek),
    ("nthroot", bi_nthroot),
    ("deg2rad", bi_deg2rad),
    ("rad2deg", bi_rad2deg),
    ("sind", bi_sind),
    ("cosd", bi_cosd),
    ("tand", bi_tand),
    ("asind", bi_asind),
    ("acosd", bi_acosd),
    ("atand", bi_atand),
    ("expm1", bi_expm1),
    ("log1p", bi_log1p),
    ("hypot", bi_hypot),
    // شکل تک‌خروجی هم در جدول اصلی است: مسیر عبارت در eval فقط جدول‌های
    // تک‌خروجی و P2 را می‌بیند (مثل qr/svd/eig که در هر دو جدول‌اند)
    ("findpeaks", bi_findpeaks),
];

static T60_NUM_MULTI: &[(&str, MultiBuiltin)] = &[("findpeaks", bi_findpeaks_multi)];

#[cfg(test)]
mod tests {
    use super::*;
    use mc_core::{AnonFn, Matrix, Value};
    use std::sync::Arc;

    const PI: f64 = std::f64::consts::PI;

    fn row(v: Vec<f64>) -> Value {
        u::row_value(v)
    }

    fn mat(r: usize, c: usize, v: Vec<f64>) -> Value {
        Value::Double(Matrix::from_columns(r, c, v))
    }

    fn s(v: f64) -> Value {
        u::scalar_val(v)
    }

    fn parts(v: &Value) -> (Vec<f64>, Vec<f64>, usize, usize) {
        match v {
            Value::Double(m) => (
                m.as_column_slice().to_vec(),
                vec![0.0; m.numel()],
                m.rows(),
                m.cols(),
            ),
            Value::Complex(z) => (
                z.re_column_slice().to_vec(),
                z.im_column_slice().to_vec(),
                z.rows(),
                z.cols(),
            ),
            other => panic!("not numeric: {other:?}"),
        }
    }

    /// بیشینهٔ خطای مطلق نسبت به بزرگ‌ترین |مرجع| (معیار «نسبی» برای FFT).
    fn max_rel(got: &[f64], want: &[f64]) -> f64 {
        let scale = want.iter().fold(0.0f64, |m, x| m.max(x.abs())).max(1e-300);
        got.iter()
            .zip(want)
            .map(|(g, w)| (g - w).abs())
            .fold(0.0f64, |m, e| m.max(e))
            / scale
    }

    fn check(v: &Value, wre: &[f64], wim: &[f64], rows: usize, cols: usize, tol: f64) {
        let (re, im, r, c) = parts(v);
        assert_eq!((r, c), (rows, cols), "shape");
        assert_eq!(re.len(), wre.len(), "length");
        assert!(max_rel(&re, wre) <= tol, "re = {re:?}");
        // wim خالی یعنی «بخش خیالی را بررسی نکن» (مثلاً FFT با خطای گرد شدن 1e-16)
        if wim.is_empty() {
            //
        } else if wim.iter().all(|x| *x == 0.0) {
            assert!(im.iter().all(|x| *x == 0.0), "im must be zero: {im:?}");
        } else {
            assert!(max_rel(&im, wim) <= tol, "im = {im:?}");
        }
    }

    fn err_en(r: Result<Value, McError>) -> String {
        match r {
            Err(e) => e.message_en,
            Ok(v) => panic!("expected error, got {v:?}"),
        }
    }

    // ---- مقادیر مرجع numpy 2.1.3 / scipy 1.14.1 (scripts/t60_num_ref.py) ----

    #[test]
    fn fft_ifft_odd_length_17_match_numpy() {
        let x: Vec<f64> = (0..17)
            .map(|t| {
                let t = t as f64;
                (0.7 * t).cos() + 0.3 * (1.3 * t).sin()
            })
            .collect();
        let wre = [
            -0.3299738233881151,
            -0.6310996829589444,
            8.441916793024788,
            2.3642113014912605,
            -1.225461462834236,
            -0.21759477451975173,
            -0.06236499837196208,
            -0.011315883082718137,
            0.006695618945621706,
            0.006695618945621706,
            -0.011315883082718137,
            -0.06236499837196208,
            -0.21759477451975173,
            -1.225461462834236,
            2.3642113014912605,
            8.441916793024788,
            -0.6310996829589444,
        ];
        let wim = [
            0.0,
            0.23936096898075143,
            -2.7662110479606876,
            -0.218222229795905,
            -0.2509575664731598,
            -0.12802948467560188,
            -0.07736631009685066,
            -0.04254043005365185,
            -0.01363984532709378,
            0.01363984532709378,
            0.04254043005365185,
            0.07736631009685066,
            0.12802948467560188,
            0.2509575664731598,
            0.218222229795905,
            2.7662110479606876,
            -0.23936096898075143,
        ];
        let ire = [
            -0.01941022490518324,
            -0.03712351076229085,
            0.496583340766164,
            0.13907125302889767,
            -0.07208596840201388,
            -0.012799692618808926,
            -0.003668529315997769,
            -0.000665640181336361,
            0.00039385993797774743,
            0.00039385993797774743,
            -0.000665640181336361,
            -0.003668529315997769,
            -0.012799692618808926,
            -0.07208596840201388,
            0.13907125302889767,
            0.496583340766164,
            -0.03712351076229085,
        ];
        let iim = [
            0.0,
            -0.01408005699886773,
            0.16271829693886397,
            0.012836601752700294,
            0.014762209792538812,
            0.007531146157388346,
            0.004550959417461803,
            0.002502378238450109,
            0.0008023438427702224,
            -0.0008023438427702224,
            -0.002502378238450109,
            -0.004550959417461803,
            -0.007531146157388346,
            -0.014762209792538812,
            -0.012836601752700294,
            -0.16271829693886397,
            0.01408005699886773,
        ];
        check(
            &bi_fft(&[row(x.clone())], 1).unwrap(),
            &wre,
            &wim,
            1,
            17,
            1e-9,
        );
        check(
            &bi_ifft(&[row(x.clone())], 1).unwrap(),
            &ire,
            &iim,
            1,
            17,
            1e-9,
        );
        // بردار ستونی → ستونی می‌ماند
        check(
            &bi_fft(&[u::col_value(x)], 1).unwrap(),
            &wre,
            &wim,
            17,
            1,
            1e-9,
        );
    }

    #[test]
    fn fft_length_1000_bluestein_matches_numpy() {
        let x: Vec<f64> = (0..1000)
            .map(|k| (TAU * 3.7 * k as f64 / 1000.0).sin() + 0.5)
            .collect();
        let t0 = std::time::Instant::now();
        let f = bi_fft(&[u::col_value(x.clone())], 1).unwrap();
        let dt = t0.elapsed();
        let (re, im, r, c) = parts(&f);
        assert_eq!((r, c), (1000, 1));
        assert!(
            (re[0] - 556.7801612418548).abs() < 1e-9 * 556.78,
            "dc = {}",
            re[0]
        );
        assert!((im[0]).abs() < 1e-9);
        assert!((re[4] - -333.22620410524974).abs() < 1e-9 * 333.23);
        assert!((im[4] - -262.10250280441636).abs() < 1e-9 * 333.23);
        // رفت‌وبرگشت: ifft(fft(x)) = x
        let back = bi_ifft(&[f], 1).unwrap();
        let (bre, bim, _, _) = parts(&back);
        assert!(max_rel(&bre, &x) <= 1e-9, "roundtrip");
        assert!(bim.iter().all(|v| v.abs() < 1e-9));
        if cfg!(not(debug_assertions)) {
            assert!(dt.as_millis() < 50, "fft(1e3..1e5) took {dt:?}");
        }
        let big: Vec<f64> = (0..100_000)
            .map(|k| ((k * 7919) % 100_003) as f64 / 100_003.0)
            .collect();
        let t1 = std::time::Instant::now();
        let fb = bi_fft(&[u::col_value(big.clone())], 1).unwrap();
        let dt1 = t1.elapsed();
        let (bre, bim, _, _) = parts(&bi_ifft(&[fb], 1).unwrap());
        assert!(max_rel(&bre, &big) <= 1e-9 && bim.iter().all(|v| v.abs() < 1e-9));
        if cfg!(not(debug_assertions)) {
            assert!(dt1.as_millis() < 50, "fft(1e5) took {dt1:?}");
        }
    }

    #[test]
    fn fft_pad_truncate_dim_and_real_output() {
        // fft(5,4) = [5 5 5 5]: سیگنال [5 0 0 0] در هر بین DCِ ۵ می‌دهد (متلب)؛
        // بخش موهومی همه صفر → خروجی double
        let v = bi_fft(&[s(5.0), s(4.0)], 1).unwrap();
        assert_eq!(v, row(vec![5.0, 5.0, 5.0, 5.0]));
        // fft(x, 2) برش دو نمونهٔ اول: fft([1 2]) = [3 -1]
        let v = bi_fft(&[row(vec![1.0, 2.0, 3.0, 4.0]), s(2.0)], 1).unwrap();
        check(&v, &[3.0, -1.0], &[], 1, 2, 1e-12);
        // fft(x, 0) → خالی
        assert!(matches!(bi_fft(&[s(1.0), s(0.0)], 1).unwrap(), Value::Double(m) if m.is_empty()));
        // fft(x, [], dim=2): ماتریس 2×2 در راستای سطر
        let m = mat(2, 2, vec![1.0, 2.0, 3.0, 4.0]); // [1 3; 2 4]
        let v = bi_fft(&[m, Value::Double(Matrix::full(0, 0, 0.0)), s(2.0)], 1).unwrap();
        check(&v, &[4.0, 6.0, -2.0, -2.0], &[], 2, 2, 1e-12);
        assert!(err_en(bi_fft(&[s(1.0), s(1.5)], 1)).contains("non-negative integer"));
        assert!(err_en(bi_fft(&[s(1.0), s(2.0), s(3.0)], 1)).contains("dim must be"));
    }

    #[test]
    fn fft_matrix_along_columns_and_fftshift() {
        let m34 = mat(
            3,
            4,
            vec![
                1.0, -4.0, 1.5, 4.0, -10.0, 3.0, 7.0, -16.0, 4.5, 10.0, -22.0, 6.0,
            ],
        );
        let wre = [
            -1.5, 2.25, 2.25, -3.0, 7.5, 7.5, -4.5, 12.75, 12.75, -6.0, 18.0, 18.0,
        ];
        let wim = [
            0.0,
            4.763139720814412,
            -4.763139720814412,
            0.0,
            11.258330249197702,
            -11.258330249197702,
            0.0,
            17.75352077758099,
            -17.75352077758099,
            0.0,
            24.24871130596428,
            -24.24871130596428,
        ];
        check(
            &bi_fft(std::slice::from_ref(&m34), 1).unwrap(),
            &wre,
            &wim,
            3,
            4,
            1e-9,
        );
        let shifted = [
            4.5, 7.0, -16.0, 6.0, 10.0, -22.0, 1.5, 1.0, -4.0, 3.0, 4.0, -10.0,
        ];
        check(
            &bi_fftshift(std::slice::from_ref(&m34), 1).unwrap(),
            &shifted,
            &[],
            3,
            4,
            1e-12,
        );
        // معکوس بودن جابه‌جایی‌ها
        let sh = bi_fftshift(std::slice::from_ref(&m34), 1).unwrap();
        assert_eq!(bi_ifftshift(&[sh], 1).unwrap(), m34);
        check(
            &bi_fftshift(&[row((0..5).map(|i| i as f64).collect())], 1).unwrap(),
            &[3.0, 4.0, 0.0, 1.0, 2.0],
            &[],
            1,
            5,
            1e-12,
        );
        check(
            &bi_ifftshift(&[row((0..5).map(|i| i as f64).collect())], 1).unwrap(),
            &[2.0, 3.0, 4.0, 0.0, 1.0],
            &[],
            1,
            5,
            1e-12,
        );
        // ورودی مختلط و dim صریح
        let z = Value::Complex(ComplexMatrix::from_columns(
            2,
            1,
            vec![1.0, 2.0],
            vec![0.0, 1.0],
        ));
        assert!(matches!(
            bi_fftshift(&[z.clone(), s(1.0)], 1).unwrap(),
            Value::Complex(_)
        ));
        assert_eq!(
            bi_ifftshift(&[bi_fftshift(std::slice::from_ref(&z), 1).unwrap()], 1).unwrap(),
            z
        );
    }

    #[test]
    fn unwrap_doc_example_and_wrap_ramp() {
        let p = row(vec![0.0, 1.0, 4.0, -2.0, -5.0, -3.0, 0.0]);
        check(
            &bi_unwrap(&[p], 1).unwrap(),
            &[
                0.0,
                1.0,
                4.0,
                4.283185307179586,
                1.2831853071795862,
                3.2831853071795862,
                std::f64::consts::TAU,
            ],
            &[],
            1,
            7,
            1e-12,
        );
        // شیب 3.2 (بیش از π): هر گام با 2π اصلاح می‌شود
        let r = bi_unwrap(&[u::col_value(vec![0.0, 3.2, 6.4, 9.6])], 1).unwrap();
        check(
            &r,
            &[0.0, 3.2 - TAU, 6.4 - 2.0 * TAU, 9.6 - 3.0 * TAU],
            &[],
            4,
            1,
            1e-12,
        );
        // tol بزرگ‌تر از π همان پرش را دست نمی‌زند؛ tol کوچک‌تر اثر ندارد
        check(
            &bi_unwrap(&[u::col_value(vec![0.0, 3.2]), s(4.0)], 1).unwrap(),
            &[0.0, 3.2],
            &[],
            2,
            1,
            1e-12,
        );
        check(
            &bi_unwrap(&[u::col_value(vec![0.0, 3.2]), s(1.0)], 1).unwrap(),
            &[0.0, 3.2 - TAU],
            &[],
            2,
            1,
            1e-12,
        );
        // ماتریس: در راستای ستون‌ها
        let m = mat(2, 2, vec![0.0, 3.2, 3.2, 0.0]);
        check(
            &bi_unwrap(&[m], 1).unwrap(),
            &[0.0, 3.2 - TAU, 3.2, TAU],
            &[],
            2,
            2,
            1e-12,
        );
    }

    #[test]
    fn square_and_sawtooth_values() {
        let pts = vec![0.0, 0.1, PI, 1.88, 1.9, TAU, -PI, 7.0 * PI / 2.0];
        check(
            &bi_square(&[row(pts.clone()), s(30.0)], 1).unwrap(),
            &[1.0, 1.0, -1.0, 1.0, -1.0, 1.0, -1.0, -1.0],
            &[],
            1,
            8,
            1e-12,
        );
        check(
            &bi_square(&[row(vec![0.0, PI, -PI, 0.5 * PI])], 1).unwrap(),
            &[1.0, -1.0, -1.0, 1.0],
            &[],
            1,
            4,
            1e-12,
        );
        check(
            &bi_sawtooth(&[row(pts.clone()), s(0.5)], 1).unwrap(),
            &[
                -1.0,
                -0.9363380227632419,
                1.0,
                0.1968451720510529,
                0.20957756749840462,
                -1.0,
                1.0,
                0.0,
            ],
            &[],
            1,
            8,
            1e-12,
        );
        check(
            &bi_sawtooth(&[row(vec![0.0, PI, TAU, 1.0])], 1).unwrap(),
            &[-1.0, 0.0, -1.0, -0.6816901138162093],
            &[],
            1,
            4,
            1e-12,
        );
        assert!(err_en(bi_square(&[s(0.0), s(120.0)], 1)).contains("duty"));
        assert!(err_en(bi_sawtooth(&[s(0.0), s(2.0)], 1)).contains("width"));
    }

    #[test]
    fn conv2_shapes_with_asymmetric_inputs() {
        let a = mat(2, 3, vec![1.0, 4.0, 2.0, 5.0, 3.0, 6.0]);
        let b = mat(2, 2, vec![1.0, 0.0, -1.0, 2.0]);
        check(
            &bi_conv2(&[a.clone(), b.clone()], 1).unwrap(),
            &[
                1.0, 4.0, 0.0, 1.0, 3.0, 8.0, 1.0, 5.0, 10.0, -3.0, 0.0, 12.0,
            ],
            &[],
            3,
            4,
            1e-12,
        );
        // قاعدهٔ مستند متلب برای 'same': برش از floor(size(B)/2)+1 (۱-مبنا) —
        // یعنی برای هستهٔ ۲×۲ از سطر/ستون ۲ نتیجهٔ full اندازهٔ A
        check(
            &bi_conv2(&[a.clone(), b.clone(), Value::Char("same".into())], 1).unwrap(),
            &[3.0, 8.0, 5.0, 10.0, 0.0, 12.0],
            &[],
            2,
            3,
            1e-12,
        );
        check(
            &bi_conv2(&[a.clone(), b.clone(), Value::Char("valid".into())], 1).unwrap(),
            &[3.0, 5.0],
            &[],
            1,
            2,
            1e-12,
        );
        // بردارهای هم‌جهت: کانولوشن یک‌بعدی (نتیجهٔ نامتقارن np.convolve)
        check(
            &bi_conv2(&[row(vec![1.0, 2.0, 3.0]), row(vec![1.0, 1.0])], 1).unwrap(),
            &[1.0, 3.0, 5.0, 3.0],
            &[],
            1,
            4,
            1e-12,
        );
        check(
            &bi_conv2(
                &[
                    row(vec![1.0, 2.0, 3.0, 4.0]),
                    row(vec![1.0, 1.0]),
                    Value::Char("valid".into()),
                ],
                1,
            )
            .unwrap(),
            &[3.0, 5.0, 7.0],
            &[],
            1,
            3,
            1e-12,
        );
        assert!(err_en(bi_conv2(
            &[a.clone(), b.clone(), Value::Char("middle".into())],
            1
        ))
        .contains("unknown shape"));
        assert!(err_en(bi_conv2(
            &[row(vec![1.0, 2.0]), u::col_value(vec![1.0, 2.0])],
            1
        ))
        .contains("outer product"));
        assert!(
            err_en(bi_conv2(&[Value::Double(Matrix::full(0, 0, 0.0)), b], 1)).contains("non-empty")
        );
    }

    #[test]
    fn nnz_nonzeros_trapz_cumtrapz() {
        // [0 NaN 1 0]: NaN هم «غیرصفر» است (متلب)
        assert_eq!(
            bi_nnz(&[row(vec![0.0, f64::NAN, 1.0, 0.0])], 1).unwrap(),
            s(2.0)
        );
        let (nzr, _, nr, nc) = parts(&bi_nonzeros(&[row(vec![0.0, f64::NAN, 2.0])], 1).unwrap());
        assert_eq!((nr, nc), (2, 1));
        assert!(nzr[0].is_nan() && nzr[1] == 2.0);
        // trapz(y) با گام ۱؛ cumtrapz با x نامنظم
        let y = row(vec![1.0, 2.0, 1.5, -1.0, 4.0]);
        assert_eq!(bi_trapz(std::slice::from_ref(&y), 1).unwrap(), s(5.0));
        let x = row(vec![0.0, 0.5, 1.1, 2.0, 3.3]);
        assert!((parts(&bi_trapz(&[x.clone(), y.clone()], 1).unwrap()).0[0] - 3.975).abs() < 1e-12);
        check(
            &bi_cumtrapz(&[x, y], 1).unwrap(),
            &[0.0, 0.75, 1.8000000000000003, 2.0250000000000004, 3.975],
            &[],
            1,
            5,
            1e-12,
        );
        // ماتریس: انتگرال هر ستون → سطر
        let ym = mat(3, 3, vec![1.0, 4.0, 7.0, 2.0, 5.0, 8.0, 3.0, 6.0, 9.0]);
        check(
            &bi_trapz(std::slice::from_ref(&ym), 1).unwrap(),
            &[8.0, 10.0, 12.0],
            &[],
            1,
            3,
            1e-12,
        );
        check(
            &bi_cumtrapz(&[ym], 1).unwrap(),
            &[0.0, 2.5, 8.0, 0.0, 3.5, 10.0, 0.0, 4.5, 12.0],
            &[],
            3,
            3,
            1e-12,
        );
        assert!(err_en(bi_trapz(
            &[row(vec![0.0, 1.0]), row(vec![1.0, 2.0, 3.0])],
            1
        ))
        .contains("length(X)"));
        assert_eq!(
            bi_trapz(&[Value::Double(Matrix::full(0, 0, 0.0))], 1).unwrap(),
            s(0.0)
        );
    }

    #[test]
    fn erf_family_matches_scipy() {
        let ys = [
            -0.99,
            -0.9,
            -0.5,
            -0.1,
            0.0,
            0.1,
            0.5,
            0.9,
            0.99,
            0.999999,
            1.0 - 1e-15,
        ];
        let inv = [
            -1.8213863677184496,
            -1.1630871536766743,
            -0.4769362762044699,
            -0.08885599049425769,
            0.0,
            0.08885599049425769,
            0.4769362762044699,
            1.1630871536766743,
            1.8213863677184496,
            3.458910737275499,
            5.675915739744712,
        ];
        let g = parts(&bi_erfinv(&[row(ys.to_vec())], 1).unwrap()).0;
        for (a, b) in g.iter().zip(inv) {
            assert!(
                (a - b).abs() <= 1e-12 * b.abs().max(1.0),
                "erfinv: {a} vs {b}"
            );
        }
        let xs = [
            1e-300,
            1e-20,
            1e-8,
            0.01,
            0.1,
            0.3,
            0.5,
            1.0,
            1.5,
            1.9,
            1.9999999999,
        ];
        let cinv = [
            26.209469960516124,
            6.601580622355143,
            4.05223724387139,
            1.8213863677184499,
            1.1630871536766743,
            0.7328690779592171,
            0.4769362762044699,
            -0.0,
            -0.4769362762044699,
            -1.1630871536766738,
            -4.572824958544925,
        ];
        let g = parts(&bi_erfcinv(&[row(xs.to_vec())], 1).unwrap()).0;
        for (a, b) in g.iter().zip(cinv) {
            assert!(
                (a - b).abs() <= 1e-12 * b.abs().max(1.0),
                "erfcinv: {a} vs {b}"
            );
        }
        let erf_ref = [
            -0.8385080695553698,
            -0.7969082124228322,
            -0.5204998778130465,
            -0.1124629160182849,
            0.0,
            0.1124629160182849,
            0.5204998778130465,
            0.7969082124228322,
            0.8385080695553698,
            0.8427003778418023,
            0.8427007929497145,
        ];
        let erfc_ref = [
            1.83850806955537,
            1.7969082124228322,
            1.5204998778130465,
            1.1124629160182848,
            1.0,
            0.8875370839817152,
            0.4795001221869535,
            0.20309178757716784,
            0.16149193044463017,
            0.1572996221581977,
            0.15729920705028555,
        ];
        let g = parts(&bi_erf(&[row(ys.to_vec())], 1).unwrap()).0;
        assert!(max_rel(&g, &erf_ref) <= 1e-13);
        let g = parts(&bi_erfc(&[row(ys.to_vec())], 1).unwrap()).0;
        assert!(max_rel(&g, &erfc_ref) <= 1e-13);
        // دامنه‌ها: erfinv(1)=Inf، erfcinv(0)=-Inf، بیرون دامنه NaN
        assert_eq!(bi_erfinv(&[s(1.0)], 1).unwrap(), s(f64::INFINITY));
        assert_eq!(bi_erfcinv(&[s(0.0)], 1).unwrap(), s(f64::NEG_INFINITY));
        assert!(parts(&bi_erfinv(&[s(2.0)], 1).unwrap()).0[0].is_nan());
        assert!(parts(&bi_erfcinv(&[s(3.0)], 1).unwrap()).0[0].is_nan());
        assert_eq!(bi_erfcinv(&[s(2.0)], 1).unwrap(), s(f64::INFINITY));
    }

    #[test]
    fn arrayfun_applies_handle_column_major() {
        // آرگومان هدف: ارزش فعلی جریان نقدی با نرخ q — sum(cf./(1+q).^t)
        let cf = [100.0, 100.0, 100.0];
        let t = [1.0, 2.0, 3.0];
        let call: mc_core::AnonCall = Arc::new(move |args: &[Value]| {
            let q = match args.first() {
                Some(v) => v.as_scalar().ok_or_else(|| {
                    u::err("arrayfun: scalar expected", "arrayfun: اسکالر انتظار می‌رفت")
                })?,
                None => {
                    return Err(u::err(
                        "arrayfun: argument required",
                        "arrayfun: آرگومان لازم است",
                    ))
                }
            };
            let mut sum = 0.0;
            for k in 0..cf.len() {
                sum += cf[k] / (1.0 + q).powf(t[k]);
            }
            Ok(u::scalar_val(sum))
        });
        let f = Value::Anon(AnonFn {
            params: vec!["q".to_owned()],
            call,
        });
        let out = bi_arrayfun(&[f, row(vec![0.1, 0.05])], 1).unwrap();
        let (re, _, r, c) = parts(&out);
        assert_eq!((r, c), (1, 2));
        assert!((re[0] - 248.68519909842224).abs() < 1e-9, "{}", re[0]);
        assert!((re[1] - 272.3248029365238).abs() < 1e-9, "{}", re[1]);
        // ماتریس 2×2 → شکل حفظ می‌شود؛ خروجی مختلط → مختلط
        let sq: mc_core::AnonCall = Arc::new(|args: &[Value]| {
            let x = match args.first() {
                Some(Value::Double(m)) if m.is_scalar() => m.get(0, 0),
                _ => {
                    return Err(u::err(
                        "arrayfun: scalar expected",
                        "arrayfun: اسکالر انتظار می‌رفت",
                    ))
                }
            };
            Ok(Value::Complex(ComplexMatrix::scalar(0.0, x)))
        });
        let f2 = Value::Anon(AnonFn {
            params: vec!["x".to_owned()],
            call: sq,
        });
        let out = bi_arrayfun(&[f2, mat(2, 2, vec![1.0, 2.0, 3.0, 4.0])], 1).unwrap();
        assert!(matches!(out, Value::Complex(_)));
        check(&out, &[0.0; 4], &[1.0, 2.0, 3.0, 4.0], 2, 2, 1e-12);
        // اسکالر → اسکالر؛ هندل نامعتبر → خطا
        let f3 = Value::Anon(AnonFn {
            params: vec!["x".to_owned()],
            call: Arc::new(|args: &[Value]| {
                Ok(args.first().cloned().unwrap_or_else(|| u::scalar_val(0.0)))
            }),
        });
        assert_eq!(bi_arrayfun(&[f3, s(7.0)], 1).unwrap(), s(7.0));
        let bad = Value::Anon(AnonFn {
            params: vec![],
            call: Arc::new(|_: &[Value]| Ok(row(vec![1.0, 2.0]))),
        });
        assert!(err_en(bi_arrayfun(&[bad, s(1.0)], 1)).contains("scalar numeric"));
        assert!(err_en(bi_arrayfun(&[s(1.0), s(1.0)], 1)).contains("function handle"));
    }

    #[test]
    fn factorial_nchoosek_nthroot_deg_hypot_log1p() {
        assert_eq!(
            bi_factorial(&[row(vec![0.0, 1.0, 5.0, 20.0])], 1).unwrap(),
            row(vec![1.0, 1.0, 120.0, 2.43290200817664e18])
        );
        assert!(bi_factorial(&[s(171.0)], 1)
            .unwrap()
            .as_scalar()
            .unwrap()
            .is_infinite());
        assert!(err_en(bi_factorial(&[s(-1.0)], 1)).contains("non-negative integer"));
        assert!(err_en(bi_factorial(&[s(2.5)], 1)).contains("non-negative integer"));
        assert_eq!(bi_nchoosek(&[s(30.0), s(7.0)], 1).unwrap(), s(2035800.0));
        let big = bi_nchoosek(&[s(170.0), s(85.0)], 1)
            .unwrap()
            .as_scalar()
            .unwrap();
        assert!((big - 9.144841845131556e49).abs() <= 1e-12 * 9.144841845131556e49);
        assert!(err_en(bi_nchoosek(&[s(2.5), s(1.0)], 1)).contains("non-negative"));
        assert!(err_en(bi_nchoosek(&[s(5.0), s(6.0)], 1)).contains("must not exceed"));
        assert!(err_en(bi_nchoosek(&[s(-1.0), s(0.0)], 1)).contains("non-negative"));
        // nthroot: ریشهٔ فرد از عدد منفی حقیقی است
        assert_eq!(bi_nthroot(&[s(-8.0), s(3.0)], 1).unwrap(), s(-2.0));
        assert!((parts(&bi_nthroot(&[s(27.0), s(3.0)], 1).unwrap()).0[0] - 3.0).abs() < 1e-14);
        assert!(err_en(bi_nthroot(&[s(-8.0), s(2.0)], 1)).contains("complex"));
        assert_eq!(bi_deg2rad(&[s(180.0)], 1).unwrap().as_scalar().unwrap(), PI);
        assert!(bi_rad2deg(&[s(PI)], 1).unwrap().as_scalar().unwrap().abs() > 0.0);
        assert!((bi_rad2deg(&[s(PI)], 1).unwrap().as_scalar().unwrap() - 180.0).abs() < 1e-12);
        assert!((bi_hypot(&[s(3.0), s(4.0)], 1).unwrap().as_scalar().unwrap() - 5.0).abs() < 1e-15);
        assert!(
            (bi_hypot(&[s(1e300), s(1e300)], 1)
                .unwrap()
                .as_scalar()
                .unwrap()
                - 1.4142135623730952e300)
                .abs()
                < 1e287
        );
        assert!(
            (bi_expm1(&[s(1e-10)], 1).unwrap().as_scalar().unwrap() - 1.00000000005e-10).abs()
                < 1e-20
        );
        assert!(
            (bi_expm1(&[s(2.0)], 1).unwrap().as_scalar().unwrap() - 6.38905609893065).abs() < 1e-12
        );
        assert!(
            (bi_log1p(&[s(1e-10)], 1).unwrap().as_scalar().unwrap() - 9.999999999500001e-11).abs()
                < 1e-20
        );
        assert!(
            (bi_log1p(&[s(-0.75)], 1).unwrap().as_scalar().unwrap() - -1.3862943611198906).abs()
                < 1e-12
        );
        // درجه‌ها: صفرهای دقیق
        let angs = row(vec![30.0, 90.0, 180.0, 0.0, 45.0, 270.0, -90.0]);
        let sin_d = parts(&bi_sind(std::slice::from_ref(&angs), 1).unwrap()).0;
        assert!(
            (sin_d[0] - 0.5).abs() < 1e-15 && sin_d[1] == 1.0 && sin_d[2] == 0.0 && sin_d[3] == 0.0
        );
        assert!(
            (sin_d[4] - std::f64::consts::FRAC_1_SQRT_2).abs() < 1e-15
                && sin_d[5] == -1.0
                && sin_d[6] == -1.0
        );
        let cos_d = parts(&bi_cosd(std::slice::from_ref(&angs), 1).unwrap()).0;
        assert!(cos_d[1] == 0.0 && cos_d[2] == -1.0 && cos_d[3] == 1.0);
        let tan_d = parts(&bi_tand(std::slice::from_ref(&angs), 1).unwrap()).0;
        assert!(tan_d[1].is_infinite() && tan_d[5].is_infinite() && tan_d[6].is_infinite());
        assert!((tan_d[3] - 0.0).abs() < 1e-15 && (tan_d[4] - 1.0).abs() < 1e-15);
        assert!((parts(&bi_asind(&[s(0.5)], 1).unwrap()).0[0] - 30.0).abs() < 1e-12);
        assert!((parts(&bi_acosd(&[s(0.0)], 1).unwrap()).0[0] - 90.0).abs() < 1e-12);
        assert!((parts(&bi_atand(&[s(1.0)], 1).unwrap()).0[0] - 45.0).abs() < 1e-12);
    }

    // ---- findpeaks: بردار آزمون = [0 1 0 3 3 2 1 5 0 4 1 0 2 2 0] ----
    // قله‌ها: 2 (ارتفاع ۱)، فلات ۴-۵ (یک‌بار در ۴)، ۸، ۱۰، فلات ۱۳-۱۴ →
    // scipy.signal.find_peaks هم همین مکان‌ها را می‌دهد ([2 4 8 10 13]).
    #[test]
    fn findpeaks_plateau_and_filters() {
        let v = u::col_value(vec![
            0.0, 1.0, 0.0, 3.0, 3.0, 2.0, 1.0, 5.0, 0.0, 4.0, 1.0, 0.0, 2.0, 2.0, 0.0,
        ]);
        let outs = bi_findpeaks_multi(std::slice::from_ref(&v), 2).unwrap();
        assert_eq!(outs.len(), 2);
        check(&outs[0], &[1.0, 3.0, 5.0, 4.0, 2.0], &[], 5, 1, 0.0);
        check(&outs[1], &[2.0, 4.0, 8.0, 10.0, 13.0], &[], 5, 1, 0.0);
        // nargout=1 فقط قله‌ها؛ شکل تک‌خروجی همان
        assert_eq!(
            bi_findpeaks_multi(std::slice::from_ref(&v), 1)
                .unwrap()
                .len(),
            1
        );
        assert_eq!(bi_findpeaks(std::slice::from_ref(&v), 1).unwrap(), outs[0]);
        assert!(bi_findpeaks_multi(std::slice::from_ref(&v), 3).is_err());
        // MinPeakHeight=2.5 → [4 8 10]؛ MinPeakProminence=1.5 → [4 8 10 13]
        // (قلهٔ ۲ برجستگی ۱ دارد: هر دو سویش کمینهٔ ۰)
        let h = Value::Char("MinPeakHeight".into());
        let o = bi_findpeaks_multi(&[v.clone(), h, s(2.5)], 2).unwrap();
        check(&o[1], &[4.0, 8.0, 10.0], &[], 3, 1, 0.0);
        let p = Value::Char("MinPeakProminence".into());
        let o = bi_findpeaks_multi(&[v.clone(), p, s(1.5)], 2).unwrap();
        check(&o[1], &[4.0, 8.0, 10.0, 13.0], &[], 4, 1, 0.0);
        // MinPeakDistance=4: چپ به راست بلندتر می‌ماند → [4 8 13]
        let d = Value::Char("MinPeakDistance".into());
        let o = bi_findpeaks_multi(&[v.clone(), d, s(4.0)], 2).unwrap();
        check(&o[0], &[3.0, 5.0, 2.0], &[], 3, 1, 0.0);
        check(&o[1], &[4.0, 8.0, 13.0], &[], 3, 1, 0.0);
        // Threshold=3: اختلاف با درهٔ مجاز هر دو سو ≥ ۳ → فقط ۸ و ۱۰
        let t = Value::Char("Threshold".into());
        let o = bi_findpeaks_multi(&[v, t, s(3.0)], 2).unwrap();
        check(&o[1], &[8.0, 10.0], &[], 2, 1, 0.0);
        // بدون قله → ۰×۱؛ دو سر هرگز قله نیستند
        let o = bi_findpeaks_multi(&[row(vec![0.0, 1.0, 2.0, 3.0])], 2).unwrap();
        assert!(matches!(&o[0], Value::Double(m) if m.rows() == 0 && m.cols() == 1));
        assert!(matches!(&o[1], Value::Double(m) if m.rows() == 0 && m.cols() == 1));
        let bad = Value::Char("MinPeakWidth".into());
        assert!(err_en(bi_findpeaks(
            &[u::col_value(vec![0.0, 1.0, 0.0]), bad, s(1.0)],
            1
        ))
        .contains("unsupported option"));
    }

    #[test]
    fn registry_tables_expose_all_builtins() {
        for n in [
            "fft",
            "ifft",
            "fftshift",
            "ifftshift",
            "unwrap",
            "square",
            "sawtooth",
            "conv2",
            "nnz",
            "nonzeros",
            "trapz",
            "cumtrapz",
            "erf",
            "erfc",
            "erfinv",
            "erfcinv",
            "arrayfun",
            "factorial",
            "nchoosek",
            "nthroot",
            "deg2rad",
            "rad2deg",
            "sind",
            "cosd",
            "tand",
            "asind",
            "acosd",
            "atand",
            "expm1",
            "log1p",
            "hypot",
            "findpeaks",
        ] {
            assert!(lookup(n).is_some(), "{n} missing from T60_NUM");
        }
        assert!(lookup_multi("findpeaks").is_some());
        assert!(lookup("nonexistent_fn").is_none());
    }
}
