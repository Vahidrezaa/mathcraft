//! کورپوس طلای P2 — حلگرها/درون‌یابی/چندجمله‌ای/آمار (سند ۰۸ §2).
//!
//! مراجع:
//! - موارد تحلیلی: مقدار بستهٔ ریاضی (exp(−2)، √π، √2، ...) — تلورانس 1e-6.
//! - van der Pol μ=1000: پین نقطه‌ای مستقل = مثلث‌بازی سه‌حلگری صلب scipy 1.14.1
//!   (Radau rtol=1e-10/atol=1e-13 + BDF/LSODA rtol=1e-8، پراکندگی ≤ 2.3e-7 —
//!   test-corpus/references/p2_13_vanderpol_mu1000.json)؛ اکتاو ode45 غیرعملی
//!   اندازه‌گیری شد (پروب [0,300] > ۵ دقیقه) و MATLAB واقعی در دسترس نیست —
//!   تلورانس موتور ≈ ۱۴-۸۵× دلتای مشاهده‌شده (دو تطبیقی DP54 با توالی گام متفاوت).
//! - RNG عمداً در کورپوس Octave-مقایسه‌ای نیست (سازگاری بیت‌به‌بیت هدف
//!   نیست — سند ۰۴ §7/COMPATIBILITY)؛ تکرارپذیری در تست واحد rng پوشش دارد.

use mc_interp::{eval_program, Environment};
use mc_parser::parse;

fn run(src: &str, var: &str) -> f64 {
    let prog = parse(src).expect("parse");
    let mut env = Environment::new();
    let out = eval_program(&prog, &mut env);
    assert!(out.error.is_none(), "engine error: {:?}", out.error);
    match env.get(var) {
        Some(mc_core::Value::Double(m)) if m.is_scalar() => m.get(0, 0),
        other => panic!("'{var}' is not a scalar: {other:?}"),
    }
}

fn run_vec(src: &str, var: &str) -> Vec<f64> {
    let prog = parse(src).expect("parse");
    let mut env = Environment::new();
    let out = eval_program(&prog, &mut env);
    assert!(out.error.is_none(), "engine error: {:?}", out.error);
    match env.get(var) {
        Some(mc_core::Value::Double(m)) => (0..m.numel()).map(|k| m.get_linear(k)).collect(),
        other => panic!("'{var}' is not a vector: {other:?}"),
    }
}

fn approx(a: f64, b: f64, tol: f64) -> bool {
    (a - b).abs() <= tol * b.abs().max(1.0)
}

macro_rules! src {
    ($f:literal) => {
        include_str!(concat!("../../../test-corpus/scripts/", $f))
    };
}

// ---------- ode ----------

#[test]
fn p2_ode45_exponential_decay() {
    // y' = −y، y(0)=1 → y(2) = e^{−2}
    let y = run(src!("p2_01_ode45_decay.m"), "y_end");
    assert!(approx(y, (-2.0_f64).exp(), 1e-5), "y(2) = {y}");
}

#[test]
fn p2_ode23_matches_loose_tolerance() {
    // y' = y·sin(t)، y(0)=1 → y(2) = exp(1 − cos 2) (کلوزفورم)
    let y = run(src!("p2_02_ode23_sine.m"), "y_end");
    let want = (1.0 - 2.0_f64.cos()).exp();
    assert!(approx(y, want, 1e-3), "y(2) = {y} want {want}");
}

#[test]
fn p2_ode45_multioutput_t_y() {
    // [T, Y] = ode45 — T ستون n×1 و Y ستون n×1 (y0 اسکالر) — سمانتیک متلب
    let prog = parse(src!("p2_03_ode45_multiout.m")).expect("parse");
    let mut env = Environment::new();
    let out = eval_program(&prog, &mut env);
    assert!(out.error.is_none(), "engine error: {:?}", out.error);
    let t = env.get("T").expect("T missing");
    let y = env.get("Y").expect("Y missing");
    let (tr, tc) = t.shape();
    let (yr, yc) = y.shape();
    assert_eq!(tc, 1, "T must be a column");
    assert_eq!((yr, yc), (tr, 1), "Y must match T rows");
    assert!(tr >= 2, "at least two steps");
}

