//! disp/fprintf/sprintf — خروجی صریط کنسول و موتور قالب printf (ROADMAP 2.4 + تسک ۶۰).
//!
//! - `disp(v)`: مثل متلب بدون نام متغیر و بدون کوتیشن برای رشته چاپ می‌کند
//!   و یک سطر جدید می‌گذارد. خروجی مستقل از `;` است و `ans` را ست نمی‌کند.
//! - `fprintf(fmt, ...)` / `sprintf(fmt, ...)`: موتور قالب سبک C/MATLAB —
//!   تبدیل‌های `%d %i %u %f %e %E %g %G %s %c %x %X %o %%` با پرچم‌های
//!   `- 0 + ' ' #`، عرض و `.دقت`، و گریزهای `\n \t \r \\ \xHH \x{HH}`.
//!   سمانتیک متلب: آرگومان عددی برداری عنصر‌به‌عنصر (ستونی) مصرف می‌شود و
//!   قالب تا تمام‌شدن اتم‌ها دوباره می‌چرخد؛ اگر اتم‌ها وسط قالب تمام شوند
//!   خروجی همان‌جا ساکت قطع می‌شود.
//! - مشخص‌کنندهٔ ناشناخته → خطای صادقانه MC:E9xxx (قرارداد سند ۰۳ §14
//!   «honest error»). هیچ panic/unwrap در مسیر محصول (سند ۰۲ §9).

use crate::format::{format_value_spec, DisplaySpec};
use mc_core::{ids, Matrix, McError, Value};

/// متن `disp` — دقیقاً یک آرگومان.
pub fn disp_text(
    args: &[Value],
    line: u32,
    col: u32,
    spec: &DisplaySpec,
) -> Result<String, McError> {
    if args.len() != 1 {
        return Err(McError::new(
            ids::TYPE_ERROR,
            line,
            col,
            "disp: exactly one argument is required.",
            "disp: دقیقاً یک آرگومان لازم است.",
        ));
    }
    Ok(match &args[0] {
        Value::Char(s) => format!("{s}\n"),
        v => format_value_spec(v, spec),
    })
}

/// متن `fprintf` — رشتهٔ قالب + آرگومان‌ها؛ بدون افزودن سطر جدید (متلب).
pub fn fprintf_text(args: &[Value], line: u32, col: u32) -> Result<String, McError> {
    sprintf_core("fprintf", args, line, col)
}

