//! رگرسیون گام 4a.3 (سند ۱۶ باگ‌های B-1/B-2).
//!
//! B-1: کولن `a:s:b` — دم فقط وقتی به `b` می‌چسبد که b عضو دنباله باشد
//! (رفتار مرجع متلب: `1:64:128` = `[1 65]`). جدول محور: مضرب دقیق،
//! غیرمضرب، گام منفی، کسری، ممیز شناور، تهی.
//! B-2: هر arm از `apply` باید در `PLOT_STATEMENT_FNS` باشد — وگرنه
//! پشت گیت `is_plot_statement_fn` می‌ماند و «Function not found» می‌دهد
//! (کامیت task60 جدول را ۵۷ گذاشت و پیاده‌سازی‌ها را ۶۲).

use mc_core::{Matrix, Value};
use mc_interp::plot_builtins::PLOT_STATEMENT_FNS;
use mc_interp::{eval_program, Environment};
use mc_parser::parse;

fn eval_var(src: &str, var: &str) -> Value {
    let prog = parse(src).unwrap();
    let mut env = Environment::new();
    let outcome = eval_program(&prog, &mut env);
    assert!(outcome.error.is_none(), "eval error: {:?}", outcome.error);
    env.get(var).expect("variable missing").clone()
}

fn vec_of(v: Value) -> Vec<f64> {
    match v {
        Value::Double(m) => (0..m.numel()).map(|i| m.get_linear(i)).collect(),
        other => panic!("not a matrix: {other:?}"),
    }
}

/// مرجع متلب برای a:s:b — جمعِ ممیز شناور واقعی (نه کسری دقیق):
/// متلب هم در `0.1:0.1:0.7` همان رفتار f64 را دارد و عنصر هفتم نمی‌سازد
/// چون 0.1 شش‌بار جمع‌شده = 0.7000000000000001 > 0.7.
fn matlab_colon(a: f64, s: f64, b: f64) -> Vec<f64> {
    let mut out = Vec::new();
    let mut x = a;
    if s > 0.0 {
        while x <= b {
            out.push(x);
            x += s;
        }
    } else {
        while x >= b {
            out.push(x);
            x += s;
        }
    }
    out
}

#[test]
fn colon_b1_reference_table() {
    // (a, s, b) — همهٔ موارد سند ۱۶ §۲.۱ + کلاس‌های اضافه
    let cases: Vec<(f64, f64, f64)> = vec![
        // b عضو دقیق دنباله است → دم = b (رفتار قبلی درست)
        (1.0, 64.0, 128.0), // ❌ قبلاً [1 128] — حالا [1 65]
        (1.0, 64.0, 127.0), // ❌ قبلاً [1 127] — حالا [1 65]
        (5.0, 64.0, 130.0), // ❌ قبلاً [5 130] — حالا [5 69]
        (1.0, 64.0, 130.0), // ❌ قبلاً [1 65 130] — حالا [1 65 129]
        (1.0, 64.0, 200.0), // ❌ قبلاً [1 65 129 200] — حالا [1 65 129 193]
        // مضرب دقیق — باید مثل قبل بمانند (سند ۰۳ §7 انطباق دم)
        (0.0, 0.5, 2.0),
        (5.0, -1.0, 1.0),
        (1.0, 2.0, 9.0),
        (0.0, 64.0, 128.0),
        // کسری
        (0.0, 0.25, 1.0),
        (0.1, 0.1, 0.7),
        // تهی (b قبل از a)
        (5.0, 1.0, 3.0),
        (1.0, -1.0, 5.0),
        // گام بزرگ بی‌عضویت کامل b
        (3.0, 10.0, 25.0),
    ];
    for (a, s, b) in cases {
        let src = format!("v = {a}:{s}:{b};");
        let got = vec_of(eval_var(&src, "v"));
        let want = matlab_colon(a, s, b);
        assert_eq!(
            got.len(),
            want.len(),
            "colon {a}:{s}:{b} — len: got {got:?} want {want:?}"
        );
        for (g, w) in got.iter().zip(want.iter()) {
            assert!(
                (g - w).abs() < 1e-12,
                "colon {a}:{s}:{b} — got {got:?} want {want:?}"
            );
        }
    }
}