// ---------- integral / fzero / roots ----------

#[test]
fn p2_integral_gaussian() {
    // ∫_{−3}^{3} e^{−x²} = √π
    let q = run(src!("p2_04_integral_gaussian.m"), "q");
    assert!(approx(q, std::f64::consts::PI.sqrt(), 1e-8), "q = {q}");
}

#[test]
fn p2_integral_half_infinite() {
    // ∫_0^∞ e^{−x} dx = 1
    let q = run(src!("p2_05_integral_infinite.m"), "q");
    assert!(approx(q, 1.0, 1e-7), "q = {q}");
}

#[test]
fn p2_fzero_sqrt2() {
    let x = run(src!("p2_06_fzero_sqrt2.m"), "x");
    assert!(approx(x, std::f64::consts::SQRT_2, 1e-10), "x = {x}");
}

#[test]
fn p2_roots_quartic_real() {
    // x⁴ − 10x³ + 35x² − 50x + 24 = (x−1)(x−2)(x−3)(x−4)
    let rr = run_vec(src!("p2_07_roots_quartic.m"), "rre");
    let mut sorted = rr;
    sorted.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let want = [1.0, 2.0, 3.0, 4.0];
    for (g, w) in sorted.iter().zip(want.iter()) {
        assert!(approx(*g, *w, 1e-7), "root {g} vs {w}");
    }
    // بخش موهومی ~0
    let ri = run_vec(src!("p2_07_roots_quartic.m"), "rim");
    for i in ri {
        assert!(i.abs() < 1e-7, "imag {i}");
    }
}

#[test]
fn p2_roots_complex_pair() {
    // x² + 1 = 0 → ±i
    let ri = run_vec(src!("p2_08_roots_complex.m"), "rim");
    let mut s = ri;
    s.sort_by(|a, b| a.partial_cmp(b).unwrap());
    assert!(
        approx(s[0], -1.0, 1e-9) && approx(s[1], 1.0, 1e-9),
        "imag {s:?}"
    );
}

// ---------- interp1 / polyfit ----------

#[test]
fn p2_interp1_linear_exact() {
    let v = run(src!("p2_09_interp1_linear.m"), "vq");
    assert!(approx(v, 2.5, 1e-12), "vq = {v}");
}

#[test]
fn p2_polyfit_quadratic_recovery() {
    // y = 2x² − x + 3 → بازیابی ضرایب
    let p = run_vec(src!("p2_10_polyfit_quad.m"), "p");
    assert_eq!(p.len(), 3);
    assert!(approx(p[0], 2.0, 1e-9), "p = {p:?}");
    assert!(approx(p[1], -1.0, 1e-9));
    assert!(approx(p[2], 3.0, 1e-9));
}

#[test]
fn p2_conv_deconv_roundtrip() {
    let q = run_vec(src!("p2_11_conv_deconv.m"), "q");
    // deconv(conv(u,v), v) = u
    let want = [1.0, 2.0, 3.0];
    for (g, w) in q.iter().zip(want.iter()) {
        assert!(approx(*g, *w, 1e-9), "q = {q:?}");
    }
}

// ---------- آمار ----------

#[test]
fn p2_stats_descriptives() {
    // median/std/var/cov/corrcoef روی دادهٔ قطعی
    let med = run(src!("p2_12_stats_basic.m"), "med");
    assert!(approx(med, 3.0, 1e-12), "med = {med}");
    let s = run(src!("p2_12_stats_basic.m"), "sd");
    // var نمونه (n−1): 10/4 = 2.5 → std = √2.5
    assert!(approx(s, 2.5_f64.sqrt(), 1e-12), "sd = {s}");
    let r = run(src!("p2_12_stats_basic.m"), "rho");
    assert!(approx(r, 1.0, 1e-12), "rho = {r}");
}