/// `input(prompt)` / `input(prompt, 's')` — ورودی تعاملی متلب (تسک ۶۰).
///
/// این محیط کنسول تعاملی ندارد، پس جواب‌ها از پیش در متغیر جلسهٔ
/// `MC_INPUTS` صف می‌شوند — بردار عددی یا cell رشته‌ها — و هر فراخوانی
/// «نخستین» عضو را مصرف می‌کند (صفِ کاهنده؛ تعریف دوبارهٔ MC_INPUTS صف را
/// از نو می‌سازد). حالت عددی رشته را با قاعدهٔ str2double تبدیل می‌کند و
/// حالت `'s'` عضو عددی را به متن تبدیل می‌کند. بدون صف → خطای صادقانهٔ
/// راهنما (نه مقدار ساختگی — قرارداد سند ۰۲ §9).
pub fn input_value(
    args: &[Value],
    env: &mut crate::env::Environment,
    line: u32,
    col: u32,
) -> Result<Value, McError> {
    if args.is_empty() || args.len() > 2 {
        return Err(McError::new(
            ids::TYPE_ERROR,
            line,
            col,
            "input: needs a prompt string and optionally 's'.",
            "input: رشتهٔ پرامپت و اختیاراً «s» لازم است.",
        ));
    }
    if !matches!(&args[0], Value::Char(_)) {
        return Err(McError::new(
            ids::TYPE_ERROR,
            line,
            col,
            "input: the prompt must be a char string like 'Capacity [h]: '.",
            "input: پرامپت باید رشتهٔ کاراکتری مثل 'Capacity [h]: ' باشد.",
        ));
    }
    let as_string = match args.get(1) {
        None => false,
        Some(Value::Char(s)) => s == "s",
        Some(_) => {
            return Err(McError::new(
                ids::TYPE_ERROR,
                line,
                col,
                "input: the second argument must be the flag 's'.",
                "input: آرگومان دوم باید پرچم «s» باشد.",
            ))
        }
    };
    let no_queue = || {
        McError::new(
            ids::TYPE_ERROR,
            line,
            col,
            "input() needs an interactive console, which this environment does not have. Provide the answers in advance in a variable named MC_INPUTS (numeric vector or cell of strings, consumed in order), e.g. MC_INPUTS = [240; 300; 360]; or MC_INPUTS = {'240', '1e3'}.",
            "input() به کنسول تعاملی نیاز دارد که این محیط ندارد. پاسخ‌ها را از پیش در متغیری به نام MC_INPUTS بگذارید (بردار عددی یا cell رشته‌ها که به ترتیب مصرف می‌شوند)، مثلاً MC_INPUTS = [240; 300; 360]; یا MC_INPUTS = {'240', '1e3'}.",
        )
    };
    let parse_num = |s: &str| -> f64 {
        let t = s.trim();
        if t.is_empty() {
            f64::NAN
        } else {
            match t.to_ascii_lowercase().as_str() {
                "inf" | "+inf" => f64::INFINITY,
                "-inf" => f64::NEG_INFINITY,
                "nan" => f64::NAN,
                _ => t.parse::<f64>().unwrap_or(f64::NAN),
            }
        }
    };
    let exhausted = || {
        McError::new(
            ids::TYPE_ERROR,
            line,
            col,
            "input: MC_INPUTS is empty — all answers were consumed. Add more entries or redefine MC_INPUTS.",
            "input: MC_INPUTS خالی است — همهٔ پاسخ‌ها مصرف شده‌اند. عضو بیشتری بیفزایید یا MC_INPUTS را دوباره تعریف کنید.",
        )
    };
    // صف هست ولی خالی شد → پیام «تمام شد» (نه راهنمای تعریف صف)
    if let Some(q) = env.get("MC_INPUTS") {
        let empty = match q {
            Value::Double(m) => m.numel() == 0,
            Value::List(items) => items.is_empty(),
            _ => false,
        };
        if empty {
            return Err(exhausted());
        }
    }
    let queue = env.get("MC_INPUTS");
    let (val, rest) = match queue {
        Some(Value::Double(m)) if m.numel() > 0 => {
            // بردار عددی: عضو اول مصرف، بقیه به‌صورت ستون باقی می‌ماند
            let head = m.get_linear(0);
            let data: Vec<f64> = (1..m.numel()).map(|k| m.get_linear(k)).collect();
            let v = if as_string {
                Value::Char(gen_text(head, None, false))
            } else {
                Value::Double(Matrix::scalar(head))
            };
            (v, Value::Double(Matrix::from_columns(data.len(), 1, data)))
        }
        Some(Value::List(items)) if !items.is_empty() => {
            let v = match &items[0] {
                Value::Char(s) if !as_string => Value::Double(Matrix::scalar(parse_num(s))),
                Value::Char(s) => Value::Char(s.clone()),
                Value::Double(m) if m.is_scalar() => {
                    let head = m.get(0, 0);
                    if as_string {
                        Value::Char(gen_text(head, None, false))
                    } else {
                        Value::Double(Matrix::scalar(head))
                    }
                }
                other => {
                    return Err(McError::new(
                        ids::TYPE_ERROR,
                        line,
                        col,
                        format!(
                        "input: MC_INPUTS entries must be char strings or numeric scalars, got {}.",
                        other.class_name()
                    ),
                        format!(
                        "input: اعضای MC_INPUTS باید رشتهٔ char یا اسکالر عددی باشند؛ {} دریافت شد.",
                        other.class_name()
                    ),
                    ))
                }
            };
            let rest_items = items[1..].to_vec();
            let rest = if rest_items.is_empty() {
                Value::Double(Matrix::full(0, 0, 0.0))
            } else {
                Value::List(rest_items)
            };
            (v, rest)
        }
        _ => return Err(no_queue()),
    };
    env.set("MC_INPUTS", rest);
    Ok(val)
}

/// یک عنصر مصرف‌شوندهٔ قالب — عدد یا رشته.
#[derive(Clone, Debug, PartialEq)]
enum Atom {
    Num(f64),
    Str(String),
}

/// مشخص‌کنندهٔ `%[flags][width][.precision]conv` — `len` = بایت‌های مصرف‌شده
/// بعد از `%` (شامل نویسهٔ تبدیل).
struct Conv<'a> {
    flags: &'a str,
    width: Option<usize>,
    prec: Option<usize>,
    ch: char,
    len: usize,
}

