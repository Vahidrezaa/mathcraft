//! حدود و تیک‌های خودکار محور — پورت دقیق الگوریتم متلب/Octave
//! (`axes::properties::get_axis_limits` و `calc_ticks_and_lims` در
//! `libinterp/corefcn/graphics.cc` نسخهٔ 9.4)، دو گذره:
//!
//! 1. **tickaligned**: داده به مضرب‌های «تیک زیبا» (1-2-5) باز می‌شود؛
//! 2. از روی حدود گذرهٔ اول، گام تیک دوباره حساب می‌شود و تیک‌های
//!    اصلی/فرعی ساخته می‌شوند.
//!
//! ترتیب عملیات اعشاری دقیقاً مثل منبع حفظ شده تا خطاهای گردکردن
//! (`tick_sep * i`) هم بازتولید شوند؛ توان‌های ده از جدول literalها
//! می‌آیند (نه `powi`/`powf` وابسته به libm). درستی: تست اوراکل
//! `tests/octave_oracle.rs` روی `tests/data/octave_oracle_rng.txt`
//! (۱۱۸۶/۱۱۸۶).
//!
//! برچسب‌ها به سبک متلب: تا ۵ رقم معنادار؛ وقتی بزرگ‌ترین تیک ≥ ۱۰⁴
//! یا کوچک‌ترین تیک غیرصفر < ۱۰⁻⁴ است، توان ده بیرون کشیده می‌شود
//! (`exponent`) و برچسب‌ها فقط مانتیس هستند (رندر `×10^{k}` را
//! می‌کشد).

/// حداکثر تعداد تیک اصلی هر محور برای کاربردهای قدیمی (سطح/کانتور).
pub const MAX_TICKS: usize = 8;

/// تیک — `label: None` یعنی تیک فرعی (بدون برچسب).
#[derive(Debug, Clone, PartialEq)]
pub struct Tick {
    pub position: f64,
    pub label: Option<String>,
}

/// نتیجهٔ مقیاس‌بندی یک محور.
#[derive(Debug, Clone, PartialEq)]
pub struct AxisScale {
    /// حدود نهایی محور (مرتب).
    pub limits: [f64; 2],
    /// تیک‌های اصلی با برچسب.
    pub major: Vec<Tick>,
    /// تیک‌های فرعی (بدون برچسب).
    pub minor: Vec<f64>,
    /// توان دهِ بیرون‌کشیده (`Some(k)` ⇒ برچسب‌ها ÷ ۱۰^k و `×10^{k}`).
    pub exponent: Option<i32>,
}

// 10^k برای k = 0..=308 — کوتاه‌ترین repr هر double که به همان مقدار
// round-trip می‌شود (تولید: scripts/gen_pow10_table_task59.py).
const POW10_POS: [f64; 309] = [
    1.0,
    10.0,
    100.0,
    1000.0,
    10000.0,
    100000.0,
    1000000.0,
    10000000.0,
    100000000.0,
    1000000000.0,
    10000000000.0,
    100000000000.0,
    1000000000000.0,
    10000000000000.0,
    100000000000000.0,
    1000000000000000.0,
    1e16,
    1e17,
    1e18,
    1e19,
    1e20,
    1e21,
    1e22,
    1.0000000000000001e23,
    1e24,
    1e25,
    1e26,
    1e27,
    1e28,
    1e29,
    1e30,
    1e31,
    1e32,
    1e33,
    1e34,
    1e35,
    1e36,
    1e37,
    1e38,
    1e39,
    1e40,
    1e41,
    1e42,
    1e43,
    1e44,
    1e45,
    1e46,
    1e47,
    1e48,
    1e49,
    1e50,
    1e51,
    1e52,
    1e53,
    1e54,
    1e55,
    1e56,
    1e57,
    1e58,
    1e59,
    1e60,
    1e61,
    1e62,
    1e63,
    1e64,
    1e65,
    1e66,
    1e67,
    1e68,
    1e69,
    1e70,
    1e71,
    1e72,
    1e73,
    1e74,
    1e75,
    1e76,
    1e77,
    1e78,
    1e79,
    1e80,
    1e81,
    1e82,
    1e83,
    1e84,
    1e85,
    1e86,
    1e87,
    1e88,
    1e89,
    1e90,
    1e91,
    1e92,
    1e93,
    1e94,
    1e95,
    1e96,
    1e97,
    1e98,
    1e99,
    1e100,
    1e101,
    1e102,
    1e103,
    1e104,
    1e105,
    1e106,
    1e107,
    1e108,
    1e109,
    1e110,
    1e111,
    1e112,
    1e113,
    1e114,
    1e115,
    1e116,
    1e117,
    1e118,
    1e119,
    1e120,
    1e121,
    1e122,
    1e123,
    1e124,
    1e125,
    1e126,
    1e127,
    1e128,
    1e129,
    1e130,
    1e131,
    1e132,
    1e133,
    1e134,
    1e135,
    1e136,
    1e137,
    1e138,
    1e139,
    1e140,
    1e141,
    1e142,
    1e143,
    1e144,
    1e145,
    1e146,
    1e147,
    1e148,
    1e149,
    1e150,
    1e151,
    1e152,
    1e153,
    1e154,
    1e155,
    1e156,
    1e157,
    1e158,
    1e159,
    1e160,
    1e161,
    1e162,
    1e163,
    1e164,
    1e165,
    1e166,
    1e167,
    1e168,
    1e169,
    1e170,
    1e171,
    1e172,
    1e173,
    1e174,
    1e175,
    1e176,
    1e177,
    1e178,
    1e179,
    1e180,
    1e181,
    1e182,
    1e183,
    1e184,
    1e185,
    1e186,
    1e187,
    1e188,
    1e189,
    1e190,
    1e191,
    1e192,
    1e193,
    1e194,
    1e195,
    1e196,
    1e197,
    1e198,
    1e199,
    1e200,
    1e201,
    1e202,
    1e203,
    1e204,
    1e205,
    1e206,
    1e207,
    1e208,
    1e209,
    1.0000000000000001e210,
    1e211,
    1e212,
    1e213,
    1e214,
    1e215,
    1e216,
    1e217,
    1e218,
    1e219,
    1e220,
    1e221,
    1e222,
    1e223,
    1e224,
    1e225,
    1e226,
    1e227,
    1e228,
    1e229,
    1e230,
    1e231,
    1e232,
    1e233,
    1e234,
    1e235,
    1e236,
    1e237,
    1e238,
    1e239,
    1e240,
    1e241,
    1e242,
    1e243,
    1e244,
    1e245,
    1e246,
    1e247,
    1e248,
    1e249,
    1e250,
    1e251,
    1e252,
    1e253,
    1e254,
    1e255,
    1e256,
    1e257,
    1e258,
    1e259,
    1e260,
    1e261,
    1e262,
    1e263,
    1e264,
    1e265,
    1e266,
    1e267,
    1e268,
    1e269,
    1e270,
    1e271,
    1e272,
    1e273,
    1e274,
    1e275,
    1e276,
    1e277,
    1e278,
    1e279,
    1e280,
    1e281,
    1e282,
    1e283,
    1e284,
    1e285,
    1e286,
    1e287,
    1e288,
    1e289,
    1e290,
    1e291,
    1e292,
    1e293,
    1e294,
    1e295,
    1e296,
    1e297,
    1e298,
    1e299,
    1e300,
    1e301,
    1e302,
    1e303,
    1e304,
    1e305,
    1e306,
    1e307,
    1e308,
];