// ---------- van der Pol μ=1000 (DoD — پین نقطه‌ای مستقل، تسک ۵ گام 2.6) ----------

// مرجع پین‌شده — همان اعداد test-corpus/references/p2_13_vanderpol_mu1000.json
// (مثلث‌بازی scipy: Radau + BDF + LSODA). ثابت‌ها عمداً literal‌اند (بدون
// وابستگی جدید — Cargo.lock دست‌نخورده) و گارد contains هر واگرایی فایل/تست
// را می‌شکند؛ گارد انسجام پایین، ویرایش تک‌مقداری ثابت‌ها را ناممکن می‌کند.
const VDP_REF: (f64, f64, f64) = (
    -1.5106069367440798,
    0.0011783800007309784,
    2.0000729660024676,
);
const VDP_BDF: (f64, f64, f64) = (
    -1.5106067863622619,
    0.0011783803010558481,
    2.0000729677665627,
);
const VDP_LSODA: (f64, f64, f64) = (
    -1.5106067087852515,
    0.0011783804559862673,
    2.000072959334575,
);

#[test]
fn p2_ode45_vanderpol_mu1000() {
    // DoD سند ۰۷ — van der Pol μ=1000 روی [0, 3000] (بازهٔ مثال مرجع متلب):
    // پین نقطه‌ای بدون MATLAB واقعی (تصمیم چت کاربر) — مرجع و منشأ کامل در
    // JSON مرجع (مثلث‌بازی سه‌حلگری صلب scipy؛ اکتاو غیرعملی اندازه‌گیری شد).
    let rf = include_str!("../../../test-corpus/references/p2_13_vanderpol_mu1000.json");
    assert!(
        rf.contains("-1.5106069367440798"),
        "reference json out of sync (y1)"
    );
    assert!(
        rf.contains("0.0011783800007309784"),
        "reference json out of sync (y2)"
    );
    assert!(
        rf.contains("2.0000729660024676"),
        "reference json out of sync (ymax)"
    );
    // گارد انسجام مثلث مرجع (تلورانس‌ها در JSON: 5e-6 / 1e-8 / 1e-7):
    assert!(
        (VDP_REF.0 - VDP_BDF.0).abs() < 5e-6 && (VDP_REF.0 - VDP_LSODA.0).abs() < 5e-6,
        "y1 spread broken"
    );
    assert!(
        (VDP_REF.1 - VDP_BDF.1).abs() < 1e-8 && (VDP_REF.1 - VDP_LSODA.1).abs() < 1e-8,
        "y2 spread broken"
    );
    assert!(
        (VDP_REF.2 - VDP_BDF.2).abs() < 1e-7 && (VDP_REF.2 - VDP_LSODA.2).abs() < 1e-7,
        "ymax spread broken"
    );

    // r10 — یک اجرای واحد به‌جای سه اجرای جدا: این تست قبلاً کل بازهٔ
    // [0,3000] را سه بار می‌رخاند (هر run یک eval_program کامل است —
    // حلگر خودش در release فقط ~۰.۶s است ولی هر run×۳ با کل زنجیرهٔ
    // مفسر + ۱.۷M گامِ سری‌سازی خروجی، ۹۷s می‌شد). اکنون env را یک بار
    // می‌سازیم و هر سه متغیر را از همان env می‌خوانیم — همان دقت،
    // یک‌سومِ زمان. رفتار run() از بقیهٔ تست‌ها پوشش داده می‌شود.
    let vdp_src = src!("p2_13_vanderpol_mu1000.m");
    let vdp_prog = parse(vdp_src).expect("parse");
    let mut vdp_env = Environment::new();
    let vdp_out = eval_program(&vdp_prog, &mut vdp_env);
    assert!(vdp_out.error.is_none(), "engine error: {:?}", vdp_out.error);
    let vdp_scalar = |name: &str| match vdp_env.get(name) {
        Some(mc_core::Value::Double(m)) if m.is_scalar() => m.get(0, 0),
        other => panic!("'{name}' is not a scalar: {other:?}"),
    };
    let y1_3000 = vdp_scalar("y1_end");
    let y2_3000 = vdp_scalar("y2_end");
    let ymax = vdp_scalar("ymax");

    // تطبیق نقطه‌ای موتور با مرجع (تلورانس JSON ≈ ۱۴-۸۵× دلتای مشاهده‌شده):
    let (ref_y1, ref_y2, ref_ymax) = VDP_REF;
    assert!(
        approx(y1_3000, ref_y1, 5e-3),
        "y1(3000) = {y1_3000} vs {ref_y1}"
    );
    assert!(
        approx(y2_3000, ref_y2, 2e-5),
        "y2(3000) = {y2_3000} vs {ref_y2}"
    );
    assert!(approx(ymax, ref_ymax, 1e-3), "ymax = {ymax} vs {ref_ymax}");

    // قیود کیفی قبلی — گارد رژیم (چرخهٔ حدی/فاز آهسته) سرِ جایشان:
    assert!(ymax < 2.2, "y1 max = {ymax}");
    assert!(ymax > 1.9, "limit cycle amplitude collapsed: {ymax}");
    assert!(y2_3000.abs() < 0.1, "slow phase expected, y2 = {y2_3000}");
    assert!(y1_3000.abs() < 2.2, "y1(3000) = {y1_3000}");
}

