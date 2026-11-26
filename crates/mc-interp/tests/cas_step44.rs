//! گام 4.4/CAS-3 فاز ۳ — سیم‌کشی مفسر: `dsolve` نت‌دار متلب و `vpa`
//! (سند ۰۵ §۹؛ جدول زبان سند ۰۳).
//!
//! پوشش: dsolve با نت‌دار ('D2y + y = 0') روی کلاس‌های سبز موتور —
//! دموی ROADMAP (D2y+y=0)، همگن گویا/مضاعف/مختلط/درجهٔ ۳، خطی مرتبهٔ اول
//! با exp، جداپذیر با exp(y)، تشدید، خروج صادقانه (بدون مشتق، دو مجهول،
//! شناسهٔ چندحرفی ناشناخته، مرتبهٔ صفر)؛ فرم Sym کانونی مستقیم؛ vpa:
//! گویای دقیق با ارقام معنی‌دار، Real، پیش‌فرض ۳۲ رقم، خطای نمادین
//! صادقانه، مرز ارقام.

use mc_core::Value;
use mc_interp::{eval_program, Environment};
use mc_parser::parse;

fn run(src: &str) -> Environment {
    let prog = parse(src).expect("parse");
    let mut env = Environment::new();
    let out = eval_program(&prog, &mut env);
    assert!(out.error.is_none(), "engine error: {:?}", out.error);
    env
}

fn run_err(src: &str) -> mc_core::McError {
    let prog = match parse(src) {
        Ok(p) => p,
        Err(e) => return e,
    };
    let mut env = Environment::new();
    let out = eval_program(&prog, &mut env);
    out.error.expect("expected an error")
}

fn value(env: &Environment, name: &str) -> Value {
    env.get(name)
        .unwrap_or_else(|| panic!("متغیر {name} تعریف نشده"))
        .clone()
}

fn list_strs(env: &Environment, name: &str) -> Vec<String> {
    match value(env, name) {
        Value::List(vs) => vs
            .iter()
            .map(|v| match v {
                Value::Sym(s) => mc_cas::sym_display(s),
                other => panic!("عضو لیست سمبولیک نیست: {other:?}"),
            })
            .collect(),
        other => panic!("{name} لیست نیست: {other:?}"),
    }
}

fn char_str(env: &Environment, name: &str) -> String {
    match value(env, name) {
        Value::Char(s) => s,
        other => panic!("{name} کاراکتری نیست: {other:?}"),
    }
}

#[test]
fn dsolve_demo_d2y_plus_y() {
    // دموی ROADMAP — جواب عمومی نوسان‌گر آزاد
    let env = run("r = dsolve('D2y + y = 0');");
    let v = list_strs(&env, "r");
    assert_eq!(v.len(), 1);
    assert_eq!(v[0], "C1*cos(x) + C2*sin(x)");
}

#[test]
fn dsolve_linear_first_order_with_exp() {
    let env = run("r = dsolve('Dy + y = exp(x)');");
    let v = list_strs(&env, "r");
    assert_eq!(v.len(), 1);
    // (e^(2x)/2 + C1)·e^(−x) پس از ساده‌سازی — ورفای موتور داخل dsolve
    assert_eq!(v[0], "1/2*exp(x) + C1/(exp(x))");
}

#[test]
fn dsolve_homogeneous_classes() {
    // گویا: جذرهای ۲ و ۱
    let env = run("r1 = dsolve('D2y - 3*Dy + 2*y = 0');");
    let v1 = list_strs(&env, "r1");
    assert_eq!(v1.len(), 1);
    assert_eq!(v1[0], "C1*exp(2*x) + C2*exp(x)");
    // مضاعف: جذر −۱ دوبرابر
    let env = run("r2 = dsolve('D2y + 2*Dy + y = 0');");
    let v2 = list_strs(&env, "r2");
    assert_eq!(v2[0], "C1*exp(-x) + C2*x*exp(-x)");
    // درجهٔ ۳ با جذر مضاعف صفر
    let env = run("r3 = dsolve('D3y = 0');");
    let v3 = list_strs(&env, "r3");
    assert_eq!(v3[0], "C1 + C2*x + C3*x^2");
}

