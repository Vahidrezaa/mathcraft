//! رجیستری تسک ۶۰ — نمادین: `limit`، `taylor`، `char(sym)` و تکمیل `int`/`solve`.
//!
//! این جدول در `registry::lookup` **بیش از** REGISTRY اصلی بررسی می‌شود؛ پس
//! نام‌های هم‌پوشان (`char`، `int`، `solve`) اینجا تکمیل می‌شوند و برای ورودی
//! غیرسمبولیک به نسخهٔ قبلی برمی‌گردند.

use std::sync::Arc;

use mc_cas::classical;
use mc_cas::limit::{LimitOutcome, LimitPoint, Side};
use mc_cas::{CasError, Sym};
use mc_core::error::ids;
use mc_core::error::McError;
use mc_core::{StructVal, Value};

use crate::sym_ops::{cas_err, operand_sym, var_name_arg};

pub type Builtin = crate::registry::Builtin;

/// یافتن builtin نمادین این ماژول.
pub fn lookup(name: &str) -> Option<Builtin> {
    SYM_T60.iter().find(|(n, _)| *n == name).map(|(_, f)| *f)
}

static SYM_T60: &[(&str, Builtin)] = &[
    ("limit", limit_sym),
    ("taylor", taylor_sym),
    ("char", char_sym),
    ("int", int_sym),
    ("solve", solve_sym),
];

// موقعیت 0,0: ارزیاب با with_pos موقعیت فراخوانی را پُر می‌کند
fn type_err(en: &str, fa: &str) -> McError {
    McError::new(ids::TYPE_ERROR, 0, 0, en.to_string(), fa.to_string())
}

fn unsup_err(en: String, fa: String) -> McError {
    McError::new(ids::UNSUPPORTED, 0, 0, en, fa)
}

/// اسکالر صحیح (مرتبه) — وگرنه None.
fn scalar_int(v: &Value) -> Option<i64> {
    if let Value::Double(m) = v {
        if m.is_scalar() {
            let x = m.get(0, 0);
            if x.is_finite() && x.fract() == 0.0 && x.abs() <= 9.0e15 {
                return Some(x as i64);
            }
        }
    }
    None
}

/// char با شکل نامِ ساده = متغیر (نه معادلهٔ رشته‌ای).
fn is_identifier(s: &str) -> bool {
    let mut chars = s.chars();
    let head_ok = chars.next().is_some_and(|c| c.is_alphabetic() || c == '_');
    head_ok && chars.all(|c| c.is_alphanumeric() || c == '_')
}

/// رشتهٔ متلب‌گونهٔ یک درخت Sym — رابطه‌ها `lhs == rhs`، ±∞/NaN با املای متلب،
/// بقیه از sym_display (عبارت متلب معتبر).
fn matlab_char(s: &Sym) -> String {
    if let Some((op, lhs, rhs)) = classical::as_relation(s) {
        return format!("{} {} {}", matlab_char(lhs), op, matlab_char(rhs));
    }
    match s {
        Sym::Real(v) if v.is_infinite() && *v > 0.0 => "Inf".to_string(),
        Sym::Real(v) if v.is_infinite() => "-Inf".to_string(),
        Sym::Real(v) if v.is_nan() => "NaN".to_string(),
        // ضریب گویای پیش‌رو: متلب «a*F/b» یا «F/b» می‌نویسد نه «a/b*F»
        Sym::Mul(factors) if matches!(factors.first(), Some(Sym::Rational(_))) => {
            let Some((head, rest)) = factors.split_first() else {
                return mc_cas::sym_display(s);
            };
            if rest.is_empty() {
                return mc_cas::sym_display(s);
            }
            let (p, q) = match head {
                Sym::Rational(r) => (r.numer().to_string(), r.denom().to_string()),
                _ => return mc_cas::sym_display(s),
            };
            let body = matlab_char(&Sym::Mul(rest.to_vec()));
            match p.as_str() {
                "1" => format!("{body}/{q}"),
                "-1" => format!("-{body}/{q}"),
                _ => format!("{p}*{body}/{q}"),
            }
        }
        _ => mc_cas::sym_display(s),
    }
}