// ---------- ROADMAP 2.6 — qr/svd چندخروجی، interp2، tril/triu k، Waypoints، hist ----------

fn run_mat(src: &str, var: &str) -> Vec<Vec<f64>> {
    let prog = parse(src).expect("parse");
    let mut env = Environment::new();
    let out = eval_program(&prog, &mut env);
    assert!(out.error.is_none(), "engine error: {:?}", out.error);
    match env.get(var) {
        Some(mc_core::Value::Double(m)) => (0..m.rows())
            .map(|r| (0..m.cols()).map(|c| m.get(r, c)).collect())
            .collect(),
        other => panic!("'{var}' is not a matrix: {other:?}"),
    }
}

#[test]
fn p2_qr_multi_invariants() {
    // p2_14 — [Q,R]=qr: ناورداها (علامت ستون‌ها پیاده‌سازی‌وابسته است)
    let erra = run(src!("p2_14_qr_multi.m"), "errA");
    let errq = run(src!("p2_14_qr_multi.m"), "errQ");
    let errr = run(src!("p2_14_qr_multi.m"), "errR");
    assert!(approx(erra, 0.0, 1e-9), "Q*R−A = {erra}");
    assert!(approx(errq, 0.0, 1e-9), "Q'Q−I = {errq}");
    assert!(approx(errr, 0.0, 1e-12), "tril(R,−1) = {errr}");
}

#[test]
fn p2_svd_multi_invariants_and_analytic_sigma() {
    // p2_15 — [U,S,V]=svd: σ تحلیلی [3;2] + ناورداها
    let s1 = run(src!("p2_15_svd_multi.m"), "sig1");
    let s2 = run(src!("p2_15_svd_multi.m"), "sig2");
    assert!(approx(s1, 3.0, 1e-12), "sigma1 = {s1}");
    assert!(approx(s2, 2.0, 1e-12), "sigma2 = {s2}");
    let erra = run(src!("p2_15_svd_multi.m"), "errA");
    assert!(approx(erra, 0.0, 1e-9), "U·S·V'−A = {erra}");
}

#[test]
fn p2_interp2_linear_plane_exact() {
    // p2_16 — صفحهٔ خطی: دوبعدیِ خطی دقیق است
    let q1 = run(src!("p2_16_interp2_linear.m"), "q1");
    assert!(approx(q1, 16.0, 1e-12), "q1 = {q1}");
    let e = run(src!("p2_16_interp2_linear.m"), "e");
    assert!(approx(e, 0.0, 1e-12), "meshgrid expansion mismatch = {e}");
}