// 10^k برای k = -1..=-308
const POW10_NEG: [f64; 308] = [
    0.1, 0.01, 0.001, 0.0001, 1e-5, 1e-6, 1e-7, 1e-8, 1e-9, 1e-10, 1e-11, 1e-12, 1e-13, 1e-14,
    1e-15, 1e-16, 1e-17, 1e-18, 1e-19, 1e-20, 1e-21, 1e-22, 1e-23, 1e-24, 1e-25, 1e-26, 1e-27,
    1e-28, 1e-29, 1e-30, 1e-31, 1e-32, 1e-33, 1e-34, 1e-35, 1e-36, 1e-37, 1e-38, 1e-39, 1e-40,
    1e-41, 1e-42, 1e-43, 1e-44, 1e-45, 1e-46, 1e-47, 1e-48, 1e-49, 1e-50, 1e-51, 1e-52, 1e-53,
    1e-54, 1e-55, 1e-56, 1e-57, 1e-58, 1e-59, 1e-60, 1e-61, 1e-62, 1e-63, 1e-64, 1e-65, 1e-66,
    1e-67, 1e-68, 1e-69, 1e-70, 1e-71, 1e-72, 1e-73, 1e-74, 1e-75, 1e-76, 1e-77, 1e-78, 1e-79,
    1e-80, 1e-81, 1e-82, 1e-83, 1e-84, 1e-85, 1e-86, 1e-87, 1e-88, 1e-89, 1e-90, 1e-91, 1e-92,
    1e-93, 1e-94, 1e-95, 1e-96, 1e-97, 1e-98, 1e-99, 1e-100, 1e-101, 1e-102, 1e-103, 1e-104,
    1e-105, 1e-106, 1e-107, 1e-108, 1e-109, 1e-110, 1e-111, 1e-112, 1e-113, 1e-114, 1e-115, 1e-116,
    1e-117, 1e-118, 1e-119, 1e-120, 1e-121, 1e-122, 1e-123, 1e-124, 1e-125, 1e-126, 1e-127, 1e-128,
    1e-129, 1e-130, 1e-131, 1e-132, 1e-133, 1e-134, 1e-135, 1e-136, 1e-137, 1e-138, 1e-139, 1e-140,
    1e-141, 1e-142, 1e-143, 1e-144, 1e-145, 1e-146, 1e-147, 1e-148, 1e-149, 1e-150, 1e-151, 1e-152,
    1e-153, 1e-154, 1e-155, 1e-156, 1e-157, 1e-158, 1e-159, 1e-160, 1e-161, 1e-162, 1e-163, 1e-164,
    1e-165, 1e-166, 1e-167, 1e-168, 1e-169, 1e-170, 1e-171, 1e-172, 1e-173, 1e-174, 1e-175, 1e-176,
    1e-177, 1e-178, 1e-179, 1e-180, 1e-181, 1e-182, 1e-183, 1e-184, 1e-185, 1e-186, 1e-187, 1e-188,
    1e-189, 1e-190, 1e-191, 1e-192, 1e-193, 1e-194, 1e-195, 1e-196, 1e-197, 1e-198, 1e-199, 1e-200,
    1e-201, 1e-202, 1e-203, 1e-204, 1e-205, 1e-206, 1e-207, 1e-208, 1e-209, 1e-210, 1e-211, 1e-212,
    1e-213, 1e-214, 1e-215, 1e-216, 1e-217, 1e-218, 1e-219, 1e-220, 1e-221, 1e-222, 1e-223, 1e-224,
    1e-225, 1e-226, 1e-227, 1e-228, 1e-229, 1e-230, 1e-231, 1e-232, 1e-233, 1e-234, 1e-235, 1e-236,
    1e-237, 1e-238, 1e-239, 1e-240, 1e-241, 1e-242, 1e-243, 1e-244, 1e-245, 1e-246, 1e-247, 1e-248,
    1e-249, 1e-250, 1e-251, 1e-252, 1e-253, 1e-254, 1e-255, 1e-256, 1e-257, 1e-258, 1e-259, 1e-260,
    1e-261, 1e-262, 1e-263, 1e-264, 1e-265, 1e-266, 1e-267, 1e-268, 1e-269, 1e-270, 1e-271, 1e-272,
    1e-273, 1e-274, 1e-275, 1e-276, 1e-277, 1e-278, 1e-279, 1e-280, 1e-281, 1e-282, 1e-283, 1e-284,
    1e-285, 1e-286, 1e-287, 1e-288, 1e-289, 1e-290, 1e-291, 1e-292, 1e-293, 1e-294, 1e-295, 1e-296,
    1e-297, 1e-298, 1e-299, 1e-300, 1e-301, 1e-302, 1e-303, 1e-304, 1e-305, 1e-306, 1e-307, 1e-308,
];

