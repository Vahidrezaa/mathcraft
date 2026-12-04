//! عملگرهای سمبولیک مفسر (گام 4.1/CAS-0 — سند ۰۵ §۲).
//!
//! مسیرِ «هر عملوند Sym دارد» از `apply_binary`/منفی یکه به این‌جا می‌آید.
//! فقط **اسکالر ↔ اسکالر** پشتیبانی می‌شود (ماتریس سمبولیک = CAS-1)؛
//! هر عملِ پشتیبانی‌نشده خطای دوزبانهٔ روشن می‌دهد — هرگز جواب غلطِ
//! عددی نه (اصل صداقت، سند ۰۰ اصل ۵).

use std::sync::Arc;

use mc_cas::{sym_display, to_sexp, CasError, Sym};
use mc_core::error::ids;
use mc_core::error::McError;
use mc_core::Value;

use mc_parser::BinOp;

/// خطای CAS → پیام دوزبانهٔ مفسر.
pub fn cas_err(e: CasError, line: u32, col: u32) -> McError {
    match e {
        CasError::DivByZero => McError::new(
            ids::DIV_BY_ZERO,
            line,
            col,
            "Division by zero in exact arithmetic.",
            "تقسیم بر صفر در حساب دقیق.",
        ),
        CasError::SymbolLeft(name) => McError::new(
            ids::TYPE_ERROR,
            line,
            col,
            format!(
                "The expression still contains the symbolic variable '{name}'; substitute it (subs) before converting to double."
            ),
            format!(
                "عبارت هنوز متغیر سمبولیک «{name}» را دارد؛ پیش از تبدیل به double جای‌گذاری‌اش کنید (subs)."
            ),
        ),
        CasError::F64Overflow => McError::new(
            ids::DIV_BY_ZERO,
            line,
            col,
            "Exact value does not fit in a double.",
            "مقدار دقیق در double جا نمی‌شود.",
        ),
        CasError::Unsupported(why) => McError::new(
            ids::UNSUPPORTED,
            line,
            col,
            format!("Symbolic operation not available in this CAS phase: {why}."),
            format!("عمل سمبولیک در این فاز CAS در دسترس نیست: {why}."),
        ),
        CasError::Serde(why) => McError::new(
            ids::UNSUPPORTED,
            line,
            col,
            format!("Malformed serialized symbolic data: {why}."),
            format!("دادهٔ سمبولیک سری‌شده خراب است: {why}."),
        ),
    }
}

/// تبدیل عملوند به درخت Sym: خود Sym، یا اسکالر عددی (دقیق اگر دودویی مرتب).
pub(crate) fn operand_sym(v: &Value, line: u32, col: u32) -> Result<Sym, McError> {
    match v {
        Value::Sym(s) => Ok((**s).clone()),
        Value::Double(m) if m.is_scalar() => Ok(Sym::from_f64(m.get(0, 0))),
        Value::Double(m) => Err(McError::new(
            ids::UNSUPPORTED,
            line,
            col,
            format!(
                "Symbolic matrices are not supported yet — a later CAS phase (got {}x{}).",
                m.rows(),
                m.cols()
            ),
            format!(
                "ماتریس سمبولیک هنوز پشتیبانی نمی‌شود — فاز بعدی CAS (دریافت شد {}×{}).",
                m.rows(),
                m.cols()
            ),
        )),
        Value::Complex(z) if z.is_all_real() && z.rows() == 1 && z.cols() == 1 => {
            // مختلطِ تماماً-حقیقی ۱×۱ → همان عدد حقیقی
            let m = z.real_part();
            Ok(Sym::from_f64(m.get(0, 0)))
        }
        Value::Complex(_) => Err(McError::new(
            ids::UNSUPPORTED,
            line,
            col,
            "Complex symbolic values are not supported yet — a later CAS phase.",
            "مقادیر سمبولیک مختلط هنوز پشتیبانی نمی‌شود — فاز بعدی CAS.",
        )),
        Value::Char(_) => Err(McError::new(
            ids::TYPE_ERROR,
            line,
            col,
            "char has no symbolic form; use sym('x') to declare symbols via syms.",
            "char شکل سمبولیک ندارد؛ نمادها را با syms تعریف کنید.",
        )),
        Value::Anon(_) => Err(McError::new(
            ids::TYPE_ERROR,
            line,
            col,
            "Function handle in symbolic expression.",
            "function_handle در عبارت سمبولیک.",
        )),
        Value::Struct(_) => Err(McError::new(
            ids::TYPE_ERROR,
            line,
            col,
            "struct in symbolic expression.",
            "struct در عبارت سمبولیک.",
        )),
        Value::List(_) => Err(McError::new(
            ids::TYPE_ERROR,
            line,
            col,
            "Cell (list) in symbolic expression.",
            "cell (لیست) در عبارت سمبولیک.",
        )),
    }
}

/// عملگرهای دوتایی وقتی هر سمت می‌تواند سمبولیک باشد — از `apply_binary`
/// صدا می‌شود (قبل از مسیر عددی/مختلط).
pub fn apply_binary_sym(
    op: BinOp,
    l: &Value,
    r: &Value,
    line: u32,
    col: u32,
) -> Result<Value, McError> {
    let a = operand_sym(l, line, col)?;
    let b = operand_sym(r, line, col)?;
    let tree = match op {
        BinOp::Add => Sym::plus(a, b),
        BinOp::Sub => Sym::minus(a, b),
        BinOp::Mul | BinOp::ElemMul => Sym::times(a, b), // اسکالر: .* = *
        BinOp::Div | BinOp::ElemDiv => Sym::over(a, b).map_err(|e| cas_err(e, line, col))?,
        BinOp::Pow | BinOp::ElemPow => Sym::pow(a, b).map_err(|e| cas_err(e, line, col))?,
        BinOp::Backslash => {
            return Err(McError::new(
                ids::UNSUPPORTED,
                line,
                col,
                "Backslash solves arrive in CAS-2 (symbolic linear systems).",
                "حل با \\ در CAS-2 می‌آید (دستگاه‌های خطی سمبولیک).",
            ))
        }
    };
    Ok(Value::Sym(Arc::new(tree)))
}