/// `limit(f[, x[, a[, 'left'|'right']]])` — inf/−inf عددی → نقطهٔ بی‌نهایت.
fn limit_sym(args: &[Value], _n: usize) -> Result<Value, McError> {
    if args.is_empty() || args.len() > 4 {
        return Err(type_err(
            "limit: symbolic form takes 1 to 4 arguments: limit(f), limit(f, x), limit(f, x, a) or limit(f, x, a, 'left'|'right').",
            "limit: شکل سمبولیک ۱ تا ۴ آرگومان می‌گیرد: limit(f)، limit(f, x)، limit(f, x, a) یا limit(f, x, a, 'left'|'right').",
        ));
    }
    let f = operand_sym(&args[0], 0, 0)?;
    let x = if args.len() >= 2 {
        var_name_arg(&args[1], "limit", 0, 0)?
    } else {
        mc_cas::diff::default_var(&f).map_err(|e| cas_err(e, 0, 0))?
    };
    let point = if args.len() >= 3 {
        let infinite = match &args[2] {
            Value::Double(m) if m.is_scalar() => match m.get(0, 0) {
                v if v == f64::INFINITY => Some(LimitPoint::PosInf),
                v if v == f64::NEG_INFINITY => Some(LimitPoint::NegInf),
                _ => None,
            },
            _ => None,
        };
        match infinite {
            Some(p) => p,
            None => LimitPoint::At(operand_sym(&args[2], 0, 0)?),
        }
    } else {
        LimitPoint::At(Sym::int(0))
    };
    let side = if args.len() == 4 {
        match &args[3] {
            Value::Char(s) if s.eq_ignore_ascii_case("left") => Side::FromLeft,
            Value::Char(s) if s.eq_ignore_ascii_case("right") => Side::FromRight,
            _ => {
                return Err(type_err(
                    "limit: the direction must be 'left' or 'right'.",
                    "limit: جهت حد باید 'left' یا 'right' باشد.",
                ))
            }
        }
    } else {
        Side::TwoSided
    };
    match mc_cas::limit::limit_expr(&f, &x, &point, side) {
        Ok(LimitOutcome::Value(s)) => Ok(Value::Sym(Arc::new(s))),
        Ok(LimitOutcome::PosInf) => Ok(Value::Sym(Arc::new(Sym::Real(f64::INFINITY)))),
        Ok(LimitOutcome::NegInf) => Ok(Value::Sym(Arc::new(Sym::Real(f64::NEG_INFINITY)))),
        Ok(LimitOutcome::DoesNotExist(why)) => Err(unsup_err(
            format!(
                "limit: the limit does not exist ({why}); for a one-sided limit use limit(f, x, a, 'left') or limit(f, x, a, 'right')."
            ),
            format!(
                "limit: حد وجود ندارد ({why})؛ برای حد یک‌طرفه از limit(f, x, a, 'left') یا limit(f, x, a, 'right') استفاده کنید."
            ),
        )),
        Err(e) => Err(cas_err(e, 0, 0)),
    }
}