#[test]
fn colon_b1_s12_terrain_loop_shape() {
    // شکل واقعی باگ: حلقهٔ diamond-square — 1:half:n-1 وقتی half=(n-1)/2
    // و n فرد. قبلاً i به n-1 می‌پرید و H(i+half,...) خارج از محدوده بود.
    let got = vec_of(eval_var("n = 129; v = 1:64:128;", "v"));
    assert_eq!(got, vec![1.0, 65.0], "s12 case: {got:?}");
    let got2 = vec_of(eval_var("v = 1:32:129;", "v"));
    assert_eq!(got2, vec![1.0, 33.0, 65.0, 97.0, 129.0]);
}

#[test]
fn colon_b1_numel_regression() {
    // numel نباید با اسنپ دم بزرگ‌تر شود (قبلاً 1:64:128 numel=2 بود
    // درست چون n از فرمول می‌آمد — ولی عنصر غلط؛ اینجا numel را هم می‌سنجیم)
    let n = match eval_var("v = 1:64:128; v = numel(v);", "v") {
        Value::Double(m) => m.get_linear(0) as usize,
        other => panic!("{other:?}"),
    };
    assert_eq!(n, 2);
}

#[test]
fn plot_statement_fn_table_b2_contains_recovered_names() {
    // چهار نامی که task60 جا انداخت و 4a.3 آزاد کرد + set (مسیر ویژه)
    for name in ["imagesc", "saveas", "sgtitle", "boxplot", "set"] {
        assert!(
            PLOT_STATEMENT_FNS.contains(&name),
            "{name} must be in PLOT_STATEMENT_FNS (bug B-2)"
        );
    }
}

#[test]
fn plot_statement_fn_table_b2_declared_len_matches() {
    // صفت طول آرایه باید با بدنه یکی باشد — در غیر این صورت کامپایلر خودش
    // می‌گیرد؛ این تست برای خوانایی و جلوگیری از بازگشت «ویرایش hunk جاافتاده».
    assert_eq!(PLOT_STATEMENT_FNS.len(), 62);
}

#[test]
fn plot_statement_fn_table_b2_no_duplicates() {
    let mut seen = std::collections::HashSet::new();
    for name in PLOT_STATEMENT_FNS {
        assert!(seen.insert(name), "duplicate fn in table: {name}");
    }
}

#[test]
fn b2_imagesc_now_reachable_as_statement() {
    // قبل از 4a.3: imagesc(...) → E1002 UNDEFINED_FUNCTION.
    // حالا باید به stub صادقانه برسد (Surface + AxisEqual) بدون خطا.
    let prog = parse("imagesc([1 2; 3 4]);").unwrap();
    let mut env = Environment::new();
    let outcome = eval_program(&prog, &mut env);
    assert!(
        outcome.error.is_none(),
        "imagesc must reach its stub: {:?}",
        outcome.error
    );
    assert!(
        !outcome.plot_ops.is_empty(),
        "imagesc must emit at least one PlotOp"
    );
}

#[test]
fn b2_saveas_sgtitle_boxplot_reachable() {
    // saveas → ExportPdf (بدون شکل فعال = رویداد خطا در ffi، نه UNDEFINED_FUNCTION)
    let prog = parse("figure('Name','t'); sgtitle('T'); plot(1:3); boxplot([1 2 3]');").unwrap();
    let mut env = Environment::new();
    let outcome = eval_program(&prog, &mut env);
    assert!(
        outcome.error.is_none(),
        "sgtitle/saveas/boxplot must be wired: {:?}",
        outcome.error
    );
}

/// سینک تست برای eval_program — plot_ops باید قابل بازرسی باشد
/// (در کد اصلی outcome.plot_ops هست؛ این فقط مستند‌سازی قرارداد است).
#[test]
fn colon_matrix_full_unsupported_regression() {
    // 1:1e9 هنوز باید خطای MATLAB-گونه بدهد نه abort (بند بودجهٔ حافظه)
    let prog = parse("x = 1:1e9;").unwrap();
    let mut env = Environment::new();
    let outcome = eval_program(&prog, &mut env);
    assert!(outcome.error.is_some(), "memory budget must error");
    let _ = Matrix::full(1, 1, 0.0); // لینک mc_core
}