/// منفی یکهٔ سمبولیک.
pub fn negate_sym(v: &Value, line: u32, col: u32) -> Result<Value, McError> {
    let a = operand_sym(v, line, col)?;
    Ok(Value::Sym(Arc::new(Sym::negated(a))))
}

/// نمایش خطی برای echo کنسول/whos (`format_value`).
pub fn sym_value_to_string(v: &Value) -> String {
    match v {
        Value::Sym(s) => sym_display(s),
        _ => String::new(),
    }
}

/// هستهٔ داخلی `subs(expr, old, new)` — برای تست و رجیستری.
pub fn subs_core(
    expr: &Value,
    old: &Value,
    new: &Value,
    line: u32,
    col: u32,
) -> Result<Value, McError> {
    let e = operand_sym(expr, line, col)?;
    let name = match old {
        Value::Sym(s) => match &**s {
            Sym::Symbol(n) => n.to_string(),
            _ => {
                return Err(McError::new(
                    ids::TYPE_ERROR,
                    line,
                    col,
                    "subs: second argument must be a symbolic variable.",
                    "subs: آرگومان دوم باید متغیر سمبولیک باشد.",
                ))
            }
        },
        Value::Char(s) => s.clone(), // subs(y, 'x', 2.5) هم پذیرفتنی است
        _ => {
            return Err(McError::new(
                ids::TYPE_ERROR,
                line,
                col,
                "subs: second argument must be a symbolic variable.",
                "subs: آرگومان دوم باید متغیر سمبولیک باشد.",
            ))
        }
    };
    let with = operand_sym(new, line, col)?;
    Ok(Value::Sym(Arc::new(e.substitute(&name, &with))))
}

/// هستهٔ داخلی `double(x)` روی مقدار سمبولیک — عددی کامل → Double؛
/// نماد مانده → خطای صادقانه (هرگز حدس نمی‌زنیم).
pub fn double_sym(v: &Value, line: u32, col: u32) -> Result<Value, McError> {
    let e = mc_cas::classical::with_numeric_constants(&operand_sym(v, line, col)?);
    match e.to_f64() {
        Ok(x) => Ok(Value::Double(mc_core::Matrix::scalar(x))),
        Err(err) => Err(cas_err(err, line, col)),
    }
}

// ---------- گام 4.2/CAS-1: توابع روی آرگومان سمبولیک + diff/simplify/expand/collect/latex ----------

/// تابع عنصری روی آرگومان سمبولیک (sin(x)، exp(x)، …) — فقط وقتی فعال
/// می‌شود که دست‌کم یک عملوند Sym دارد؛ وگرنه مسیر عددی مفسر می‌ماند
/// (پاریت متلب: sin(0.5) عددی، sin(sym) نمادین). None = نام/شکل نامربوط.
pub fn try_symbolic_fn(
    name: &str,
    vals: &[Value],
    line: u32,
    col: u32,
) -> Option<Result<Value, McError>> {
    if !mc_cas::is_symbolic_fn(name) {
        return None;
    }
    if !vals.iter().any(|v| matches!(v, Value::Sym(_))) {
        return None;
    }
    let mut args = Vec::with_capacity(vals.len());
    for v in vals {
        match operand_sym(v, line, col) {
            Ok(s) => args.push(s),
            Err(e) => return Some(Err(e)),
        }
    }
    Some(match Sym::fn_of(name, args) {
        Ok(tree) => Ok(Value::Sym(Arc::new(tree))),
        Err(e) => Err(cas_err(e, line, col)),
    })
}

/// `diff` سمبولیک — پاریت متلب: diff(S)، diff(S,n)، diff(S,x)، diff(S,x,n).
/// دیسپچ از bi_diff با آرگومان اول Sym.
pub fn diff_sym(args: &[Value], line: u32, col: u32) -> Result<Value, McError> {
    if args.is_empty() || args.len() > 3 {
        return Err(McError::new(
            ids::TYPE_ERROR,
            line,
            col,
            "diff: symbolic form takes 1 to 3 arguments: diff(S), diff(S,n), diff(S,x) or diff(S,x,n).",
            "diff: شکل سمبولیک ۱ تا ۳ آرگومان می‌گیرد: diff(S)، diff(S,n)، diff(S,x) یا diff(S,x,n).",
        ));
    }
    let e = operand_sym(&args[0], line, col)?;
    // آرگومان دوم: متغیر (Sym نماد / char) یا مرتبهٔ عددی
    let (var, n) = match args.len() {
        1 => (None, 1),
        2 => match var_or_order(&args[1], line, col)? {
            VarOrOrder::Var(v) => (Some(v), 1),
            VarOrOrder::Order(n) => (None, n),
        },
        _ => match var_or_order(&args[1], line, col)? {
            VarOrOrder::Var(v) => {
                let n = numeric_order(&args[2], line, col)?;
                (Some(v), n)
            }
            VarOrOrder::Order(_) => {
                return Err(McError::new(
                    ids::TYPE_ERROR,
                    line,
                    col,
                    "diff: second argument must be the variable when a third argument (order) is given.",
                    "diff: وقتی آرگومان سوم (مرتبه) داده شده، آرگومان دوم باید متغیر باشد.",
                ))
            }
        },
    };
    let var = match var {
        Some(v) => v,
        None => mc_cas::diff::default_var(&e).map_err(|err| cas_err(err, line, col))?,
    };
    let d = mc_cas::diff::diff_n(&e, &var, n).map_err(|err| cas_err(err, line, col))?;
    Ok(Value::Sym(Arc::new(d)))
}

enum VarOrOrder {
    Var(String),
    Order(i64),
}