#[test]
fn p2_interp2_nearest() {
    // p2_17
    let q1 = run(src!("p2_17_interp2_nearest.m"), "q1");
    let q2 = run(src!("p2_17_interp2_nearest.m"), "q2");
    assert!(approx(q1, 2.0, 1e-12), "q1 = {q1}");
    assert!(approx(q2, 3.0, 1e-12), "q2 = {q2}");
}

#[test]
fn p2_tril_triu_k_regression() {
    // p2_18 — رگرسیون فیکس علامت k (متلب: k>0 بالای قطر اصلی)
    let l1 = run_mat(src!("p2_18_tril_triu_k.m"), "L1");
    let lm1 = run_mat(src!("p2_18_tril_triu_k.m"), "Lm1");
    let u1 = run_mat(src!("p2_18_tril_triu_k.m"), "U1");
    let um1 = run_mat(src!("p2_18_tril_triu_k.m"), "Um1");
    assert_eq!(
        l1,
        vec![
            vec![1.0, 2.0, 0.0],
            vec![4.0, 5.0, 6.0],
            vec![7.0, 8.0, 9.0]
        ]
    );
    assert_eq!(
        lm1,
        vec![
            vec![0.0, 0.0, 0.0],
            vec![4.0, 0.0, 0.0],
            vec![7.0, 8.0, 0.0]
        ]
    );
    assert_eq!(
        u1,
        vec![
            vec![0.0, 2.0, 3.0],
            vec![0.0, 0.0, 6.0],
            vec![0.0, 0.0, 0.0]
        ]
    );
    assert_eq!(
        um1,
        vec![
            vec![1.0, 2.0, 3.0],
            vec![4.0, 5.0, 6.0],
            vec![0.0, 8.0, 9.0]
        ]
    );
}

#[test]
fn p2_integral_waypoints_analytic() {
    // p2_19 — پله و شکست |x| (خارج از manifest اکتاو — اوراکل تحلیلی)
    let q = run(src!("p2_19_integral_waypoints.m"), "q");
    assert!(approx(q, 1.5, 1e-10), "q = {q}");
    let r = run(src!("p2_19_integral_waypoints.m"), "r");
    assert!(approx(r, 1.0, 1e-10), "r = {r}");
}

#[test]
fn p2_histcounts_histogram_analytic() {
    // p2_20 — مرز بستهٔ راست + bin + BinWidth (خارج از manifest اکتاو)
    let n = run_vec(src!("p2_20_histcounts_edges.m"), "N");
    assert_eq!(n, vec![2.0, 2.0, 2.0], "last bin right-closed");
    let edges = run_vec(src!("p2_20_histcounts_edges.m"), "edges");
    assert_eq!(edges, vec![0.0, 1.0, 2.0, 3.0]);
    let nb = run_vec(src!("p2_20_histcounts_edges.m"), "Nb");
    assert_eq!(nb, vec![2.0, 1.0]);
    let bin = run_vec(src!("p2_20_histcounts_edges.m"), "bin");
    assert_eq!(bin, vec![0.0, 1.0, 1.0, 2.0], "0 = outside (MATLAB)");
    let h = run_vec(src!("p2_20_histcounts_edges.m"), "h");
    assert_eq!(h, vec![1.0, 1.0, 1.0]);
}

// ---------- char type & strings (ROADMAP 2.8 — بندهای ۶/۱۲ ممیزی) ----------

#[test]
fn p2_chars_promote_oracle_octave() {
    // p2_21 — تلفیق مخلوط + ارتقای عددی (اوراکل: Octave 10.3 + سند متلب)
    let mc = run_vec(src!("p2_21_chars_promote.m"), "mc");
    assert_eq!(mc, vec![65.0, 97.0], "[65 'a'] → 'Aa' codes");
    let plus = run_vec(src!("p2_21_chars_promote.m"), "plus");
    assert_eq!(plus, vec![98.0, 99.0, 100.0], "'abc'+1");
    let cc = run(src!("p2_21_chars_promote.m"), "cc");
    assert_eq!(cc, 195.0, "'a'+'b'");
    let mm = run_vec(src!("p2_21_chars_promote.m"), "mm");
    assert_eq!(mm, vec![194.0, 196.0], "'ab'*2 numeric");
    let el = run_vec(src!("p2_21_chars_promote.m"), "el");
    assert_eq!(el, vec![196.0, 198.0], "'ab'+'cd'");
    let dv = run_vec(src!("p2_21_chars_promote.m"), "dv");
    assert_eq!(dv, vec![48.5, 49.0], "'ab'./2");
    let b66 = run(src!("p2_21_chars_promote.m"), "b66");
    assert_eq!(b66, 66.0, "char(66) → 'B'");
}