/// ۱۰^k با گردکردن صحیح (جدول literalها) — مستقل از libm.
pub fn pow10(k: i32) -> f64 {
    if (0..=308).contains(&k) {
        POW10_POS[k as usize]
    } else if (-308..0).contains(&k) {
        POW10_NEG[(-k - 1) as usize]
    } else if k > 308 {
        f64::INFINITY
    } else {
        0.0
    }
}

/// `floor(log10(x))` مقاوم در برابر خطای آخرین بیتِ `log10` لیب‌م: پس از
/// `log10`، نتیجه با مقایسهٔ جدول توان‌ها اصلاح می‌شود.
pub fn floor_log10(x: f64) -> i32 {
    if !(x > 0.0) || !x.is_finite() {
        return 0;
    }
    let mut e = x.log10().floor() as i32;
    while e > -307 && pow10(e) > x {
        e -= 1;
    }
    while e < 307 && pow10(e + 1) <= x {
        e += 1;
    }
    e
}

/// کوچکترین توان دهِ `k` که `10^k ≥ x`.
fn decade_ceil(x: f64) -> i32 {
    let e = floor_log10(x);
    if pow10(e) == x {
        e
    } else {
        e + 1
    }
}

/// `magform`: خروجی `(a, b)` با `x = a × 10^b` و `1 ≤ |a| < 10`.
///
/// مثل منبع (`floor(log10(|x|))` خام) — بدون اصلاح مرز توان؛ رفتار
/// گردکردن libm بخشی از خروجی اوراکل است (مورد `-7.57e-5..-3.83e-5`).
fn magform(x: f64) -> (f64, i32) {
    if x == 0.0 {
        (0.0, 0)
    } else {
        let b = x.abs().log10().floor() as i32;
        (x / pow10(b), b)
    }
}

/// گام تیک «زیبا» متلب (الگوریتم 463 ACM / Lewart) برای بازهٔ `[lo, hi]`.
pub fn calc_tick_sep(lo: f64, hi: f64) -> f64 {
    let (a, b) = magform((hi - lo) / 5.0);
    let x = if a < 2.0f64.sqrt() {
        1.0
    } else if a < 10.0f64.sqrt() {
        2.0
    } else if a < 50.0f64.sqrt() {
        5.0
    } else {
        10.0
    };
    x * pow10(b)
}

/// گذرهٔ ۱ (`get_axis_limits` با روش tickaligned) — داده را به مضرب‌های
/// تیک باز می‌کند. ورودی باید مرتب و متناهی باشد؛ بازهٔ صفر → `[-1, 1]`.
pub fn tickaligned_limits(dmin: f64, dmax: f64) -> [f64; 2] {
    let (mut min_val, mut max_val) = (dmin, dmax);
    if !min_val.is_finite() || !max_val.is_finite() {
        return [min_val, max_val];
    }
    if min_val == 0.0 && max_val == 0.0 {
        min_val = -1.0;
        max_val = 1.0;
    } else if (min_val - max_val).abs() < f64::EPSILON.sqrt() {
        min_val -= 0.1 * min_val.abs();
        max_val += 0.1 * max_val.abs();
    }
    let tick_sep = calc_tick_sep(min_val, max_val);
    let min_tick = (min_val / tick_sep).floor();
    let max_tick = (max_val / tick_sep).ceil();
    [
        (tick_sep * min_tick).min(min_val),
        (tick_sep * max_tick).max(max_val),
    ]
}