#[test]
fn dsolve_separable_with_exp_of_y() {
    // y' = x·e^y → y = log(x²/2 + C1) — ورفای موتور داخل dsolve انجام شده
    let env = run("r = dsolve('Dy = x*exp(y)');");
    let v = list_strs(&env, "r");
    assert_eq!(v.len(), 1);
    assert_eq!(v[0], "-log(-1/2*x^2 - C1)");
}

#[test]
fn dsolve_resonant_undetermined() {
    // y'' + y = sin(x) → جواب خصوصی با تشدید: باید x·cos(x) داشته باشد
    let env = run("r = dsolve('D2y + y = sin(x)');");
    let v = list_strs(&env, "r");
    assert_eq!(v[0], "-1/2*x*cos(x) + C1*cos(x) + C2*sin(x)");
}

#[test]
fn dsolve_complex_roots() {
    // y'' + 4y' + 13y = 0 → e^(−2x)(C1·cos(3x) + C2·sin(3x))
    let env = run("r = dsolve('D2y + 4*Dy + 13*y = 0');");
    let v = list_strs(&env, "r");
    assert_eq!(v[0], "C1*cos(3*x)*exp(-2*x) + C2*exp(-2*x)*sin(3*x)");
}

#[test]
fn dsolve_independent_var_argument() {
    // متغیر مستقل t: جواب باید بر حسب t باشد
    let env = run("r = dsolve('Dy + y = 0', 't');");
    let v = list_strs(&env, "r");
    assert_eq!(v[0], "C1/(exp(t))");
}

#[test]
fn dsolve_honest_failures() {
    // بدون مشتق — معادلهٔ دیفرانسیل نیست
    let e = run_err("r = dsolve('y = x');");
    assert!(format!("{e:?}").contains("no derivative"), "{e:?}");
    // شناسهٔ چندحرفی ناشناخته (گیر تایپو)
    let e = run_err("r = dsolve('Dy = abc');");
    assert!(format!("{e:?}").contains("unknown identifier"), "{e:?}");
    // مرتبهٔ صفر
    let e = run_err("r = dsolve('D0y + y = 0');");
    assert!(format!("{e:?}").contains("at least 1"), "{e:?}");
    // دو مجهول در نت‌دار
    let e = run_err("r = dsolve('Dy + Dz = 0');");
    assert!(
        format!("{e:?}").contains("more than one dependent"),
        "{e:?}"
    );
}

#[test]
fn vpa_exact_rational_digits() {
    let env = run("r = vpa(sym(1)/sym(3), 10);");
    assert_eq!(char_str(&env, "r"), "0.3333333333");
    let env = run("r = vpa(sym(1)/sym(4), 5);");
    assert_eq!(char_str(&env, "r"), "0.25000");
    let env = run("r = vpa(sym(2)/sym(3), 3);");
    assert_eq!(char_str(&env, "r"), "0.667");
    let env = run("r = vpa(sym(-1)/sym(8), 4);");
    assert_eq!(char_str(&env, "r"), "-0.1250");
}

#[test]
fn vpa_default_32_and_real() {
    let env = run("r = vpa(sym(1)/sym(3));");
    let s = char_str(&env, "r");
    assert_eq!(s.len(), 34, "0. + ۳۲ رقم: {s}"); // "0." + ۳۲ رقم
    let env = run("r = vpa(sym(2), 6);");
    assert_eq!(char_str(&env, "r"), "2.00000");
}

#[test]
fn vpa_honest_failures() {
    // نمادین → خطای صادقانه
    let e = run_err("r = vpa(sym('x') + 1, 10);");
    assert!(format!("{e:?}").contains("free symbols"), "{e:?}");
    // ارقام نامعتبر
    let e = run_err("r = vpa(sym(1), 0);");
    assert!(
        format!("{e:?}").contains("digits") || format!("{e:?}").contains("positive"),
        "{e:?}"
    );
    let e = run_err("r = vpa(sym(1), 300);");
    assert!(
        format!("{e:?}").contains("digits") || format!("{e:?}").contains("200"),
        "{e:?}"
    );
}