#[test]
fn p2_chars_index_cmp_oracle_octave() {
    // p2_22 — اندیس‌گذاری/مقایسه/builtinهای رشته (اوراکل: Octave 10.3)
    let second = run(src!("p2_22_chars_index_cmp.m"), "second");
    assert_eq!(second, 101.0, "h(2)");
    let pair = run_vec(src!("p2_22_chars_index_cmp.m"), "pair");
    assert_eq!(pair, vec![104.0, 108.0], "h([1 3])");
    let rev = run_vec(src!("p2_22_chars_index_cmp.m"), "rev");
    assert_eq!(rev, vec![111.0, 108.0, 108.0, 101.0, 104.0], "h(end:-1:1)");
    let eqv = run_vec(src!("p2_22_chars_index_cmp.m"), "eqv");
    assert_eq!(eqv, vec![1.0, 1.0, 0.0], "'abc'=='abd'");
    let ltv = run(src!("p2_22_chars_index_cmp.m"), "ltv");
    assert_eq!(ltv, 1.0, "'a'<'b'");
    let eqc = run(src!("p2_22_chars_index_cmp.m"), "eqc");
    assert_eq!(eqc, 1.0, "'a'==97");
    let is_c = run(src!("p2_22_chars_index_cmp.m"), "is_c");
    assert_eq!(is_c, 1.0, "ischar('abc')");
    let is_d = run(src!("p2_22_chars_index_cmp.m"), "is_d");
    assert_eq!(is_d, 0.0, "ischar(5)");
    let sd = run(src!("p2_22_chars_index_cmp.m"), "sd");
    assert_eq!(sd, 1.5, "str2double('1.5')");
    let bl = run_vec(src!("p2_22_chars_index_cmp.m"), "bl");
    assert_eq!(bl, vec![32.0, 32.0, 32.0], "blanks(3)");
    let ch = run_vec(src!("p2_22_chars_index_cmp.m"), "ch");
    assert_eq!(ch, vec![72.0, 105.0], "char([72 105])");
}

// ---------- structs minimal (ROADMAP 2.9 — بندهای ۶/۱۲→ساختار) ----------

#[test]
fn p2_structs_basics_oracle_octave() {
    // p2_23 — سازنده/فیلد/پویا/builtin حداقلی/خانوادهٔ شکل ۱×۱
    // (اوراکل: Octave 10.3 — probe_structs.m؛ مقادیر قطعی هر دو موتور یکی است)
    let s = src!("p2_23_structs_basics.m");
    assert_eq!(run(s, "a1"), 3.5);
    assert_eq!(run_vec(s, "b3"), vec![2.0, 4.0, 6.0]);
    assert_eq!(run(s, "f1"), 1.0);
    assert_eq!(run(s, "f2"), 0.0);
    assert_eq!(run_vec(s, "g"), vec![1.0, 2.0, 3.0]);
    assert_eq!(run(s, "c9"), 9.0);
    assert_eq!(run(s, "o"), 0.0, "setfield must not mutate the original");
    assert_eq!(run(s, "c7"), 7.0);
    assert_eq!(run(s, "d"), 3.5, "dynamic fieldname s.(nm)");
    assert_eq!(run(s, "e5"), 5.0);
    assert_eq!(run_vec(s, "sz"), vec![1.0, 1.0]);
    assert_eq!(run(s, "cnt"), 1.0);
    assert_eq!(run(s, "cls"), 1.0, "class(s) == 'struct'");
    assert_eq!(run(s, "tyc"), 5.0, "nested auto-vivification");
    assert_eq!(run(s, "eq1"), 1.0, "isequal order-insensitive");
    assert_eq!(run(s, "eq2"), 0.0);
    assert_eq!(run(s, "dv"), 2.0, "duplicate field: last wins");
    assert_eq!(run(s, "n"), 1.0, "for over 1x1 struct iterates once");
    assert_eq!(run(s, "tot"), 3.5);
}

