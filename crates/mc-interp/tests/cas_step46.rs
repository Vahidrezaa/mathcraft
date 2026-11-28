//! گام 4.4/CAS-3 فاز ۵ — سیم‌کشی مفسر: `assume` / `assumptions` و
//! اتصال فرض‌های نشست به `simplify` (سند ۰۵ §۳ و §۱۲ — اصل صداقت:
//! قاعدهٔ نیم‌دامنه بدون فرض هرگز؛ با فرض دقیقاً روی همان دامنه).
//!
//! پوشش: با/بدون فرض برای هر قاعدهٔ گیت‌شده (sqrt(x^2)، abs، exp(log)،
//! (sqrt)^2، abs(x^2) زوج، log(exp))، 'clear'، پرس‌وجوی assumptions
//! (همه/تک‌نماد)، خطاهای صادقانه (نوع نامعتبر، نماد برهنه لازم، آریتس،
//! خروج‌گیری از assume).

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

fn sym_str(env: &Environment, name: &str) -> String {
    match value(env, name) {
        Value::Sym(s) => mc_cas::sym_display(&s),
        other => panic!("{name} سمبولیک نیست: {other:?}"),
    }
}

fn char_list(env: &Environment, name: &str) -> Vec<String> {
    match value(env, name) {
        Value::List(vs) => vs
            .iter()
            .map(|v| match v {
                Value::Char(s) => s.clone(),
                other => panic!("عضو Char نیست: {other:?}"),
            })
            .collect(),
        other => panic!("{name} لیست نیست: {other:?}"),
    }
}

#[test]
fn without_assume_guard_stays() {
    // اصل ۵ (سند ۰۵ §۱۲): بدون فرض، قاعدهٔ نیم‌دامنه هرگز
    let env = run("syms x; r = simplify(sqrt(x^2));");
    assert_eq!(sym_str(&env, "r"), "sqrt(x^2)");
    let env = run("syms x; r = simplify(abs(x));");
    assert_eq!(sym_str(&env, "r"), "abs(x)");
    let env = run("syms x; r = simplify(exp(log(x)));");
    assert_eq!(sym_str(&env, "r"), "exp(log(x))");
}

#[test]
fn positive_assumption_rewrites() {
    let env = run("syms x; assume(x, 'positive'); r = simplify(sqrt(x^2));");
    assert_eq!(sym_str(&env, "r"), "x");
    let env = run("syms x; assume(x, 'positive'); r = simplify(abs(x));");
    assert_eq!(sym_str(&env, "r"), "x");
    let env = run("syms x; assume(x, 'positive'); r = simplify(exp(log(x)));");
    assert_eq!(sym_str(&env, "r"), "x");
    let env = run("syms x; assume(x, 'positive'); r = simplify(sqrt(x)^2);");
    assert_eq!(sym_str(&env, "r"), "x");
    // داخل ساختار: sqrt(x^2) + 1 → x + 1
    let env = run("syms x; assume(x, 'positive'); r = simplify(sqrt(x^2) + 1);");
    assert_eq!(sym_str(&env, "r"), "x + 1");
}

#[test]
fn real_assumption_rewrites() {
    let env = run("syms x; assume(x, 'real'); r = simplify(abs(x)^2);");
    assert_eq!(sym_str(&env, "r"), "x^2");
    let env = run("syms x; assume(x, 'real'); r = simplify(log(exp(x)));");
    assert_eq!(sym_str(&env, "r"), "x");
}

#[test]
fn clear_restores_guard() {
    let env = run("syms x; assume(x, 'positive'); assume(x, 'clear'); r = simplify(sqrt(x^2));");
    assert_eq!(sym_str(&env, "r"), "sqrt(x^2)");
}

#[test]
fn assumptions_query() {
    let env = run("syms x; syms y; assume(x, 'positive'); assume(y, 'real'); r = assumptions();");
    assert_eq!(char_list(&env, "r"), vec!["x: positive", "y: real"]);
    // پرس‌وجوی تک‌نماد (زیرمجموعهٔ مستند)
    let env = run("syms x; syms y; assume(x, 'positive'); assume(y, 'real'); r = assumptions(x);");
    assert_eq!(char_list(&env, "r"), vec!["x: positive"]);
    let env = run("syms x; r = assumptions(x);");
    assert!(char_list(&env, "r").is_empty());
}

#[test]
fn assume_honest_failures() {
    // نوع نامعتبر
    let e = run_err("syms x; assume(x, 'bogus');");
    assert!(format!("{e:?}").contains("kind must be"), "{e:?}");
    // نماد برهنه لازم (عبارت نمادین نه)
    let e = run_err("syms x; assume(x + 1, 'positive');");
    assert!(format!("{e:?}").contains("bare symbolic"), "{e:?}");
    // آرگومان عددی
    let e = run_err("assume(1, 'positive');");
    assert!(format!("{e:?}").contains("bare symbolic"), "{e:?}");
    // آریتس
    let e = run_err("syms x; assume(x);");
    assert!(format!("{e:?}").contains("needs assume"), "{e:?}");
    // خروج‌گیری از assume (گزاره است — مثل متلب خروجی ندارد)
    let e = run_err("syms x; r = assume(x, 'positive');");
    assert!(format!("{e:?}").to_lowercase().contains("assume"), "{e:?}");
}