fn var_or_order(v: &Value, line: u32, col: u32) -> Result<VarOrOrder, McError> {
    match v {
        Value::Sym(s) => match &**s {
            Sym::Symbol(n) => Ok(VarOrOrder::Var(n.to_string())),
            _ => Err(McError::new(
                ids::TYPE_ERROR,
                line,
                col,
                "diff: the variable argument must be a symbolic variable.",
                "diff: آرگومان متغیر باید متغیر سمبولیک باشد.",
            )),
        },
        Value::Char(s) => Ok(VarOrOrder::Var(s.clone())),
        other => {
            if let Ok(n) = numeric_order(other, line, col) {
                return Ok(VarOrOrder::Order(n));
            }
            Err(McError::new(
                ids::TYPE_ERROR,
                line,
                col,
                "diff: expected a variable (sym/char) or a non-negative integer order.",
                "diff: متغیر (sym/char) یا مرتبهٔ صحیح نامنفی لازم است.",
            ))
        }
    }
}

fn numeric_order(v: &Value, line: u32, col: u32) -> Result<i64, McError> {
    match v {
        Value::Double(m) if m.is_scalar() && m.get(0, 0).fract() == 0.0 && m.get(0, 0) >= 0.0 => {
            Ok(m.get(0, 0) as i64)
        }
        _ => Err(McError::new(
            ids::TYPE_ERROR,
            line,
            col,
            "diff: the derivative order must be a non-negative integer.",
            "diff: مرتبهٔ مشتق باید عدد صحیح نامنفی باشد.",
        )),
    }
}

/// `simplify(S)` — فرم نرمال گویا + قواعد کل-دامنه (سند ۰۵ §۳).
/// بدون فرض (مسیر رجیستری — همان رفتار کلاسیک).
pub fn simplify_core(v: &Value, line: u32, col: u32) -> Result<Value, McError> {
    simplify_core_with(v, &mc_cas::assume::Assum::default(), line, col)
}

/// `simplify(S)` با فرض‌های نشست (گام 4.4/CAS-3 فاز ۵) — بعد از simplify،
/// عبور گیت‌شدهٔ نیم‌دامنهٔ `apply_assumptions` (سند ۰۵ §۱۲: قاعدهٔ
/// نیم‌دامنه بدون فرض هرگز).
pub fn simplify_core_with(
    v: &Value,
    assum: &mc_cas::assume::Assum,
    line: u32,
    col: u32,
) -> Result<Value, McError> {
    let e = operand_sym(v, line, col)?;
    match mc_cas::simplify::simplify(&e) {
        Ok(tree) => Ok(Value::Sym(Arc::new(mc_cas::assume::apply_assumptions(
            &tree, assum,
        )))),
        Err(err) => Err(cas_err(err, line, col)),
    }
}

/// `expand(S)` — توزیع کامل (بدون حذف gcd — پاریت متلب).
pub fn expand_core(v: &Value, line: u32, col: u32) -> Result<Value, McError> {
    let e = operand_sym(v, line, col)?;
    match mc_cas::simplify::expand(&e) {
        Ok(tree) => Ok(Value::Sym(Arc::new(tree))),
        Err(err) => Err(cas_err(err, line, col)),
    }
}

/// `collect(S)` / `collect(S, x)` — گروه‌بندی بر حسب توان متغیر.
pub fn collect_core(v: &Value, var: Option<&Value>, line: u32, col: u32) -> Result<Value, McError> {
    let e = operand_sym(v, line, col)?;
    let var_name = match var {
        None => mc_cas::diff::default_var(&e).map_err(|err| cas_err(err, line, col))?,
        Some(w) => match w {
            Value::Sym(s) => match &**s {
                Sym::Symbol(n) => n.to_string(),
                _ => {
                    return Err(McError::new(
                        ids::TYPE_ERROR,
                        line,
                        col,
                        "collect: second argument must be a symbolic variable.",
                        "collect: آرگومان دوم باید متغیر سمبولیک باشد.",
                    ))
                }
            },
            Value::Char(s) => s.clone(),
            _ => {
                return Err(McError::new(
                    ids::TYPE_ERROR,
                    line,
                    col,
                    "collect: second argument must be a variable (sym/char).",
                    "collect: آرگومان دوم باید متغیر باشد (sym/char).",
                ))
            }
        },
    };
    match mc_cas::simplify::collect(&e, &var_name) {
        Ok(tree) => Ok(Value::Sym(Arc::new(tree))),
        Err(err) => Err(cas_err(err, line, col)),
    }
}

/// `latex(S)` — رشتهٔ TeX خام (سند ۰۵ §۱۰) برای گزارش‌های درس و رندر
/// سمت Dart (flutter_math_fork — سند ۰۶).
pub fn latex_core(v: &Value, line: u32, col: u32) -> Result<Value, McError> {
    let e = operand_sym(v, line, col)?;
    Ok(Value::Char(mc_cas::latex::to_latex(&e)))
}

/// سری‌سازی برای KIND_SYM (سند ۰۵ §۱۲) — برای mc-io.
pub fn sym_to_mcws_payload(s: &mc_cas::Sym) -> String {
    to_sexp(s)
}

/// بارگذاری از KIND_SYM — قالب خراب هرگز حدس نمی‌شود.
pub fn sym_from_mcws_payload(payload: &str, line: u32, col: u32) -> Result<Value, McError> {
    match mc_cas::from_sexp(payload) {
        Ok(tree) => Ok(Value::Sym(Arc::new(tree))),
        Err(err) => Err(cas_err(err, line, col)),
    }
}

// ---------- گام 4.3/CAS-2: int / solve (سند ۰۵ §۵ و §۸) ----------

/// آرگومان متغیر (نماد سمبولیک یا char) — برای int/solve. عدد و عبارت
/// دیگر خطای صادقانه است (برخلاف diff که مرتبهٔ عددی هم می‌پذیرد).
pub(crate) fn var_name_arg(
    v: &Value,
    fn_name: &str,
    line: u32,
    col: u32,
) -> Result<String, McError> {
    match v {
        Value::Sym(s) => match &**s {
            Sym::Symbol(n) => Ok(n.to_string()),
            _ => Err(McError::new(
                ids::TYPE_ERROR,
                line,
                col,
                format!("{fn_name}: the variable argument must be a symbolic variable."),
                format!("{fn_name}: آرگومان متغیر باید متغیر سمبولیک باشد."),
            )),
        },
        Value::Char(s) => Ok(s.clone()),
        _ => Err(McError::new(
            ids::TYPE_ERROR,
            line,
            col,
            format!("{fn_name}: expected a variable (sym/char)."),
            format!("{fn_name}: متغیر لازم است (sym/char)."),
        )),
    }
}