#[test]
fn p2_odeset_rng_struct_analytic() {
    // p2_24 — خارج از manifest اکتاو (عدد مسیر حلگر و دنبالهٔ RNG مخصوص موتور
    // است — الگوی vdp1000/RNG). ناوردا: شکل ساختاری ≡ جفتی، بیت‌به‌بیت.
    let s = src!("p2_24_odeset_rng_struct.m");
    assert_eq!(run(s, "inv"), 0.0, "struct form must equal named-pair form");
    assert!(
        approx(run(s, "err"), 0.0, 1e-6),
        "y(2) vs e^-2: {}",
        run(s, "err")
    );
    assert_eq!(run(s, "rt"), 1e-4, "merge: fresh pairs win");
    assert_eq!(run(s, "at"), 1e-11, "merge keeps other fields");
    assert_eq!(run_vec(s, "rep"), vec![1.0, 1.0], "rng restore replays");
    assert_eq!(run(s, "sd"), 42.0, "Seed field of the status struct");
}

// ---------- chained indexing (ROADMAP 2.10 — بند ۱۳ ممیزی) ----------

#[test]
fn p2_chained_indexing_oracle_octave() {
    // p2_25 — اندیس پسوندی روی نتیجهٔ عبارت (اوراکل: Octave 10.3 —
    // probe_chain210.m). اصطلاح سلولی x(1)(2) عمداً نیست: اکتاو زنجیرهٔ آزاد
    // می‌دهد ولی ما از متلب پیروی می‌کنیم (خطای E4 — chained_step210).
    let s = src!("p2_25_chained_indexing.m");
    assert_eq!(run(s, "a1"), 2.0);
    assert_eq!(run(s, "a2"), 3.0, "end inside chained subs");
    assert_eq!(run_vec(s, "a3"), vec![2.0, 3.0]);
    assert_eq!(run(s, "a4"), 20.0);
    assert_eq!(run(s, "a5"), 3.0);
    assert_eq!(run(s, "b1"), 1.0);
    assert_eq!(run(s, "b2"), 1.0);
    assert_eq!(run(s, "c1"), 7.0, "f(x)(1) anon result");
    assert_eq!(run_vec(s, "c2"), vec![7.0, 7.0]);
    assert_eq!(run(s, "c3"), 6.0);
    assert_eq!(run(s, "d1"), 1.0, "transpose then index");
    assert_eq!(run(s, "d2"), 2.0);
    assert_eq!(run(s, "d3"), 4.0);
    assert_eq!(run(s, "e1"), 98.0, "'abc'(2) = 'b' via codes");
    assert_eq!(run(s, "e2"), 111.0);
    assert_eq!(run_vec(s, "e3"), vec![98.0, 97.0]);
    assert_eq!(run(s, "h1"), 2.0, "s.v(2) field then index");
    assert_eq!(run_vec(s, "h2"), vec![1.0, 3.0]);
    assert_eq!(run(s, "h3"), 3.0);
    assert_eq!(run(s, "h4"), 2.0, "dynamic field then index");
    assert_eq!(run(s, "h5"), 9.0, "s.v(2) = 9 indexed field write");
    assert_eq!(run(s, "h6"), 5.0, "auto-viv from empty: t.b(3)=5");
    assert_eq!(run(s, "h7"), 8.0, "nested indexed field write");
    assert_eq!(
        run_vec(s, "k"),
        vec![1.0, 5.0],
        "index inside matrix literal"
    );
}