/// گذرهٔ ۱ برای محور لگاریتمی: دهه‌های کامل پوشش‌دهندهٔ داده (ورودی
/// مثبت). بازهٔ تقریباً صفر مثل خطی widen می‌شود.
pub fn tickaligned_log_limits(dmin: f64, dmax: f64) -> [f64; 2] {
    let (mut min_val, mut max_val) = (dmin, dmax);
    if !min_val.is_finite() || !max_val.is_finite() || min_val <= 0.0 || max_val <= 0.0 {
        return [0.1, 10.0];
    }
    if (min_val - max_val).abs() < f64::EPSILON.sqrt() {
        min_val *= 0.9;
        max_val *= 1.1;
    }
    [pow10(floor_log10(min_val)), pow10(decade_ceil(max_val))]
}

/// تیک‌های فرعی متلب/Octave بین، زیر و بالای تیک‌های اصلی — ۴ تا بین
/// هر جفت (۸ تا برای لگاریتمی)، تا مرزهای `lo_lim`/`hi_lim`.
fn minor_ticks(ticks: &[f64], lo_lim: f64, hi_lim: f64, log: bool) -> Vec<f64> {
    let n = ticks.len();
    if n < 2 {
        return Vec::new();
    }
    let per = if log { 8 } else { 4 };
    let div = per as f64 + 1.0;
    let mult_below = if log { ticks[1] / ticks[0] } else { 1.0 };
    let mult_above = if log {
        ticks[n - 1] / ticks[n - 2]
    } else {
        1.0
    };
    let d_below = (ticks[1] - ticks[0]) / mult_below / div;
    let d_above = (ticks[n - 1] - ticks[n - 2]) * mult_above / div;
    let n_below = if d_below.is_finite() && d_below > 0.0 {
        (((ticks[0] - lo_lim) / d_below).floor() as i64).clamp(0, 1000)
    } else {
        0
    };
    let n_above = if d_above.is_finite() && d_above > 0.0 {
        (((hi_lim - ticks[n - 1]) / d_above).floor() as i64).clamp(0, 1000)
    } else {
        0
    };
    let mut out = Vec::with_capacity((n_below + n_above) as usize + per * (n - 1));
    for i in 0..n_below {
        out.push(ticks[0] - (n_below - i) as f64 * d_below);
    }
    for i in 0..n - 1 {
        let d = (ticks[i + 1] - ticks[i]) / div;
        for j in 0..per {
            out.push(ticks[i] + d * (j as f64 + 1.0));
        }
    }
    for i in 0..n_above {
        out.push(ticks[n - 1] + (i + 1) as f64 * d_above);
    }
    out
}

/// گذرهٔ ۲ (`calc_ticks_and_lims`) برای محور خطی.
///
/// * `limits_mode_auto`: حدود هنوز خودکارند ⇒ به مضرب‌های تیک باز
///   می‌شوند (روش پیش‌فرض متلب)؛ در حالت tight فقط تیک‌های داخل داده
///   نگه داشته می‌شوند.
/// * در حالت دستی (`limits_mode_auto == false`) حدود دست‌نخورده
///   می‌مانند و فقط تیک‌های داخلشان ساخته می‌شوند.
pub fn calc_ticks_linear(
    lo_lim: f64,
    hi_lim: f64,
    limits_mode_auto: bool,
    tight: bool,
) -> ([f64; 2], Vec<f64>, Vec<f64>) {
    let (mut lo, mut hi) = (lo_lim, hi_lim);
    if hi < lo {
        std::mem::swap(&mut hi, &mut lo);
    }
    let tick_sep = calc_tick_sep(lo, hi);
    let mut i1 = (lo / tick_sep).floor();
    let mut i2 = (hi / tick_sep).ceil();
    let mut limits = [lo_lim, hi_lim];
    if limits_mode_auto && !tight {
        limits = [(tick_sep * i1).min(lo), (tick_sep * i2).max(hi)];
    } else {
        // تیک‌های بیرونِ حدود حذف می‌شوند
        if i1 * tick_sep < lo {
            i1 += 1.0;
        }
        if i2 * tick_sep > hi && i2 > i1 {
            i2 -= 1.0;
        }
    }
    let count = (i2 - i1 + 1.0).max(0.0).min(4096.0) as usize;
    let mut ticks = Vec::with_capacity(count);
    for i in 0..count {
        ticks.push(tick_sep * (i as f64 + i1));
    }
    // حالت دستی: تیکِ بیرونِ حدود (گردکردن) نگه داشته نمی‌شود
    if !limits_mode_auto || tight {
        ticks.retain(|t| *t >= lo && *t <= hi);
    }
    let minor = minor_ticks(&ticks, lo_lim, hi_lim, false);
    (limits, ticks, minor)
}