/// `taylor(f[, x[, a]][, 'Order', n])` — متلب: 'Order', n یعنی قطع در درجهٔ n−1
/// (مرتبهٔ CAS فراگیر است → n−1). شکل قدیمی taylor(f, n, x, a) هم پذیرفته است.
fn taylor_sym(args: &[Value], _n: usize) -> Result<Value, McError> {
    if args.is_empty() || args.len() > 7 {
        return Err(type_err(
            "taylor: symbolic form takes 1 to 7 arguments, e.g. taylor(f), taylor(f, x), taylor(f, x, a) or taylor(f, x, a, 'Order', n).",
            "taylor: شکل سمبولیک ۱ تا ۷ آرگومان می‌گیرد؛ مثل taylor(f)، taylor(f, x)، taylor(f, x, a) یا taylor(f, x, a, 'Order', n).",
        ));
    }
    let f = operand_sym(&args[0], 0, 0)?;
    let mut var: Option<String> = None;
    let mut point: Option<Sym> = None;
    let mut order: Option<i64> = None;
    let mut positional = 0usize;
    let mut legacy = false;
    let mut i = 1usize;
    while i < args.len() {
        let name = match &args[i] {
            Value::Char(s) => Some(s.to_ascii_lowercase()),
            _ => None,
        };
        if name.as_deref() == Some("order") && i + 1 < args.len() {
            order = Some(scalar_int(&args[i + 1]).ok_or_else(|| {
                type_err(
                    "taylor: 'Order' must be an integer scalar (the series stops at degree Order-1).",
                    "taylor: «Order» باید اسکالر صحیح باشد (سری تا درجهٔ Order-1 می‌رود).",
                )
            })?);
            i += 2;
            continue;
        }
        if name.as_deref() == Some("expansionpoint") && i + 1 < args.len() {
            point = Some(operand_sym(&args[i + 1], 0, 0)?);
            i += 2;
            continue;
        }
        match positional {
            // شکل قدیمی taylor(f, n, x, a): آرگومان عددیِ نخست = مرتبه
            0 => match scalar_int(&args[i]) {
                Some(k) => {
                    order = Some(k);
                    legacy = true;
                }
                None => var = Some(var_name_arg(&args[i], "taylor", 0, 0)?),
            },
            1 if legacy => var = Some(var_name_arg(&args[i], "taylor", 0, 0)?),
            1 => point = Some(operand_sym(&args[i], 0, 0)?),
            2 if legacy => point = Some(operand_sym(&args[i], 0, 0)?),
            _ => {
                return Err(type_err(
                    "taylor: too many positional arguments — use name-value pairs ('Order', n) and ('ExpansionPoint', a).",
                    "taylor: آرگومان مکانی زیاد است — از جفت نام-مقدار ('Order', n) و ('ExpansionPoint', a) استفاده کنید.",
                ))
            }
        }
        positional += 1;
        i += 1;
    }
    let n = order.unwrap_or(6);
    let max_order = i64::from(mc_cas::taylor::TAYLOR_MAX_ORDER);
    if n < 1 {
        return Err(type_err(
            "taylor: 'Order' must be a positive integer (the series stops at degree Order-1).",
            "taylor: «Order» باید صحیح مثبت باشد (سری تا درجهٔ Order-1 می‌رود).",
        ));
    }
    if n - 1 > max_order {
        return Err(unsup_err(
            format!(
                "taylor: 'Order' up to {} is supported in this CAS phase (got {n}).",
                max_order + 1
            ),
            format!(
                "taylor: «Order» تا {} در این فاز CAS پشتیبانی می‌شود ({n} دریافت شد).",
                max_order + 1
            ),
        ));
    }
    let x = match var {
        Some(v) => v,
        None => mc_cas::diff::default_var(&f).map_err(|e| cas_err(e, 0, 0))?,
    };
    let a = point.unwrap_or_else(|| Sym::int(0));
    match mc_cas::taylor::taylor(&f, &x, &a, (n - 1) as u32) {
        Ok(Some(s)) => Ok(Value::Sym(Arc::new(s))),
        Ok(None) => Err(unsup_err(
            "taylor: no series expansion found — the function is not analytic at the expansion point or the derivatives exceed the phase budget.".to_string(),
            "taylor: بسط سری پیدا نشد — تابع در نقطهٔ بسط تحلیلی نیست یا مشتق‌ها از بودجهٔ این فاز بیشتر است.".to_string(),
        )),
        Err(e) => Err(cas_err(e, 0, 0)),
    }
}

/// `char(sym)` — رشتهٔ عبارت متلب؛ ستون حل‌ها (List) = یک سطر به‌ازای هر عضو.
/// ورودی غیرسمبولیک → رفتار قبلی (bi_char).
fn char_sym(args: &[Value], n: usize) -> Result<Value, McError> {
    match args {
        [Value::Sym(s)] => Ok(Value::Char(matlab_char(s))),
        [Value::List(items)]
            if !items.is_empty() && items.iter().all(|v| matches!(v, Value::Sym(_))) =>
        {
            let lines: Vec<String> = items
                .iter()
                .filter_map(|v| match v {
                    Value::Sym(s) => Some(matlab_char(s)),
                    _ => None,
                })
                .collect();
            Ok(Value::Char(lines.join("\n")))
        }
        _ => crate::registry::bi_char(args, n),
    }
}