/// خطای int معین — پیام صادقانهٔ موتور با اشارهٔ مسیر عددی integral()
/// (سند ۰۵ §۵: «معین = دقیق + cross-check عددی؛ شکست = خطا نه حدس»).
fn int_definite_err(e: CasError, line: u32, col: u32) -> McError {
    let why = match e {
        CasError::Unsupported(why) => why.to_string(),
        CasError::DivByZero => "division by zero while simplifying the antiderivative.".to_string(),
        _ => "the antiderivative could not be simplified exactly.".to_string(),
    };
    McError::new(
        ids::UNSUPPORTED,
        line,
        col,
        format!("int: {why}"),
        format!("int: {why} — برای پاس عددی از integral() استفاده کنید."),
    )
}

/// `int` سمبولیک — سند ۰۵ §۵. پاریت متلب: int(S)، int(S, x) و
/// int(S, x, a, b) معین. شکست نامعین → گرهٔ unevaluated `int(f, x)`
/// (echo همان را می‌بیند؛ diff آن با قضیهٔ بنیادی حسابان کار می‌کند —
/// CAS-2 هسته)؛ شکست معین → خطای صادقانه با اشارهٔ integral().
/// هرگز جواب غلطِ مطمئن‌نما نه (اصل ۵ سند ۰۰).
pub fn int_sym(args: &[Value], line: u32, col: u32) -> Result<Value, McError> {
    if !matches!(args.len(), 1 | 2 | 4) {
        return Err(McError::new(
            ids::TYPE_ERROR,
            line,
            col,
            "int: symbolic form takes 1, 2 or 4 arguments: int(S), int(S, x) or int(S, x, a, b).",
            "int: شکل سمبولیک ۱، ۲ یا ۴ آرگومان می‌گیرد: int(S)، int(S, x) یا int(S, x, a, b).",
        ));
    }
    let f = operand_sym(&args[0], line, col)?;
    let x = match args.len() {
        1 => mc_cas::diff::default_var(&f).map_err(|err| cas_err(err, line, col))?,
        _ => var_name_arg(&args[1], "int", line, col)?,
    };
    if args.len() == 4 {
        let a = operand_sym(&args[2], line, col)?;
        let b = operand_sym(&args[3], line, col)?;
        return match mc_cas::int::integrate_definite(&f, &x, &a, &b) {
            Ok(tree) => Ok(Value::Sym(Arc::new(tree))),
            Err(e) => Err(int_definite_err(e, line, col)),
        };
    }
    match mc_cas::int::integrate(&f, &x) {
        Ok(Some(tree)) => Ok(Value::Sym(Arc::new(tree))),
        // شکست صادقانه → گرهٔ unevaluated؛ نمایش int(f, x) و diff آن FTC است
        Ok(None) => Ok(Value::Sym(Arc::new(Sym::Fn(
            Arc::from("int"),
            vec![f, Sym::Symbol(Arc::from(x.as_str()))],
        )))),
        Err(e) => Err(cas_err(e, line, col)),
    }
}

/// `solve` سمبولیک — سند ۰۵ §۸: «solve همیشه list برمی‌گرداند».
/// بارگذاری MATLAB-گونه: هر آرگومان Symbol/char = متغیر، بقیه Sym =
/// معادله در فرم eq = 0 (لیترال `[…]` ماتریس است و عضو Sym نمی‌پذیرد —
/// CAS-0؛ پس دستگاه با آرگومان‌های چندگانه داده می‌شود):
/// solve(S) / solve(S, x) — تک‌معادله → لیست ریشه‌های حقیقی؛
/// solve(S1, S2) / solve(S1, S2, x, y) — دستگاه (خطی یکتا/پارامتریک با
/// _t یا جفت غیرخطی ۲×۲) → لیست تخت به‌ازای هر متغیر در ترتیب vars.
/// تک‌معادله با چند متغیر بدون نام → خطای ابهام صادقانه. فراتر از
/// جدول/مختلط → خطای صادقانه، هرگز ریشهٔ کاذب از ژنراتورهای اُپک نه.
pub fn solve_sym(args: &[Value], line: u32, col: u32) -> Result<Value, McError> {
    if args.is_empty() {
        return Err(McError::new(
            ids::TYPE_ERROR,
            line,
            col,
            "solve: needs at least one equation: solve(S), solve(S, x) or solve(S1, S2, x, y).",
            "solve: دست‌کم یک معادله لازم است: solve(S)، solve(S, x) یا solve(S1, S2, x, y).",
        ));
    }
    // جداسازی آرگومان‌ها: نماد/char = متغیر؛ بقیه = معادله؛ لیست = معادله‌ها
    let mut eqs: Vec<Sym> = Vec::new();
    let mut vars: Vec<String> = Vec::new();
    for a in args {
        match a {
            Value::List(vs) => {
                if vs.is_empty() {
                    return Err(McError::new(
                        ids::TYPE_ERROR,
                        line,
                        col,
                        "solve: the equation list must not be empty.",
                        "solve: فهرست معادلات نمی‌تواند خالی باشد.",
                    ));
                }
                for v in vs {
                    eqs.push(operand_sym(v, line, col)?);
                }
            }
            Value::Char(_) => vars.push(var_name_arg(a, "solve", line, col)?),
            Value::Sym(s) if matches!(&**s, Sym::Symbol(_)) => {
                vars.push(var_name_arg(a, "solve", line, col)?)
            }
            v => eqs.push(operand_sym(v, line, col)?),
        }
    }
    if eqs.is_empty() {
        return Err(McError::new(
            ids::TYPE_ERROR,
            line,
            col,
            "solve: no equation found — symbolic expressions are equations in eq = 0 form.",
            "solve: معادله‌ای پیدا نشد — عبارت‌های سمبولیک در فرم eq = 0 معادله‌اند.",
        ));
    }
    // متغیر بدون نام → انتخاب خودکار = اجتماع نمادهای آزاد (symvar متلب‌گونه)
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
        let roots =
            mc_cas::solve::solve_expr(&eqs[0], &vars[0]).map_err(|e| cas_err(e, line, col))?;
        return Ok(Value::List(
            roots.into_iter().map(|r| Value::Sym(Arc::new(r))).collect(),
        ));
    }
    if vars.is_empty() {
        return Err(McError::new(
            ids::TYPE_ERROR,
            line,
            col,
            "solve: the equations contain no symbolic variable.",
            "solve: معادله‌ها هیچ متغیر سمبولیک ندارند.",
        ));
    }
    // دستگاه (خطی یکتا/پارامتریک یا غیرخطی ۲×۲) — لیست تخت به‌ازای هر متغیر
    let sols = mc_cas::solve::solve_system(&eqs, &vars).map_err(|e| cas_err(e, line, col))?;
    Ok(Value::List(
        sols.into_iter().map(|r| Value::Sym(Arc::new(r))).collect(),
    ))
}

