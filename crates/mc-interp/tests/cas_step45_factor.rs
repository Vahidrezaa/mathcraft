//! گام 4.4/CAS-3 فاز ۴ — سیم‌کشی مفسر: `factor` (سند ۰۵ §۱۱ زیرمجموعهٔ
//! مستند: عدد صحیح تقسیم آزمایشی + میلر-رابین قطعی؛ یک‌متغیره content +
//! square-free + جداسازی ریشهٔ گویا با مضرب دقیق).
//!
//! پاریت متلب: factor(n) عددی → بردار اعداد اول؛ factor(sym(n)) → cell
//! اعداد اول؛ factor(چندجمله‌ای) → فرم ضربی سمبولیک. خطاهای صادقانه:
//! چندمتغیره، صفر، غیرصحیح، آریتس.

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

/// عناصر List به متن (Sym → نمایش؛ Double → عدد).
fn list_elems(env: &Environment, name: &str) -> Vec<String> {
    match value(env, name) {
        Value::List(vs) => vs
            .iter()
            .map(|v| match v {
                Value::Sym(s) => mc_cas::sym_display(s),
                Value::Double(m) if m.is_scalar() => {
                    format!("{}", m.get(0, 0) as i64)
                }
                Value::List(inner) => {
                    let parts: Vec<String> = inner
                        .iter()
                        .map(|v2| match v2 {
                            Value::Sym(s2) => mc_cas::sym_display(s2),
                            o2 => format!("{o2:?}"),
                        })
                        .collect();
                    format!("[{}]", parts.join(","))
                }
                other => format!("{other:?}"),
            })
            .collect(),
        other => panic!("{name} لیست نیست: {other:?}"),
    }
}

#[test]
fn factor_polynomial_product_forms() {
    let env = run("e = sym('x')^2 - 5*sym('x') + 6; r = factor(e);");
    assert_eq!(sym_str(&env, "r"), "(x - 2)*(x - 3)");
    let env = run("e = sym('x')^4 - 1; r = factor(e);");
    assert_eq!(sym_str(&env, "r"), "(x + 1)*(x - 1)*(x^2 + 1)");
    // content — پاریت متلب
    let env = run("e = 6*sym('x')^2 + 4*sym('x'); r = factor(e);");
    assert_eq!(sym_str(&env, "r"), "2*x*(3*x + 2)");
    // تجزیه‌ناپذیر در زیرمجموعه — دست‌نخورده و صادقانه
    let env = run("e = sym('x')^2 + 1; r = factor(e);");
    assert_eq!(sym_str(&env, "r"), "x^2 + 1");
    // مضرب فاکتور بی‌ریشهٔ گویا
    let env = run("e = (sym('x')^2 + 1)^2; r = factor(e);");
    assert_eq!(sym_str(&env, "r"), "(x^2 + 1)^2");
    // مضرب سه‌گانه ریشهٔ گویا
    let env = run("e = (sym('x') - 2)^3; r = factor(e);");
    assert_eq!(sym_str(&env, "r"), "(x - 2)^3");
}

#[test]
fn factor_integer_list_parity() {
    // sym(360) → cell اعداد اول (پاریت factor(sym(n)) متلب)
    let env = run("r = factor(sym(360));");
    assert_eq!(list_elems(&env, "r"), vec!["2", "2", "2", "3", "3", "5"]);
    // عدد double → بردار اعداد اول (پاریت factor(n) متلب)
    let env = run("r = factor(360);");
    assert_eq!(list_elems(&env, "r"), vec!["2", "2", "2", "3", "3", "5"]);
    // منفی: علامت صریح -1 در فهرست
    let env = run("r = factor(sym(-60));");
    assert_eq!(list_elems(&env, "r"), vec!["-1", "2", "2", "3", "5"]);
    // عدد اول بزرگ (میلیون‌اُمین) — میلر-رابین قطعی
    let env = run("r = factor(sym(15485863));");
    assert_eq!(list_elems(&env, "r"), vec!["15485863"]);
    // گویا: cell دوگانه [صورت، مخرج]
    let env = run("r = factor(sym(12)/sym(35));");
    assert_eq!(list_elems(&env, "r"), vec!["[2,2,3]", "[5,7]"]);
}

#[test]
fn factor_honest_failures() {
    // چندمتغیره — خارج از زیرمجموعهٔ مستند
    let e = run_err("r = factor(sym('x')*sym('y'));");
    assert!(format!("{e:?}").contains("multivariate"), "{e:?}");
    // صفر — تجزیه ندارد
    let e = run_err("r = factor(sym(0));");
    assert!(format!("{e:?}").contains("zero"), "{e:?}");
    // غیرصحیح عددی
    let e = run_err("r = factor(2.5);");
    assert!(format!("{e:?}").contains("integral"), "{e:?}");
    // آریتس
    let e = run_err("r = factor(sym(2), 3);");
    assert!(format!("{e:?}").contains("one argument"), "{e:?}");
}