/// `int` — مسیر قبلی؛ در شکستِ انتگرالِ معین، جدول کلاسیک با π
/// (exp(−c·x²)، sqrt(a−b·x²)، 1/(x²+a²)) با راستی‌آزمایی عددی.
fn int_sym(args: &[Value], _n: usize) -> Result<Value, McError> {
    let first = crate::sym_ops::int_sym(args, 0, 0);
    if args.len() != 4 {
        return first;
    }
    let err = match first {
        Ok(v) => return Ok(v),
        Err(e) => e,
    };
    let f = operand_sym(&args[0], 0, 0)?;
    let x = var_name_arg(&args[1], "int", 0, 0)?;
    let a = operand_sym(&args[2], 0, 0)?;
    let b = operand_sym(&args[3], 0, 0)?;
    match classical::definite_classical(&f, &x, &a, &b) {
        Some(s) => Ok(Value::Sym(Arc::new(s))),
        None => Err(err),
    }
}

/// گرهٔ معادله → expr = 0؛ نابرابری خطای صادقانه است.
fn to_equation(e: &Sym) -> Result<Sym, McError> {
    classical::equation_to_expr(e).map_err(|rel| {
        unsup_err(
            format!(
                "solve: only equations (==) can be solved; the relation '{rel}' is not supported — write lhs == rhs or an expression meaning expr == 0."
            ),
            format!(
                "solve: فقط معادله (==) حل می‌شود؛ رابطهٔ «{rel}» پشتیبانی نمی‌شود — به شکل lhs == rhs یا عبارتی به‌معنای expr == 0 بنویسید."
            ),
        )
    })
}

/// فرم بسته ناممکن → ریشه‌های عددی ورفی‌شده؛ ریشه پیدا نشد → خطای اولیه.
fn numeric_fallback(eq: &Sym, var: &str, e: CasError) -> Result<Vec<Sym>, CasError> {
    if !matches!(e, CasError::Unsupported(_)) {
        return Err(e);
    }
    match classical::numeric_roots(eq, var) {
        Ok(roots) if !roots.is_empty() => Ok(roots.into_iter().map(Sym::Real).collect()),
        _ => Err(e),
    }
}

/// ریشه‌های عددی صعودی (پاریت متلب)؛ ریشهٔ نمادین → همان ترتیب CAS.
fn sort_roots(roots: Vec<Sym>) -> Vec<Sym> {
    let keyed: Option<Vec<(f64, Sym)>> = roots
        .iter()
        .cloned()
        .map(|r| r.to_f64().ok().map(|v| (v, r)))
        .collect();
    match keyed {
        Some(mut k) => {
            k.sort_by(|a, b| a.0.total_cmp(&b.0));
            k.into_iter().map(|(_, r)| r).collect()
        }
        None => roots,
    }
}