// ---------------------------------------------------------------------------
// گام 4.4/CAS-3 فاز ۳ — سیم‌کشی dsolve (سند ۰۵ §۹) و vpa (جدول سند ۰۳)
// ---------------------------------------------------------------------------

/// `vpa(e[, n])` — نمایش اعشاری با n رقم معنی‌دار (زیرمجموعهٔ دقیق:
/// گویا → بسط اعشاری دقیق، Real → double، نمادین → خطای صادقانه).
/// خروجی Char (انحراف مستند COMPATIBILITY از sym متلب).
pub fn vpa_sym(args: &[Value], line: u32, col: u32) -> Result<Value, McError> {
    if args.is_empty() || args.len() > 2 {
        return Err(McError::new(
            ids::TYPE_ERROR,
            line,
            col,
            "vpa: needs vpa(expr) or vpa(expr, digits).",
            "vpa: به vpa(expr) یا vpa(expr, digits) نیاز است.",
        ));
    }
    let e = operand_sym(&args[0], line, col)?;
    let digits: usize = match args.len() {
        1 => 32, // پاریت متلب: vpa(e) = ۳۲ رقم
        _ => match &args[1] {
            Value::Double(m) => {
                let v = m.get(0, 0);
                if !v.is_finite() || v < 1.0 || v.fract() != 0.0 {
                    return Err(McError::new(
                        ids::TYPE_ERROR,
                        line,
                        col,
                        "vpa: digits must be a positive integer (1..200).",
                        "vpa: ارقام باید عدد صحیح مثبت باشد (۱ تا ۲۰۰).",
                    ));
                }
                v as usize
            }
            _ => {
                return Err(McError::new(
                    ids::TYPE_ERROR,
                    line,
                    col,
                    "vpa: digits must be a positive integer (1..200).",
                    "vpa: ارقام باید عدد صحیح مثبت باشد (۱ تا ۲۰۰).",
                ));
            }
        },
    };
    let s = mc_cas::vpa::vpa_string(&e, digits).map_err(|err| cas_err(err, line, col))?;
    Ok(Value::Char(s))
}