/// موتور مشترک fprintf/sprintf — `args[0]` قالب و بقیه داده.
pub fn sprintf_core(name: &str, args: &[Value], line: u32, col: u32) -> Result<String, McError> {
    let fmt = match args.first() {
        Some(Value::Char(s)) => s.clone(),
        Some(_) => {
            return Err(McError::new(
                ids::TYPE_ERROR,
                line,
                col,
                format!("{name}: the format must be a char string like 'x = %d\\n'."),
                format!("{name}: قالب باید رشتهٔ کاراکتری مثل 'x = %d\\n' باشد."),
            ))
        }
        None => {
            return Err(McError::new(
                ids::TYPE_ERROR,
                line,
                col,
                format!("{name}: a format string is required."),
                format!("{name}: رشتهٔ قالب لازم است."),
            ))
        }
    };
    let atoms = atoms_of(name, &args[1..], line, col)?;
    let mut out = String::new();
    let mut ai = 0usize; // ایندکس اتم بعدی مصرف‌شونده
    loop {
        let before = ai;
        out.push_str(&run_format(name, &fmt, &atoms, &mut ai, line, col)?);
        // قالب بدون تبدیل یا اتم‌های تمام‌شده: پایان (بدون چرخهٔ بی‌نهایت)
        if ai == before || ai >= atoms.len() {
            break;
        }
    }
    Ok(out)
}

/// اتم‌های آرگومان‌های داده: رشته = یک اتم؛ عددی = هر عنصر یک اتم (ستونی)؛
/// مختلط = بخش حقیقی (رفتار متلب).
fn atoms_of(name: &str, args: &[Value], line: u32, col: u32) -> Result<Vec<Atom>, McError> {
    let mut atoms = Vec::new();
    for a in args {
        match a {
            Value::Char(s) => atoms.push(Atom::Str(s.clone())),
            Value::Double(m) => {
                for i in 0..m.numel() {
                    atoms.push(Atom::Num(m.get_linear(i)));
                }
            }
            Value::Complex(z) => {
                for i in 0..z.numel() {
                    atoms.push(Atom::Num(z.get_linear(i).0));
                }
            }
            other => {
                return Err(McError::new(
                    ids::TYPE_ERROR,
                    line,
                    col,
                    format!(
                        "{name}: data arguments must be numeric or char, got {}.",
                        other.class_name()
                    ),
                    format!(
                        "{name}: آرگومان‌های داده باید عددی یا char باشند؛ {} دریافت شد.",
                        other.class_name()
                    ),
                ));
            }
        }
    }
    Ok(atoms)
}

/// یک دور اجرای قالب — اتم‌ها از `ai` مصرف می‌شوند؛ اگر وسط قالب اتمی نماند،
/// خروجی تا همان‌جا برگردانده می‌شود (سمانتیک متلب).
fn run_format(
    name: &str,
    fmt: &str,
    atoms: &[Atom],
    ai: &mut usize,
    line: u32,
    col: u32,
) -> Result<String, McError> {
    let mut out = String::new();
    let mut i = 0usize;
    while i < fmt.len() {
        let c = fmt[i..].chars().next().unwrap_or('%');
        // گریزهای سادگی — بقیهٔ کاراکترها عیناً
        if c == '\\' && i + 1 < fmt.len() {
            if let Some((mapped, used)) = escape_at(fmt, i + 1) {
                out.push(mapped);
                i += 1 + used;
                continue;
            }
        }
        if c != '%' {
            out.push(c);
            i += c.len_utf8();
            continue;
        }
        let Some(cv) = parse_conv(&fmt[i + 1..]) else {
            return Err(McError::new(
                ids::TYPE_ERROR,
                line,
                col,
                format!("{name}: incomplete format specifier (missing conversion character)."),
                format!("{name}: مشخص‌کنندهٔ قالب ناقص است (نویسهٔ تبدیل نیامده)."),
            ));
        };
        i += 1 + cv.len;
        if cv.ch == '%' {
            out.push('%');
            continue;
        }
        if *ai >= atoms.len() {
            // اتم‌ها تمام شد — متلب خروجی را همین‌جا قطع می‌کند
            return Ok(out);
        }
        let atom = &atoms[*ai];
        *ai += 1;
        out.push_str(&format_atom(name, &cv, atom, line, col)?);
    }
    Ok(out)
}