/// `solve` — معادله به شکل expr = 0، رابطهٔ `==` یا رشتهٔ قدیمی؛ ریشه‌های
/// صعودی در ستون (List). دستگاه با متغیرهای صریح → Struct به ترتیب متغیرها
/// (متلب)؛ بدون نام متغیر → List تخت (قرارداد پیشین).
fn solve_sym(args: &[Value], _n: usize) -> Result<Value, McError> {
    if args.is_empty() {
        return Err(type_err(
            "solve: needs at least one equation: solve(S), solve(S, x) or solve(S1, S2, x, y).",
            "solve: دست‌کم یک معادله لازم است: solve(S)، solve(S, x) یا solve(S1, S2, x, y).",
        ));
    }
    let mut eqs: Vec<Sym> = Vec::new();
    let mut vars: Vec<String> = Vec::new();
    let mut explicit = false;
    for a in args {
        match a {
            Value::List(items) if items.is_empty() => {
                return Err(type_err(
                    "solve: the equation list must not be empty.",
                    "solve: فهرست معادلات نمی‌تواند خالی باشد.",
                ))
            }
            Value::List(items) => {
                for v in items {
                    eqs.push(to_equation(&operand_sym(v, 0, 0)?)?);
                }
            }
            Value::Char(s) if is_identifier(s) => {
                vars.push(s.clone());
                explicit = true;
            }
            // شکل قدیمی: رشته = عبارت یا lhs == rhs (معادله = عبارت مساوی صفر)
            Value::Char(s) => {
                let e = classical::parse_expr_str(s).map_err(|e| cas_err(e, 0, 0))?;
                eqs.push(to_equation(&e)?);
            }
            Value::Sym(s) if matches!(&**s, Sym::Symbol(_)) => {
                vars.push(var_name_arg(a, "solve", 0, 0)?);
                explicit = true;
            }
            v => eqs.push(to_equation(&operand_sym(v, 0, 0)?)?),
        }
    }
    if eqs.is_empty() {
        return Err(type_err(
            "solve: no equation found — symbolic expressions are equations in eq = 0 form.",
            "solve: معادله‌ای پیدا نشد — عبارت‌های سمبولیک در فرم eq = 0 معادله‌اند.",
        ));
    }
    if vars.is_empty() {
        for e in &eqs {
            for s in e.free_symbols() {
                if !vars.contains(&s) {
                    vars.push(s);
                }
            }
        }
        vars.sort();
    }
    if eqs.len() == 1 && vars.len() == 1 {
        let roots = mc_cas::solve::solve_expr(&eqs[0], &vars[0])
            .or_else(|e| numeric_fallback(&eqs[0], &vars[0], e))
            .map_err(|e| cas_err(e, 0, 0))?;
        let roots = sort_roots(roots)
            .into_iter()
            .map(|r| Value::Sym(Arc::new(r)))
            .collect();
        return Ok(Value::List(roots));
    }
    if vars.is_empty() {
        return Err(type_err(
            "solve: the equations contain no symbolic variable.",
            "solve: معادله‌ها هیچ متغیر سمبولیک ندارند.",
        ));
    }
    // شمار معادله/متغیر فقط وقتی متغیرها صریح‌اند باید برابر باشد (متلب)؛
    // بدون نام، دستگاه کم‌مشخص → پارامتریک با _t (قرارداد v1 — تست cas_step43)
    if explicit && eqs.len() != vars.len() {
        return Err(type_err(
            &format!(
                "solve: {} equation(s) for {} variable(s) — the counts must match: solve(eq1, eq2, x, y).",
                eqs.len(),
                vars.len()
            ),
            &format!(
                "solve: {} معادله برای {} متغیر — تعدادها باید برابر باشند: solve(eq1, eq2, x, y).",
                eqs.len(),
                vars.len()
            ),
        ));
    }
    let sols = mc_cas::solve::solve_system(&eqs, &vars).map_err(|e| cas_err(e, 0, 0))?;
    if !explicit {
        return Ok(Value::List(
            sols.into_iter().map(|r| Value::Sym(Arc::new(r))).collect(),
        ));
    }
    let mut st = StructVal::new();
    for (name, s) in vars.iter().zip(sols) {
        st.set(name, Value::Sym(Arc::new(s)));
    }
    Ok(Value::Struct(st))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(src: &str) -> crate::Environment {
        let prog = mc_parser::parse(src).expect("parse");
        let mut env = crate::Environment::new();
        let out = crate::eval::eval_program(&prog, &mut env);
        assert!(out.error.is_none(), "engine error: {:?}", out.error);
        env
    }

    fn text(env: &crate::Environment, name: &str) -> String {
        match env.get(name) {
            Some(Value::Char(s)) => s.clone(),
            other => panic!("{name} is not char: {other:?}"),
        }
    }

    fn num(env: &crate::Environment, name: &str) -> f64 {
        match env.get(name) {
            Some(Value::Double(m)) => m.get(0, 0),
            other => panic!("{name} is not double: {other:?}"),
        }
    }

    fn close(a: f64, b: f64, tol: f64) -> bool {
        (a - b).abs() <= tol
    }

    #[test]
    fn limit_basics_exact() {
        // sin(x)/x در 0 → 1 ؛ (1+1/x)^x در ∞ → exp(1)
        let env = run("syms x; L1 = limit(sin(x)/x, x, 0); c1 = char(L1); \
            L2 = limit((1 + 1/x)^x, x, inf); c2 = char(L2); d2 = double(L2);");
        assert_eq!(text(&env, "c1"), "1");
        assert_eq!(text(&env, "c2"), "exp(1)");
        assert!(close(num(&env, "d2"), std::f64::consts::E, 1e-15));
    }

    #[test]
    fn limit_direction_and_infinity() {
        // حد راستِ 1/x در 0 → Inf (سمبولیک)؛ چپ → −Inf
        let env = run(
            "syms x; R = limit(1/x, x, 0, 'right'); L = limit(1/x, x, 0, 'left'); \
            dr = double(R); dl = double(L); cr = char(R);",
        );
        assert_eq!(num(&env, "dr"), f64::INFINITY);
        assert_eq!(num(&env, "dl"), f64::NEG_INFINITY);
        assert_eq!(text(&env, "cr"), "Inf");
        let out_err = run_err("syms x; limit(1/x, x, 0, 'up');");
        assert!(out_err.contains("left"));
    }

    fn run_err(src: &str) -> String {
        let prog = mc_parser::parse(src).expect("parse");
        let mut env = crate::Environment::new();
        let out = crate::eval::eval_program(&prog, &mut env);
        format!("{:?}", out.error)
    }

    #[test]
    fn taylor_order_and_expansion_point() {
        // exp(x)cos(x) تا درجهٔ 5 و log(1+x) تا درجهٔ 4 (Order = n ⇒ درجهٔ n−1)
        let env = run(
            "syms x; T5 = taylor(exp(x)*cos(x), x, 'Order', 6); c5 = char(T5); \
            T6 = taylor(log(1 + x), x, 'Order', 5); c6 = char(T6); \
            v5 = double(subs(T5, x, 0.3)); v6 = double(subs(T6, x, 0.1)); \
            T7 = taylor(log(x), x, 2, 'Order', 3); v7 = double(subs(T7, x, 2.1));",
        );
        eprintln!("T5 = {}", text(&env, "c5"));
        eprintln!("T6 = {}", text(&env, "c6"));
        // خطای برش: exp(x)cos(x) ⇒ جملهٔ بعدی x^6/720·Re((1+i)^6) = −6·x^6/720
        assert!(close(num(&env, "v5"), 0.3f64.exp() * 0.3f64.cos(), 1e-6));
        assert!(close(num(&env, "v6"), 1.1f64.ln(), 2e-6));
        assert!(close(num(&env, "v7"), 2.1f64.ln(), 1e-4));
        assert!(!text(&env, "c5").contains("x^6"));
    }

    #[test]
    fn char_is_matlab_expression() {
        let env = run("syms x; c1 = char(x^2*log(x)); c2 = char(sym(1)); \
            c3 = char(65); c4 = char('abc');");
        assert_eq!(text(&env, "c1"), "x^2*log(x)");
        assert_eq!(text(&env, "c2"), "1");
        assert_eq!(text(&env, "c3"), "A");
        assert_eq!(text(&env, "c4"), "abc");
    }

    #[test]
    fn int_indefinite_polynomial_times_log() {
        // ∫x²·log(x) = x³·log(x)/3 − x³/9 — با ورفای مشتق و ساده‌سازی
        let env = run("syms x; I1 = int(x^2*log(x), x); c = char(I1); \
            r = simplify(I1 - (x^3*log(x)/3 - x^3/9)); cr = char(r); \
            v = double(subs(I1, x, 2));");
        eprintln!("I1 = {}", text(&env, "c"));
        assert_eq!(text(&env, "cr"), "0");
        assert!(close(
            num(&env, "v"),
            8.0 * 2f64.ln() / 3.0 - 8.0 / 9.0,
            1e-12
        ));
    }

    #[test]
    fn int_definite_classical_gauss_and_circle() {
        let env = run(
            "syms x; I2 = int(exp(-x^2), x, 0, inf); c2 = char(I2); d2 = double(I2); \
            I3 = int(sqrt(1 - x^2), x, -1, 1); c3 = char(I3); d3 = double(I3);",
        );
        assert_eq!(text(&env, "c2"), "pi^(1/2)/2");
        assert_eq!(text(&env, "c3"), "pi/2");
        assert!(close(
            num(&env, "d2"),
            std::f64::consts::PI.sqrt() / 2.0,
            1e-12
        ));
        assert!(close(num(&env, "d3"), std::f64::consts::PI / 2.0, 1e-12));
    }

    #[test]
    fn solve_polynomial_ascending_column() {
        let env = run(
            "syms x; s1 = solve(x^2 - 5*x + 6, x); a = char(s1{1}); b = char(s1{2}); c = char(s1);",
        );
        assert_eq!(text(&env, "a"), "2");
        assert_eq!(text(&env, "b"), "3");
        assert_eq!(text(&env, "c"), "2\n3");
    }

    #[test]
    fn solve_legacy_string_form() {
        let env =
            run("syms x; s = solve('x^2 - 5*x + 6 == 0', x); a = char(s{1}); b = char(s{2});");
        assert_eq!(text(&env, "a"), "2");
        assert_eq!(text(&env, "b"), "3");
    }

    #[test]
    fn solve_transcendental_numeric_root() {
        // cos(x) = x → 0.7390851332151607 (ریشهٔ عددی به‌صورت sym)
        let env = run("syms x; s2 = solve(cos(x) - x, x); d = double(s2{1}); c = class(s2{1});");
        assert!(close(num(&env, "d"), 0.739_085_133_215_160_7, 1e-15));
        assert_eq!(text(&env, "c"), "sym");
    }

    #[test]
    fn solve_equation_node_from_compare() {
        // رابطهٔ == (مسیر apply_compare → compare_sym) → solve
        let x = Sym::symbol("x");
        let lhs = Sym::minus(Sym::pow(x.clone(), Sym::int(2)).expect("pow"), Sym::int(1));
        let eq = crate::sym_ops::compare_sym(
            mc_parser::CmpOp::Eq,
            &Value::Sym(Arc::new(lhs)),
            &Value::Double(mc_core::Matrix::scalar(0.0)),
            0,
            0,
        )
        .expect("compare");
        let rel = match &eq {
            Value::Sym(s) => classical::as_relation(s).map(|(op, _, _)| op),
            _ => None,
        };
        assert_eq!(rel, Some("=="));
        assert_eq!(
            matlab_char(match &eq {
                Value::Sym(s) => s,
                _ => unreachable!(),
            }),
            "x^2 - 1 == 0"
        );
        let roots = solve_sym(&[eq, Value::Sym(Arc::new(x))], 0).expect("solve");
        let texts = match &roots {
            Value::List(items) => items
                .iter()
                .map(|v| match v {
                    Value::Sym(s) => matlab_char(s),
                    _ => String::new(),
                })
                .collect::<Vec<_>>(),
            _ => Vec::new(),
        };
        assert_eq!(texts, vec!["-1", "1"]);
    }

    #[test]
    fn solve_system_struct_in_variable_order() {
        let env = run("syms x y; sys = solve(x + y - 5, x - y - 1, x, y); cx = char(sys.x); cy = char(sys.y); k = class(sys);");
        assert_eq!(text(&env, "cx"), "3");
        assert_eq!(text(&env, "cy"), "2");
        assert_eq!(text(&env, "k"), "struct");
    }

    #[test]
    fn power_rule_with_symbolic_exponent_simplifies_to_zero() {
        // n نمادین: simplify(diff(x^n,x) − n·x^(n−1)) = 0
        let env =
            run("syms x n; residual = simplify(diff(x^n, x) - n*x^(n - 1)); c = char(residual);");
        assert_eq!(text(&env, "c"), "0");
    }

    #[test]
    fn derivative_values_of_the_homework_function() {
        // f = x³e^(−2x)sin(x): f'(1) با اختلاف مرکزی و f''(0) = 0 (عامل x³)
        let env = run(
            "syms x; f = x^3*exp(-2*x)*sin(x); df = diff(f, x); d2 = diff(f, x, 2); \
            v1 = double(subs(df, x, 1)); v0 = double(subs(d2, x, 0)); \
            h = 1e-6; ref = (double(subs(f, x, 1 + h)) - double(subs(f, x, 1 - h)))/(2*h);",
        );
        assert!(close(num(&env, "v1"), num(&env, "ref"), 1e-6));
        assert!(num(&env, "v0").abs() < 1e-12);
    }
}