/// جاست-به‌برگردان نت‌دار متلب: «'D2y + y = 0'» → معادلهٔ Sym در فرم
/// expr = 0 با گره‌های کانونی diff. زیرمجموعه: اعداد صحیح/اعشار، شناسه‌های
/// تک‌حرفی (مجهول، متغیر مستقل، پارامتر)، D{k}y، توابع جدولی
/// exp/sin/cos/tan/log/atan/sqrt/abs، چهار عمل + توان، پرانتز، یک «=».
/// مجهول = حرف بعد از Dها (باید یکنواخت باشد)؛ متغیر مستقل = آرگومان دوم
/// یا «x». شناسهٔ برابر با مجهول → fn(mehul)؛ برابر با متغیر مستقل →
/// Symbol؛ بقیه → Symbol پارامتر. چندحرفیِ ناشناخته خطای صادقانه می‌دهد
/// (گیر تایپو — اصل صداقت سند ۰۰).
fn parse_d_notation(src: &str, var: &str) -> Result<Sym, McError> {
    use Sym::Symbol;

    #[derive(Clone, Debug, PartialEq)]
    enum Tok {
        Num(String),
        Dtok { k: usize },
        Fn(String),
        Ident(char),
        Plus,
        Minus,
        Star,
        Slash,
        Caret,
        LParen,
        RParen,
        Eq,
    }
    let bad = |msg_en: &str, msg_fa: &str| {
        McError::new(
            ids::TYPE_ERROR,
            0,
            0,
            msg_en.to_string(),
            msg_fa.to_string(),
        )
    };
    let mut toks: Vec<Tok> = Vec::new();
    let mut dep_letter: Option<char> = None;
    let cs: Vec<char> = src.chars().collect();
    let mut i = 0usize;
    while i < cs.len() {
        let c = cs[i];
        match c {
            ' ' | '\t' => i += 1,
            '+' => {
                toks.push(Tok::Plus);
                i += 1;
            }
            '-' => {
                toks.push(Tok::Minus);
                i += 1;
            }
            '*' => {
                toks.push(Tok::Star);
                i += 1;
            }
            '/' => {
                toks.push(Tok::Slash);
                i += 1;
            }
            '^' => {
                toks.push(Tok::Caret);
                i += 1;
            }
            '(' => {
                toks.push(Tok::LParen);
                i += 1;
            }
            ')' => {
                toks.push(Tok::RParen);
                i += 1;
            }
            '=' => {
                toks.push(Tok::Eq);
                i += 1;
            }
            'D' | 'd' => {
                i += 1;
                let mut k = String::new();
                while i < cs.len() && cs[i].is_ascii_digit() {
                    k.push(cs[i]);
                    i += 1;
                }
                if i >= cs.len() || !cs[i].is_alphabetic() {
                    return Err(bad(
                        "dsolve: D must be followed by the dependent variable letter (Dy, D2y, ...).",
                        "dsolve: بعد از D باید حرف مجهول بیاید (Dy، D2y و ...).",
                    ));
                }
                let dep = cs[i];
                i += 1;
                let order: usize = if k.is_empty() {
                    1
                } else {
                    k.parse().map_err(|_| {
                        bad(
                            "dsolve: derivative order in the D-notation is too large.",
                            "dsolve: مرتبهٔ مشتق در نت‌دار بیش از حد بزرگ است.",
                        )
                    })?
                };
                if order == 0 {
                    return Err(bad(
                        "dsolve: derivative order must be at least 1 (use the plain letter for y itself).",
                        "dsolve: مرتبهٔ مشتق باید دست‌کم ۱ باشد (برای خودِ y فقط حرف).",
                    ));
                }
                if let Some(prev) = dep_letter {
                    if prev != dep {
                        return Err(bad(
                            "dsolve: more than one dependent variable in the D-notation is ambiguous.",
                            "dsolve: بیش از یک مجهول در نت‌دار مبهم است.",
                        ));
                    }
                } else {
                    dep_letter = Some(dep);
                }
                toks.push(Tok::Dtok { k: order });
            }
            c if c.is_alphabetic() => {
                // توابع جدولی با «(» بلافاصله؛ غیر از آن شناسه‌های
                // تک‌حرفی — چندحرفیِ ناشناخته خطای صادقانه (گیر تایپو).
                let mut run = String::new();
                while i < cs.len() && cs[i].is_alphabetic() {
                    run.push(cs[i]);
                    i += 1;
                }
                const FNS: [&str; 8] = ["exp", "sin", "cos", "tan", "log", "atan", "sqrt", "abs"];
                if FNS.contains(&run.as_str()) && i < cs.len() && cs[i] == '(' {
                    toks.push(Tok::Fn(run));
                } else if run.len() == 1 {
                    let Some(c0) = run.chars().next() else {
                        return Err(bad(
                            "dsolve: internal tokenizer error.",
                            "dsolve: خطای داخلی توکن‌ساز نت‌دار.",
                        ));
                    };
                    toks.push(Tok::Ident(c0));
                } else {
                    return Err(bad(
                        &format!("dsolve: unknown identifier '{run}' — identifiers are single letters; functions: exp/sin/cos/tan/log/atan/sqrt/abs."),
                        &format!("dsolve: شناسهٔ ناشناختهٔ '{run}' — شناسه‌ها تک‌حرف‌اند؛ توابع: exp/sin/cos/tan/log/atan/sqrt/abs."),
                    ));
                }
            }
            c if c.is_ascii_digit() || c == '.' => {
                let mut num = String::new();
                let mut dots = 0usize;
                while i < cs.len() && (cs[i].is_ascii_digit() || cs[i] == '.') {
                    if cs[i] == '.' {
                        dots += 1;
                    }
                    num.push(cs[i]);
                    i += 1;
                }
                if dots > 1 {
                    return Err(bad(
                        "dsolve: malformed numeric literal.",
                        "dsolve: عدد بدشکل در نت‌دار.",
                    ));
                }
                toks.push(Tok::Num(num));
            }
            other => {
                return Err(bad(
                    &format!("dsolve: unexpected character '{other}' in the D-notation string."),
                    &format!("dsolve: نویسهٔ غیرمنتظرهٔ '{other}' در رشتهٔ نت‌دار."),
                ));
            }
        }
    }
    let dep = dep_letter.ok_or_else(|| {
        bad(
            "dsolve: no derivative found — write the ODE in D-notation like 'D2y + y = 0'.",
            "dsolve: هیچ مشتقی پیدا نشد — معادله را نت‌دار بنویسید مثل 'D2y + y = 0'.",
        )
    })?;
    let eq_count = toks.iter().filter(|t| matches!(t, Tok::Eq)).count();
    if eq_count > 1 {
        return Err(bad(
            "dsolve: exactly one '=' is allowed in the D-notation equation.",
            "dsolve: در معادلهٔ نت‌دار تنها یک '=' مجاز است.",
        ));
    }

    struct P<'a> {
        toks: &'a [Tok],
        pos: usize,
        dep: char,
        var: char,
    }
    impl P<'_> {
        fn peek(&self) -> Option<&Tok> {
            self.toks.get(self.pos)
        }
        fn primary(&mut self, var: &Sym, dep_name: &Arc<str>) -> Result<Sym, McError> {
            let bad =
                |m: &'static str| McError::new(ids::TYPE_ERROR, 0, 0, m.to_string(), m.to_string());
            let Some(t) = self.toks.get(self.pos) else {
                return Err(bad("dsolve: unexpected end of the D-notation equation."));
            };
            self.pos += 1;
            match t {
                Tok::Num(txt) => {
                    // دقیق: اعشار → گویا (مثل 0.5 → 1/2)
                    if let Some((ip, fp)) = txt.split_once('.') {
                        let den: i128 = 10i128.pow(fp.len() as u32);
                        let whole: i128 = format!("{ip}{fp}")
                            .parse()
                            .map_err(|_| bad("dsolve: numeric literal out of range."))?;
                        let (n, d) = reduce(whole, den);
                        if n > i64::MAX as i128 || d > i64::MAX as i128 {
                            return Err(bad(
                                "dsolve: numeric literal out of exact range (use ≤ i64).",
                            ));
                        }
                        Sym::rat(n as i64, d as i64)
                            .map_err(|_| bad("dsolve: numeric literal out of exact range."))
                    } else {
                        let v: i64 = txt.parse().map_err(|_| {
                            bad("dsolve: numeric literal out of exact range (use ≤ i64).")
                        })?;
                        Ok(Sym::int(v))
                    }
                }
                Tok::Fn(name) => {
                    match self.peek() {
                        Some(Tok::LParen) => {
                            self.pos += 1;
                        }
                        _ => {
                            return Err(bad(
                                "dsolve: function call must be followed by parentheses.",
                            ))
                        }
                    }
                    let inner = self.expr(var, dep_name)?;
                    match self.peek() {
                        Some(Tok::RParen) => {
                            self.pos += 1;
                        }
                        _ => {
                            return Err(bad(
                                "dsolve: missing closing parenthesis of the function call.",
                            ))
                        }
                    }
                    Sym::fn_of(name, vec![inner]).map_err(|e| {
                        McError::new(ids::TYPE_ERROR, 0, 0, format!("{e:?}"), format!("{e:?}"))
                    })
                }
                Tok::Dtok { k } => {
                    let mut inner = Sym::Fn(dep_name.clone(), vec![var.clone()]);
                    for _ in 0..*k {
                        inner = Sym::Fn(Arc::from("diff"), vec![inner, var.clone()]);
                    }
                    Ok(inner)
                }
                Tok::Ident(c) => {
                    if *c == self.dep {
                        Ok(Sym::Fn(dep_name.clone(), vec![var.clone()]))
                    } else if *c == self.var {
                        Ok(var.clone())
                    } else {
                        Ok(Symbol(Arc::from(c.encode_utf8(&mut [0u8; 4]))))
                    }
                }
                Tok::LParen => {
                    let v = self.expr(var, dep_name)?;
                    match self.peek() {
                        Some(Tok::RParen) => {
                            self.pos += 1;
                            Ok(v)
                        }
                        _ => Err(bad(
                            "dsolve: missing closing parenthesis in the D-notation equation.",
                        )),
                    }
                }
                _ => Err(bad("dsolve: unexpected token in the D-notation equation.")),
            }
        }
        fn power(&mut self, var: &Sym, dep_name: &Arc<str>) -> Result<Sym, McError> {
            let base = self.primary(var, dep_name)?;
            if let Some(Tok::Caret) = self.peek() {
                self.pos += 1;
                let ex = self.power(var, dep_name)?;
                return Sym::pow(base, ex).map_err(|e| {
                    McError::new(ids::TYPE_ERROR, 0, 0, format!("{e:?}"), format!("{e:?}"))
                });
            }
            Ok(base)
        }
        fn unary(&mut self, var: &Sym, dep_name: &Arc<str>) -> Result<Sym, McError> {
            if let Some(Tok::Minus) = self.peek() {
                self.pos += 1;
                return Ok(Sym::negated(self.unary(var, dep_name)?));
            }
            if let Some(Tok::Plus) = self.peek() {
                self.pos += 1;
            }
            self.power(var, dep_name)
        }
        fn term(&mut self, var: &Sym, dep_name: &Arc<str>) -> Result<Sym, McError> {
            let mut acc = self.unary(var, dep_name)?;
            loop {
                match self.peek() {
                    Some(Tok::Star) => {
                        self.pos += 1;
                        let r = self.unary(var, dep_name)?;
                        acc = Sym::times(acc, r);
                    }
                    Some(Tok::Slash) => {
                        self.pos += 1;
                        let r = self.unary(var, dep_name)?;
                        acc = Sym::over(acc, r).map_err(|e| {
                            McError::new(ids::TYPE_ERROR, 0, 0, format!("{e:?}"), format!("{e:?}"))
                        })?;
                    }
                    _ => break,
                }
            }
            Ok(acc)
        }
        fn expr(&mut self, var: &Sym, dep_name: &Arc<str>) -> Result<Sym, McError> {
            let mut acc = self.term(var, dep_name)?;
            loop {
                match self.peek() {
                    Some(Tok::Plus) => {
                        self.pos += 1;
                        let r = self.term(var, dep_name)?;
                        acc = Sym::plus(acc, r);
                    }
                    Some(Tok::Minus) => {
                        self.pos += 1;
                        let r = self.term(var, dep_name)?;
                        acc = Sym::minus(acc, r);
                    }
                    _ => break,
                }
            }
            Ok(acc)
        }
    }

    let dep_name: Arc<str> = Arc::from(dep.encode_utf8(&mut [0u8; 4]));
    let var_c = var.chars().next().unwrap_or('x');
    let mut p = P {
        toks: &toks,
        pos: 0,
        dep,
        var: var_c,
    };
    let var_sym = Symbol(Arc::from(var));
    let lhs = p.expr(&var_sym, &dep_name)?;
    let rhs = if p.pos < toks.len() {
        match p.peek() {
            Some(Tok::Eq) => {
                p.pos += 1;
                Some(p.expr(&var_sym, &dep_name)?)
            }
            _ => None,
        }
    } else {
        None
    };
    if p.pos != toks.len() {
        return Err(bad(
            "dsolve: trailing tokens after the D-notation equation.",
            "dsolve: نویسه‌های اضافی بعد از معادلهٔ نت‌دار.",
        ));
    }
    match rhs {
        Some(r) => Ok(Sym::minus(lhs, r)),
        None => Ok(lhs),
    }
}