/// گریزِ شروع‌شده در `at` (بعد از `\`) — نویسهٔ جایگزین و طول کد منبع.
fn escape_at(fmt: &str, at: usize) -> Option<(char, usize)> {
    let rest = &fmt[at..];
    let mut it = rest.chars();
    let e = it.next()?;
    let simple = match e {
        'n' => Some('\n'),
        't' => Some('\t'),
        'r' => Some('\r'),
        '\\' => Some('\\'),
        'f' => Some('\u{000C}'),
        'v' => Some('\u{000B}'),
        'a' => Some('\u{0007}'),
        'b' => Some('\u{0008}'),
        _ => None,
    };
    if let Some(ch) = simple {
        return Some((ch, 1));
    }
    if e != 'x' {
        return None;
    }
    // \xHH یا \x{HH..}
    let hex_val = |h: &str| u32::from_str_radix(h, 16).ok().and_then(char::from_u32);
    if rest[1..].starts_with('{') {
        let close = rest[2..].find('}')?;
        return hex_val(&rest[2..2 + close]).map(|ch| (ch, close + 3));
    }
    let h: String = rest[1..]
        .chars()
        .take(2)
        .take_while(char::is_ascii_hexdigit)
        .collect();
    if h.is_empty() {
        return None;
    }
    hex_val(&h).map(|ch| (ch, 1 + h.len()))
}

fn parse_conv(rest: &str) -> Option<Conv<'_>> {
    let b = rest.as_bytes();
    let mut j = 0usize;
    while j < b.len() && matches!(b[j], b'-' | b'0' | b'+' | b' ' | b'#') {
        j += 1;
    }
    let flags = &rest[..j];
    let w0 = j;
    while j < b.len() && b[j].is_ascii_digit() {
        j += 1;
    }
    let width = rest[w0..j].parse::<usize>().ok();
    let mut prec = None;
    if j < b.len() && b[j] == b'.' {
        j += 1;
        let p0 = j;
        while j < b.len() && b[j].is_ascii_digit() {
            j += 1;
        }
        prec = Some(rest[p0..j].parse::<usize>().unwrap_or(0));
    }
    let ch = rest[j..].chars().next()?;
    Some(Conv {
        flags,
        width,
        prec,
        ch,
        len: j + ch.len_utf8(),
    })
}

fn format_atom(
    name: &str,
    cv: &Conv<'_>,
    atom: &Atom,
    line: u32,
    col: u32,
) -> Result<String, McError> {
    let num = || -> Result<f64, McError> {
        match atom {
            Atom::Num(v) => Ok(*v),
            Atom::Str(_) => Err(McError::new(
                ids::TYPE_ERROR,
                line,
                col,
                format!("{name}: '%{}' needs a numeric argument, got char.", cv.ch),
                format!("{name}: «%{}» آرگومان عددی می‌خواهد؛ char دریافت شد.", cv.ch),
            )),
        }
    };
    let signed = |s: String, v: f64| -> String {
        if s.starts_with('-') {
            s
        } else if cv.flags.contains('+') && v.is_sign_positive() {
            format!("+{s}")
        } else if cv.flags.contains(' ') && v.is_sign_positive() {
            format!(" {s}")
        } else {
            s
        }
    };
    // علامت (+/فاصله) قبل از پرکردن عرض اضافه می‌شود: `%+5.1f` → « +1.2»
    let finish = |s: String, v: f64| pad(&signed(s, v), cv.flags, cv.width, true);
    let piece = match cv.ch {
        'd' | 'i' => {
            let v = num()?;
            let r = matlab_round(v);
            finish(int_text(r), v)
        }
        'u' | 'x' | 'X' | 'o' => {
            let v = num()?;
            let u = matlab_round(v) as i64 as u64;
            let s = match cv.ch {
                'u' => format!("{u}"),
                'x' => format!("{u:x}"),
                'X' => format!("{u:X}"),
                _ => format!("{u:o}"),
            };
            pad(&s, cv.flags, cv.width, true)
        }
        'f' => {
            let v = num()?;
            finish(fixed_text(v, cv.prec.unwrap_or(6)), v)
        }
        'e' | 'E' => {
            let v = num()?;
            finish(exp_text(v, cv.prec.unwrap_or(6), cv.ch == 'E'), v)
        }
        'g' | 'G' => {
            let v = num()?;
            let mut s = gen_text(v, cv.prec, cv.flags.contains('#'));
            if cv.ch == 'G' {
                s = s.to_uppercase();
            }
            finish(s, v)
        }
        's' => {
            let s = match atom {
                Atom::Str(s) => s.clone(),
                // عدد با %s مثل num2str متلب چاپ می‌شود (۶ رقم معنادار)
                Atom::Num(v) => gen_text(*v, None, false),
            };
            pad(&s, cv.flags, cv.width, false)
        }
        'c' => {
            let s = match atom {
                Atom::Str(s) => s.chars().next().map(String::from).unwrap_or_default(),
                Atom::Num(v) => char::from_u32(*v as u32)
                    .map(String::from)
                    .unwrap_or_default(),
            };
            pad(&s, cv.flags, cv.width, false)
        }
        other => {
            return Err(McError::new(
                ids::UNSUPPORTED,
                line,
                col,
                format!(
                    "{name}: '%{other}' is not a valid conversion (supported: %d %i %u %f %e %E %g %G %s %c %x %X %o %%)."
                ),
                format!(
                    "{name}: «%{other}» تبدیل معتبر نیست (پشتیبانی‌شده: %d %i %u %f %e %E %g %G %s %c %x %X %o %%)."
                ),
            ));
        }
    };
    Ok(piece)
}