/// گذرهٔ ۲ برای محور لگاریتمی (تیک اصلی هر دهه، فرعی ۸تایی). در حالت
/// خودکار حدود دقیقاً دهه‌ای هستند؛ در حالت دستی فقط تیک‌های داخل
/// بازه می‌مانند.
pub fn calc_ticks_log(
    lo_lim: f64,
    hi_lim: f64,
    limits_mode_auto: bool,
) -> ([f64; 2], Vec<f64>, Vec<f64>) {
    if !(lo_lim > 0.0 && hi_lim > 0.0 && lo_lim.is_finite() && hi_lim.is_finite()) {
        return ([lo_lim, hi_lim], Vec::new(), Vec::new());
    }
    let (mut lo, mut hi) = (lo_lim, hi_lim);
    if hi < lo {
        std::mem::swap(&mut hi, &mut lo);
    }
    let k1 = floor_log10(lo);
    let k2 = decade_ceil(hi);
    let (limits, i1, i2) = if limits_mode_auto {
        ([pow10(k1), pow10(k2)], k1, k2)
    } else {
        let first = if pow10(k1) < lo { k1 + 1 } else { k1 };
        let mut last = k2;
        if pow10(k2) > hi && k2 > first {
            last = k2 - 1;
        }
        ([lo_lim, hi_lim], first, last)
    };
    let count = (i2 - i1 + 1).max(0).min(4096) as usize;
    let mut ticks = Vec::with_capacity(count);
    for i in 0..count {
        ticks.push(pow10(i1 + i as i32));
    }
    // حالت دستی: تیکِ بیرونِ حدود نگه داشته نمی‌شود
    if !limits_mode_auto {
        ticks.retain(|t| *t >= lo && *t <= hi);
    }
    let mut minor = minor_ticks(&ticks, lo_lim, hi_lim, true);
    // کمتر از یک دهه (بدون تیک اصلی): فرعی‌های ۲..۹ دهه‌های پوشش‌داده
    if ticks.len() < 2 {
        let mut k = floor_log10(lo);
        loop {
            for m in 2..10 {
                let v = (m as f64) * pow10(k);
                if v > lo && v < hi {
                    minor.push(v);
                }
            }
            k += 1;
            if k > decade_ceil(hi) {
                break;
            }
        }
        minor.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        minor.dedup();
    }
    (limits, ticks, minor)
}

/// توان دهِ بیرون‌کشیده برای یک مجموعهٔ تیک — قانون متلب: وقتی
/// بزرگ‌ترین |تیک| ≥ ۱۰⁴ یا کوچک‌ترین تیک غیرصفر < ۱۰⁻⁴ است.
pub fn tick_exponent(major: &[f64]) -> Option<i32> {
    let max_abs = major
        .iter()
        .fold(0.0, |m, v| if v.abs() > m { v.abs() } else { m });
    let min_abs = major
        .iter()
        .filter(|v| **v != 0.0)
        .map(|v| v.abs())
        .fold(f64::INFINITY, |m, v| if v < m { v } else { m });
    if max_abs == 0.0 || !max_abs.is_finite() {
        return None;
    }
    if max_abs >= 1e4 || min_abs < 1e-4 {
        Some(floor_log10(max_abs))
    } else {
        None
    }
}

/// قالب عدد متلب برای برچسب تیک: تا ۵ رقم معنادار، نماد علمی نه، حذف
/// صفرهای بی‌معنا.
pub fn format_short(v: f64) -> String {
    if v == 0.0 {
        return "0".to_owned();
    }
    if !v.is_finite() {
        return if v.is_nan() {
            "NaN".to_owned()
        } else if v > 0.0 {
            "Inf".to_owned()
        } else {
            "-Inf".to_owned()
        };
    }
    let neg = v < 0.0;
    let a = v.abs();
    let exp = floor_log10(a);
    let prec = (4 - exp).clamp(0, 340) as usize;
    let mut fs = format!("{a:.prec$}");
    strip_trailing_zeros(&mut fs);
    if neg {
        format!("-{fs}")
    } else {
        fs
    }
}

/// برچسب‌های تیک خطی: با توان بیرون‌کشیده مانتیس، وگرنه خود عدد.
pub fn linear_tick_labels(positions: &[f64], exponent: Option<i32>) -> Vec<String> {
    match exponent {
        Some(k) => positions
            .iter()
            .map(|v| format_short(v / pow10(k)))
            .collect(),
        None => positions.iter().map(|v| format_short(*v)).collect(),
    }
}

/// تیک‌های اصلی + برچسب (خطی با توان احتمالی، لگاریتمی `10^{k}`).
pub fn label_ticks(positions: &[f64], log: bool) -> Vec<Tick> {
    if log {
        positions
            .iter()
            .map(|p| {
                let k = floor_log10(*p);
                Tick {
                    position: *p,
                    label: Some(format!("10^{{{k}}}")),
                }
            })
            .collect()
    } else {
        let exp = tick_exponent(positions);
        linear_tick_labels(positions, exp)
            .into_iter()
            .zip(positions)
            .map(|(label, p)| Tick {
                position: *p,
                label: Some(label),
            })
            .collect()
    }
}