/// کسر ساده‌شدهٔ عدد اعشاری نت‌دار (gcd با الگوریتم اقلیدسی i128).
fn reduce(mut a: i128, b: i128) -> (i128, i128) {
    if b == 0 {
        return (a, b);
    }
    let (sign, b) = if b < 0 { (-1i128, -b) } else { (1i128, b) };
    a *= sign;
    let (mut x, mut y) = (a, b);
    while y != 0 {
        let t = x % y;
        x = y;
        y = t;
    }
    (a / x, b / x)
}

/// `dsolve('D2y + y = 0'[, 'x'])` یا `dsolve(S)` با گره‌های کانونی —
/// فاز ۳ گام 4.4/CAS-3 (سند ۰۵ §۹). خروجی: لیست شاخه‌های صریح y(var)
/// با ثابت‌های C1… (Value::List از Sym — پاریت چندشاخه‌ای).
pub fn dsolve_sym(args: &[Value], line: u32, col: u32) -> Result<Value, McError> {
    if args.is_empty() || args.len() > 2 {
        return Err(McError::new(
            ids::TYPE_ERROR,
            line,
            col,
            "dsolve: needs dsolve('D2y + y = 0') or dsolve('D2y + y = 0', 'x').",
            "dsolve: به dsolve('D2y + y = 0') یا dsolve('D2y + y = 0', 'x') نیاز است.",
        ));
    }
    let var: String = match args.len() {
        2 => match &args[1] {
            Value::Char(s)
                if s.chars().count() == 1
                    && s.chars().next().is_some_and(|c| c.is_alphabetic()) =>
            {
                s.to_string()
            }
            _ => {
                return Err(McError::new(
                    ids::TYPE_ERROR,
                    line,
                    col,
                    "dsolve: the independent variable must be a single letter char string like 'x'.",
                    "dsolve: متغیر مستقل باید رشتهٔ تک‌حرفی مثل 'x' باشد.",
                ));
            }
        },
        _ => "x".to_string(),
    };
    let eq: Sym = match &args[0] {
        Value::Char(txt) => parse_d_notation(txt, &var)?,
        Value::Sym(_) => operand_sym(&args[0], line, col)?,
        _ => {
            return Err(McError::new(
                ids::TYPE_ERROR,
                line,
                col,
                "dsolve: the equation must be a D-notation char string like 'D2y + y = 0' or a canonical symbolic expression.",
                "dsolve: معادله باید رشتهٔ نت‌دار مثل 'D2y + y = 0' یا عبارت سمبولیک کانونی باشد.",
            ));
        }
    };
    let branches = mc_cas::dsolve::dsolve(&eq).map_err(|e| cas_err(e, line, col))?;
    Ok(Value::List(
        branches
            .into_iter()
            .map(|b| Value::Sym(Arc::new(b)))
            .collect(),
    ))
}