/// گرد کردن متلب برای تبدیل به عدد صحیح (نیم‌دور از صفر)؛ NaN/Inf دست‌نخورده.
fn matlab_round(v: f64) -> f64 {
    if v.is_finite() {
        v.round()
    } else {
        v
    }
}

/// NaN/Inf به سبک متلب (نه NaN/inf راست).
fn special_text(v: f64) -> String {
    if v.is_nan() {
        "NaN".to_owned()
    } else if v > 0.0 {
        "Inf".to_owned()
    } else {
        "-Inf".to_owned()
    }
}

fn int_text(r: f64) -> String {
    if r.is_nan() || r.is_infinite() {
        special_text(r)
    } else if r == 0. {
        "0".to_owned()
    } else if r.abs() < 1e15 {
        format!("{r:.0}")
    } else {
        // بزرگ‌تر از ۱e15: نمایش متلب با نقطهٔ اعشار (مثل sprintf('%d',1e16) → 1e+16)
        gen_text(r, None, false)
    }
}

fn fixed_text(v: f64, prec: usize) -> String {
    if v.is_finite() {
        format!("{v:.prec$}")
    } else {
        special_text(v)
    }
}

/// قالب `%e`: مانتیس با `prec` رقم اعشار و نمای دورقمی علامت‌دار (`1.000000e+00`).
fn exp_text(v: f64, prec: usize, upper: bool) -> String {
    if !v.is_finite() {
        return special_text(v);
    }
    let s = format!("{v:.prec$e}");
    let (mant, exp) = s.split_once('e').unwrap_or((s.as_str(), "0"));
    let (sign, digits) = match exp.strip_prefix('-') {
        Some(d) => ("-", d),
        None => ("+", exp),
    };
    format!("{mant}{}{sign}{digits:0>2}", if upper { 'E' } else { 'e' })
}

/// قالب `%g`: ارقام معنادار `prec` (پیش‌فرض ۶)؛ نمای ثابت در بازهٔ ۱e-۴..۱e(p)
/// وگرنه نماد علمی؛ صفرهای انتهایی حذف می‌شوند مگر با پرچم `#`.
fn gen_text(v: f64, prec: Option<usize>, alt: bool) -> String {
    if !v.is_finite() {
        return special_text(v);
    }
    let p = prec.unwrap_or(6).max(1);
    let x: i32 = {
        let e = exp_text(v, p - 1, false);
        match e.split_once('e') {
            Some((_, exp)) => exp.parse().unwrap_or(0),
            None => 0,
        }
    };
    let mut s = if (-4..p as i32).contains(&x) {
        fixed_text(v, (p as i32 - 1 - x).max(0) as usize)
    } else {
        exp_text(v, p - 1, false)
    };
    if !alt {
        // حذف صفرهای انتهایی فقط از بخش مانتیس (نه نمای علمی)
        let (mant, tail) = match s.split_once(['e', 'E']) {
            Some((m, t)) => (m.to_owned(), t.to_owned()),
            None => (s.clone(), String::new()),
        };
        let trimmed = match mant.find('.') {
            Some(_) => mant.trim_end_matches('0').trim_end_matches('.').to_owned(),
            None => mant,
        };
        s = if tail.is_empty() {
            trimmed
        } else {
            format!("{trimmed}e{tail}")
        };
    }
    s
}