/// مقیاس خودکار از داده (خطی یا لگاریتمی).
pub fn auto_scale(dmin: f64, dmax: f64, log: bool) -> AxisScale {
    let (limits, major_vals, minor) = if log {
        let [lo, hi] = tickaligned_log_limits(dmin, dmax);
        calc_ticks_log(lo, hi, true)
    } else {
        let [lo, hi] = tickaligned_limits(dmin, dmax);
        calc_ticks_linear(lo, hi, true, false)
    };
    let exponent = if log {
        None
    } else {
        tick_exponent(&major_vals)
    };
    AxisScale {
        limits,
        major: label_ticks(&major_vals, log),
        minor,
        exponent,
    }
}

/// مقیاس برای حدود دستی (`xlim`/`ylim`) یا `axis tight` — حدود ثابت،
/// تیک‌های داخل بازه.
pub fn scale_for_limits(lims: [f64; 2], log: bool) -> AxisScale {
    let (limits, major_vals, minor) = if log {
        calc_ticks_log(lims[0], lims[1], false)
    } else {
        calc_ticks_linear(lims[0], lims[1], false, true)
    };
    let exponent = if log {
        None
    } else {
        tick_exponent(&major_vals)
    };
    AxisScale {
        limits,
        major: label_ticks(&major_vals, log),
        minor,
        exponent,
    }
}

fn strip_trailing_zeros(s: &mut String) {
    if s.contains('.') {
        while s.ends_with('0') {
            s.pop();
        }
        if s.ends_with('.') {
            s.pop();
        }
    }
}

/// گام «زیبا» از خانوادهٔ 1-2-5: کوچک‌ترین 10^k×{1,2,5,10} که ≥ آرمان
/// است (ترازهای کانتور — نه تیک محور).
pub fn nice_step(ideal: f64) -> f64 {
    if ideal <= 0.0 || !ideal.is_finite() {
        return 1.0;
    }
    let mag = pow10(floor_log10(ideal));
    for mult in [1.0, 2.0, 5.0, 10.0] {
        if mult * mag >= ideal - mag * 1e-9 {
            return mult * mag;
        }
    }
    10.0 * mag
}

/// تیک‌های خطی 1-2-5 در بازهٔ [min, max] — خروجی مرتب و بدون تکرار
/// (برای ترازهای کانتور).
pub fn linear_ticks(min: f64, max: f64, max_ticks: usize) -> Vec<f64> {
    if !min.is_finite() || !max.is_finite() || max <= min {
        return vec![min];
    }
    let step = nice_step((max - min) / max_ticks.max(2) as f64);
    let first = (min / step).ceil();
    let last = (max / step).floor();
    let mut out = Vec::new();
    let mut k = first;
    while k <= last + 1e-9 {
        let v = k * step;
        if v.is_finite() {
            out.push(v);
        }
        k += 1.0;
    }
    out.dedup_by(|a, b| (*a - *b).abs() < step * 1e-9);
    out
}