/// `factor(e)` (گام 4.4/CAS-3 فاز ۴) — تجزیهٔ عدد صحیح (تقسیم آزمایشی +
/// میلر-رابین قطعی) و چندجمله‌ای یک‌متغیره (نرمال‌سازی گویا + content +
/// square-free + جداسازی ریشهٔ گویا با مضرب دقیق؛ باقی‌ماندهٔ square-free
/// دست‌نخورده — زیرمجموعهٔ مستند سند ۰۵ §۱۱). خروجی فرم ضربی Sym؛
/// چندمتغیره/غیرچندجمله‌ای → خطای صادقانه.
pub fn factor_sym(args: &[Value], line: u32, col: u32) -> Result<Value, McError> {
    if args.len() != 1 {
        return Err(McError::new(
            ids::TYPE_ERROR,
            line,
            col,
            "factor: needs exactly one argument.",
            "factor: دقیقاً یک آرگومان لازم است.",
        ));
    }
    // پاریت متلب: factor(n) عددی → بردار اعداد اول؛ factor(sym(عدد)) →
    // cell اعداد اول؛ factor(چندجمله‌ای) → فرم ضربی سمبولیک
    match &args[0] {
        Value::Double(m) if m.is_scalar() => {
            let v = m.get(0, 0);
            if !v.is_finite() || v.fract() != 0.0 || v.abs() > 9.0e15 {
                return Err(McError::new(
                    ids::TYPE_ERROR,
                    line,
                    col,
                    "factor: exact integer factorization needs an integral value in range.",
                    "factor: تجزیهٔ دقیق عدد صحیح نیاز به مقدار صحیح در بازه دارد.",
                ));
            }
            let primes = mc_cas::factor::factor_int_list_i64(v as i64)
                .map_err(|err| cas_err(err, line, col))?;
            Ok(Value::List(
                primes
                    .into_iter()
                    .map(|p| Value::Double(mc_core::Matrix::scalar(p as f64)))
                    .collect(),
            ))
        }
        Value::Sym(s) => match &**s {
            Sym::Integer(n) => {
                let primes =
                    mc_cas::factor::factor_int_list(n).map_err(|err| cas_err(err, line, col))?;
                Ok(Value::List(
                    primes
                        .into_iter()
                        .map(|p| Value::Sym(Arc::new(Sym::Integer(p))))
                        .collect(),
                ))
            }
            Sym::Rational(r) => {
                let num = mc_cas::factor::factor_int_list(r.numer())
                    .map_err(|err| cas_err(err, line, col))?;
                let den = mc_cas::factor::factor_int_list(r.denom())
                    .map_err(|err| cas_err(err, line, col))?;
                let to_list = |v: Vec<_>| {
                    Value::List(
                        v.into_iter()
                            .map(|p| Value::Sym(Arc::new(Sym::Integer(p))))
                            .collect(),
                    )
                };
                Ok(Value::List(vec![to_list(num), to_list(den)]))
            }
            _ => {
                let e = operand_sym(&args[0], line, col)?;
                let out = mc_cas::factor::factor(&e).map_err(|err| cas_err(err, line, col))?;
                Ok(Value::Sym(Arc::new(out)))
            }
        },
        _ => Err(McError::new(
            ids::TYPE_ERROR,
            line,
            col,
            "factor: the argument must be a symbolic expression or an integral scalar.",
            "factor: آرگومان باید عبارت سمبولیک یا اسکالر صحیح باشد.",
        )),
    }
}

/// مقایسه (`==`، `~=`، `<`، …) وقتی دست‌کم یک سمت سمبولیک است — متلب گرهٔ
/// «رابطهٔ سمبولیک» می‌سازد (کلاس sym)؛ `solve(x^2 - 1 == 0, x)` همین را
/// می‌گیرد. فراخوان: `apply_compare` در eval.rs باید پیش از مسیر عددی، وقتی
/// یکی از عملوندها `Value::Sym` است، به این‌جا بدهد (الگوی apply_binary).
pub fn compare_sym(
    op: mc_parser::CmpOp,
    l: &Value,
    r: &Value,
    line: u32,
    col: u32,
) -> Result<Value, McError> {
    let name = match op {
        mc_parser::CmpOp::Eq => "eq",
        mc_parser::CmpOp::Ne => "ne",
        mc_parser::CmpOp::Lt => "lt",
        mc_parser::CmpOp::Le => "le",
        mc_parser::CmpOp::Gt => "gt",
        mc_parser::CmpOp::Ge => "ge",
    };
    let a = operand_sym(l, line, col)?;
    let b = operand_sym(r, line, col)?;
    Ok(Value::Sym(Arc::new(mc_cas::classical::relation(
        name, a, b,
    ))))
}