/// پرکردن عرض — `-` چپ‌چین؛ `0` پرکردن با صفر (فقط عددی؛ بعد از علامت).
fn pad(s: &str, flags: &str, width: Option<usize>, numeric: bool) -> String {
    let Some(w) = width else {
        return s.to_owned();
    };
    let len = s.chars().count();
    if w <= len {
        return s.to_owned();
    }
    let fill = w - len;
    if flags.contains('-') {
        format!("{s}{}", " ".repeat(fill))
    } else if flags.contains('0') && numeric {
        match s.strip_prefix(['-', '+', ' ']) {
            Some(rest) if !rest.is_empty() => {
                format!("{}{}{rest}", &s[..1], "0".repeat(fill))
            }
            _ => format!("{}{s}", "0".repeat(fill)),
        }
    } else {
        format!("{}{s}", " ".repeat(fill))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mc_core::Matrix;

    fn d(x: f64) -> Value {
        Value::Double(Matrix::scalar(x))
    }
    fn c(s: &str) -> Value {
        Value::Char(s.to_owned())
    }

    #[test]
    fn disp_char_raw_and_matrix_via_value() {
        assert_eq!(
            disp_text(&[c("salam")], 0, 0, &DisplaySpec::default()).unwrap(),
            "salam\n"
        );
        // ماتریس از مسیر format_value — بدون نام و بدون کوتیشن
        let t = disp_text(&[d(2.0)], 0, 0, &DisplaySpec::default()).unwrap();
        assert_eq!(t, "     2\n");
    }

    #[test]
    fn disp_arg_count_is_honest_error() {
        assert!(disp_text(&[], 0, 0, &DisplaySpec::default()).is_err());
        assert!(disp_text(&[c("a"), c("b")], 0, 0, &DisplaySpec::default()).is_err());
    }

    /// اجرای قالب با آرگومان‌های داده‌شده.
    fn f(fmt: &str, rest: &[Value]) -> String {
        fprintf_text(
            &[c(fmt)]
                .iter()
                .chain(rest.iter())
                .cloned()
                .collect::<Vec<_>>(),
            0,
            0,
        )
        .unwrap()
    }

    #[test]
    fn fprintf_basic_table() {
        // جدول تست قالب‌ها (ROADMAP 2.4 — آیتم ۸)
        assert_eq!(f("%d\n", &[d(42.0)]), "42\n");
        assert_eq!(f("x = %d\n", &[d(-7.0)]), "x = -7\n");
        assert_eq!(f("%f\n", &[d(1.5)]), "1.500000\n");
        assert_eq!(f("%.2f\n", &[d(1.005)]), "1.00\n");
        assert_eq!(f("%8.3f|\n", &[d(12.3456)]), "  12.346|\n");
        assert_eq!(f("%-6d|\n", &[d(42.0)]), "42    |\n");
        assert_eq!(f("%05d|\n", &[d(42.0)]), "00042|\n");
        assert_eq!(f("%s!\n", &[c("salam")]), "salam!\n");
        assert_eq!(f("100%%\n", &[]), "100%\n");
        assert_eq!(f("a\tb\n", &[]), "a\tb\n");
        // %d روی اعشار گرد می‌کند (رفتار متلب)
        assert_eq!(f("%d\n", &[d(2.7)]), "3\n");
        // آرگومان برداری: عنصر‌ها به ترتیب ستونی مصرف و قالب می‌چرخد
        assert_eq!(f("%d ", &[row2(1.0, 2.0)]), "1 2 ");
        assert_eq!(f("%d ", &[col2(1.0, 2.0)]), "1 2 ");
        assert_eq!(f("%d\n", &[d(1.0), d(2.0)]), "1\n2\n");
        // اتم کمتر از تبدیل‌ها: متن ثابت تا تبدیلِ بی‌آرگومان چاپ و همان‌جا قطع می‌شود
        assert_eq!(f("%d %d", &[d(1.0)]), "1 ");
        // NaN/Inf به سبک متلب
        assert_eq!(f("%d %f\n", &[d(f64::NAN), d(f64::INFINITY)]), "NaN Inf\n");
    }

    fn row2(a: f64, b: f64) -> Value {
        Value::Double(Matrix::from_columns(1, 2, vec![a, b]))
    }

    fn col2(a: f64, b: f64) -> Value {
        Value::Double(Matrix::from_columns(2, 1, vec![a, b]))
    }

    #[test]
    fn fprintf_scientific_and_general() {
        // %e مثل C: مانتیس ۶ اعشار + نمای دورقمی علامت‌دار
        assert_eq!(f("%e\n", &[d(12345.678)]), "1.234568e+04\n");
        assert_eq!(f("%.2E\n", &[d(0.000123)]), "1.23E-04\n");
        assert_eq!(f("%e\n", &[d(0.0)]), "0.000000e+00\n");
        assert_eq!(f("%e\n", &[d(-6.5)]), "-6.500000e+00\n");
        // %g: ۶ رقم معنادار؛ ثابت در بازهٔ ۱e-4..1e6 وگرنه علمی؛ صفرهای انتهایی حذف
        assert_eq!(f("%g", &[d(0.0001)]), "0.0001");
        assert_eq!(f("%g", &[d(0.00001)]), "1e-05");
        assert_eq!(f("%g", &[d(-0.0002)]), "-0.0002");
        assert_eq!(f("%g", &[d(1234567.0)]), "1.23457e+06");
        assert_eq!(f("%g", &[d(12.5)]), "12.5");
        assert_eq!(f("%g", &[d(100000.0)]), "100000");
        assert_eq!(f("%g", &[d(1000000.0)]), "1e+06");
        assert_eq!(f("%g", &[d(std::f64::consts::PI)]), "3.14159");
        assert_eq!(f("%.10g", &[d(std::f64::consts::PI)]), "3.141592654");
        assert_eq!(f("%.3g", &[d(0.001234)]), "0.00123");
        // %s با عدد = num2str-مانند؛ %c = اولین نویسه / کد کاراکتر
        assert_eq!(f("%s %s", &[d(42.0), d(1e-5)]), "42 1e-05");
        assert_eq!(f("[%c][%c]", &[c("abc"), d(65.0)]), "[a][A]");
        // %x/%X/%o/%u
        assert_eq!(
            f("%x %X %o %u", &[d(255.0), d(255.0), d(8.0), d(7.0)]),
            "ff FF 10 7"
        );
    }

    #[test]
    fn fprintf_flags_and_escapes() {
        // پرچم + و فاصله و صفرِ بعد از علامت
        assert_eq!(f("%+5.1f|%+d|\n", &[d(1.25), d(3.0)]), " +1.2|+3|\n");
        assert_eq!(f("%05.1f|\n", &[d(1.5)]), "001.5|\n");
        assert_eq!(f("%05.1f|\n", &[d(-1.5)]), "-01.5|\n");
        assert_eq!(f("% d|", &[d(3.0)]), " 3|");
        // گریزهای hex متلب: \xHH و \x{HH}
        assert_eq!(f("a\\x41b\\x{42}c|", &[]), "aAbBc|");
        // پرچم # در %g: صفرهای انتهایی حفظ می‌شوند
        assert_eq!(f("%#.3g", &[d(1.5)]), "1.50");
    }

    #[test]
    fn fprintf_unsupported_is_honest_error() {
        // تبدیل ناشناخته و قالب ناقص
        assert!(fprintf_text(&[c("%q\n"), d(1.0)], 0, 0).is_err());
        assert!(fprintf_text(&[c("%d\n%"), d(1.0)], 0, 0).is_err());
        // تبدیل عددی با رشته
        assert!(fprintf_text(&[c("%f\n"), c("a")], 0, 0).is_err());
        // آرگومان دادهٔ غیر عددی/رشته‌ای (cell)
        assert!(fprintf_text(&[c("%s\n"), Value::List(vec![])], 0, 0).is_err());
        // قالب غیر رشته‌ای / بدون آرگومان
        assert!(fprintf_text(&[d(1.0)], 0, 0).is_err());
        assert!(fprintf_text(&[], 0, 0).is_err());
    }
}