/// فرمت `%.4g` با پارتی C: ۴ رقم معنادار؛ نماد علمی فقط وقتی توان < -4
/// یا ≥ 4؛ حذف صفرهای انتهایی و نقطهٔ یتیم (راهنمای داده/PDF).
pub fn format_g4(v: f64) -> String {
    if v == 0.0 {
        return "0".to_owned();
    }
    if !v.is_finite() {
        return if v.is_nan() {
            "NaN".to_owned()
        } else if v > 0.0 {
            "Inf".to_owned()
        } else {
            "-Inf".to_owned()
        };
    }
    let neg = v < 0.0;
    let a = v.abs();
    // توان را از قالب علمی می‌خوانیم (مقاوم در برابر گردکردن مرز)
    let exp: i32 = format!("{a:.3e}")
        .split('e')
        .nth(1)
        .and_then(|s| s.parse().ok())
        .unwrap_or(0);
    let body = if !(-4..4).contains(&exp) {
        let m = a / pow10(exp);
        let mut ms = format!("{m:.3}");
        strip_trailing_zeros(&mut ms);
        let sign = if exp < 0 { '-' } else { '+' };
        format!("{ms}e{sign}{:02}", exp.abs())
    } else {
        let prec = (3 - exp).max(0) as usize;
        let mut fs = format!("{a:.prec$}");
        strip_trailing_zeros(&mut fs);
        fs
    };
    if neg {
        format!("-{body}")
    } else {
        body
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn positions(scale: &AxisScale) -> Vec<f64> {
        scale.major.iter().map(|t| t.position).collect()
    }

    fn labels(scale: &AxisScale) -> Vec<String> {
        scale
            .major
            .iter()
            .map(|t| t.label.clone().unwrap_or_default())
            .collect()
    }

    fn assert_close(a: f64, b: f64) {
        assert!(
            (a - b).abs() <= 1e-9 * a.abs().max(b.abs()).max(1e-300),
            "{a} vs {b}"
        );
    }

    fn assert_scale(scale: &AxisScale, lims: [f64; 2], ticks: &[f64]) {
        assert_close(scale.limits[0], lims[0]);
        assert_close(scale.limits[1], lims[1]);
        let got = positions(scale);
        assert_eq!(got.len(), ticks.len(), "ticks {got:?} vs {ticks:?}");
        for (g, e) in got.iter().zip(ticks) {
            assert_close(*g, *e);
        }
    }

    #[test]
    fn nice_step_follows_1_2_5_ladder() {
        assert_eq!(nice_step(0.3), 0.5);
        assert_eq!(nice_step(0.7), 1.0);
        assert_eq!(nice_step(1.1), 2.0);
        assert_eq!(nice_step(3.0), 5.0);
        assert_eq!(nice_step(6.0), 10.0);
        assert_eq!(nice_step(17.0), 20.0);
        assert_eq!(nice_step(0.0), 1.0);
        assert_eq!(nice_step(-3.0), 1.0);
    }

    #[test]
    fn linear_ticks_cover_unit_interval() {
        let t = linear_ticks(0.0, 1.0, 8);
        assert_eq!(t.first(), Some(&0.0));
        assert_eq!(t.last(), Some(&1.0));
        assert!(t.len() >= 5 && t.len() <= 9, "got {t:?}");
        assert!(t.windows(2).all(|w| w[1] > w[0]));
        assert_eq!(linear_ticks(2.0, 2.0, 8), vec![2.0]);
        assert_eq!(linear_ticks(5.0, 1.0, 8), vec![5.0]);
    }

    #[test]
    fn format_g4_matches_c_printf_semantics() {
        assert_eq!(format_g4(0.0), "0");
        assert_eq!(format_g4(0.5), "0.5");
        assert_eq!(format_g4(0.00001), "1e-05");
        assert_eq!(format_g4(1000.0), "1000");
        assert_eq!(format_g4(1234.5), "1234");
        assert_eq!(format_g4(12345.0), "1.234e+04");
        assert_eq!(format_g4(100000.0), "1e+05");
        assert_eq!(format_g4(-12345.0), "-1.234e+04");
        assert_eq!(format_g4(9999.0), "9999");
        assert_eq!(format_g4(f64::NAN), "NaN");
        assert_eq!(format_g4(f64::INFINITY), "Inf");
    }

    #[test]
    fn pow10_table_matches_literals() {
        assert_eq!(pow10(0), 1.0);
        assert_eq!(pow10(23), 1.0000000000000001e23);
        assert_eq!(pow10(210), 1.0000000000000001e210);
        assert_eq!(pow10(-5), 1e-5);
        assert_eq!(pow10(-308), 1e-308);
        assert_eq!(pow10(309), f64::INFINITY);
        assert_eq!(pow10(-309), 0.0);
        // هر توانِ جدول در دههٔ خودش است (گردکردن صحیح، نه powi)
        for k in -300..=300 {
            assert_eq!(floor_log10(pow10(k)), k, "10^{k}");
        }
    }

    #[test]
    fn floor_log10_is_exact_at_powers_of_ten() {
        for k in -300..=300 {
            let v = pow10(k);
            assert_eq!(floor_log10(v), k, "10^{k}");
            assert_eq!(floor_log10(v * 9.999), k, "just below 10^{}", k + 1);
        }
        assert_eq!(floor_log10(0.000123), -4);
        assert_eq!(floor_log10(999.0), 2);
        assert_eq!(floor_log10(1.5), 0);
    }

    #[test]
    fn tickaligned_matches_matlab_reference_cases() {
        // اسکریپت کاربر: y داده 3.676..10 → [3 10] گام ۱
        let s = auto_scale(3.676, 10.0, false);
        assert_scale(&s, [3.0, 10.0], &[3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0]);
        assert_eq!(labels(&s), ["3", "4", "5", "6", "7", "8", "9", "10"]);
        // x داده 0..0.1 → [0 0.1] گام ۰.۰۲
        let s = auto_scale(0.0, 0.1, false);
        assert_scale(&s, [0.0, 0.1], &[0.0, 0.02, 0.04, 0.06, 0.08, 0.1]);
        assert_eq!(labels(&s), ["0", "0.02", "0.04", "0.06", "0.08", "0.1"]);
        // گذرهٔ دوم گام را از حدود کروشه‌ای بازمی‌حساب کند
        assert_scale(
            &auto_scale(0.0, 150.0, false),
            [0.0, 200.0],
            &[0.0, 50.0, 100.0, 150.0, 200.0],
        );
        assert_scale(
            &auto_scale(0.123, 0.456, false),
            [0.1, 0.5],
            &[0.1, 0.2, 0.3, 0.4, 0.5],
        );
        // بازهٔ صفر
        assert_scale(
            &auto_scale(0.0, 0.0, false),
            [-1.0, 1.0],
            &[-1.0, -0.5, 0.0, 0.5, 1.0],
        );
        assert_scale(
            &auto_scale(2.0, 2.0, false),
            [1.8, 2.2],
            &[1.8, 1.9, 2.0, 2.1, 2.2],
        );
        // گردکردن IEEE مثل Octave: 2.3..2.85 → [2.2 3.0] با ۹ تیک گام ۰.۱
        let s = auto_scale(2.3, 2.85, false);
        assert_scale(
            &s,
            [2.2, 3.0],
            &[2.2, 2.3, 2.4, 2.5, 2.6, 2.7, 2.8, 2.9, 3.0],
        );
        assert_eq!(
            labels(&s),
            ["2.2", "2.3", "2.4", "2.5", "2.6", "2.7", "2.8", "2.9", "3"]
        );
        // بزرگ
        let s = auto_scale(1e6, 5e6, false);
        assert_scale(&s, [1e6, 5e6], &[1e6, 2e6, 3e6, 4e6, 5e6]);
        assert_eq!(s.exponent, Some(6));
        assert_eq!(labels(&s), ["1", "2", "3", "4", "5"]);
    }

    #[test]
    fn exponent_labels_follow_matlab_rule() {
        let s = auto_scale(0.0, 2e4, false);
        assert_eq!(s.exponent, Some(4));
        assert_eq!(labels(&s), ["0", "0.5", "1", "1.5", "2"]);
        let s = auto_scale(0.0, 8e3, false);
        assert_eq!(s.exponent, None);
        assert_eq!(labels(&s), ["0", "2000", "4000", "6000", "8000"]);
        // 1e-5/2e-6 در اعشار = 5.0000…1 → ceil = 6 (رفتار Octave) ⇒ ۷ تیک
        let s = auto_scale(0.0, 1e-5, false);
        assert_eq!(s.exponent, Some(-5));
        let l = labels(&s);
        assert_eq!(&l[..6], ["0", "0.2", "0.4", "0.6", "0.8", "1"]);
        assert_eq!(l.len(), 7);
        let s = auto_scale(0.0, 0.0002, false);
        assert_eq!(s.exponent, Some(-4));
        assert_eq!(labels(&s), ["0", "0.5", "1", "1.5", "2"]);
    }

    #[test]
    fn format_short_uses_five_significant_digits() {
        assert_eq!(format_short(0.1 + 0.2), "0.3");
        assert_eq!(format_short(1234.5), "1234.5");
        assert_eq!(format_short(123.456), "123.46");
        assert_eq!(format_short(1e-4), "0.0001");
        assert_eq!(format_short(12345.678), "12346");
        assert_eq!(format_short(std::f64::consts::PI), "3.1416");
        assert_eq!(format_short(-0.0), "0");
        assert_eq!(format_short(100.0), "100");
        assert_eq!(format_short(2.0000000000000004), "2");
    }

    #[test]
    fn manual_limits_keep_bounds_and_inner_ticks() {
        // تست خودِ Octave (bug #45356): xlim([4.75 8.5]) → تیک‌های 5..8
        let s = scale_for_limits([4.75, 8.5], false);
        assert_scale(&s, [4.75, 8.5], &[5.0, 6.0, 7.0, 8.0]);
        let s = scale_for_limits([0.0, 0.1], false);
        assert_scale(&s, [0.0, 0.1], &[0.0, 0.02, 0.04, 0.06, 0.08, 0.1]);
    }

    #[test]
    fn minor_ticks_between_majors_and_up_to_limits() {
        let s = auto_scale(0.0, 10.0, false);
        assert_eq!(s.minor.first(), Some(&0.4));
        assert!(s.minor.iter().any(|m| (*m - 1.2).abs() < 1e-9));
        assert!(s.minor.iter().all(|m| *m > 0.0 && *m < 10.0));
        // حدود دستی پهن‌تر از تیک‌ها → فرعی‌های زیر/بالا هم ساخته می‌شوند
        let s = scale_for_limits([-1.0, 11.0], false);
        assert_scale(&s, [-1.0, 11.0], &[0.0, 2.0, 4.0, 6.0, 8.0, 10.0]);
        assert!(s.minor.iter().any(|m| *m < 0.0));
        assert!(s.minor.iter().any(|m| *m > 10.0));
    }

    #[test]
    fn log_scale_uses_decades_with_tex_labels() {
        let s = auto_scale(0.01, 100.0, true);
        assert_scale(&s, [0.01, 100.0], &[0.01, 0.1, 1.0, 10.0, 100.0]);
        assert_eq!(
            labels(&s),
            ["10^{-2}", "10^{-1}", "10^{0}", "10^{1}", "10^{2}"]
        );
        assert_eq!(s.exponent, None);
        assert_eq!(s.minor.len(), 8 * 4);
        // کمتر از یک دهه → دهه‌های کامل اطراف
        let s = auto_scale(2.0, 8.0, true);
        assert_scale(&s, [1.0, 10.0], &[1.0, 10.0]);
        // حدود دستی
        let s = scale_for_limits([1.0, 1000.0], true);
        assert_scale(&s, [1.0, 1000.0], &[1.0, 10.0, 100.0, 1000.0]);
        let s = scale_for_limits([2.0, 8.0], true);
        assert!(s.major.is_empty());
        assert!(!s.minor.is_empty());
    }

    #[test]
    fn sorted_input_not_required() {
        let a = auto_scale(3.0, 9.0, false);
        let b = auto_scale(9.0, 3.0, false);
        assert_scale(&b, a.limits, &positions(&a));
    }
}
