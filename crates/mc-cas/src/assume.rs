//! گام 4.4/CAS-3 فاز ۵ — `assume`: زیرمجموعهٔ مستند سند ۰۳ جدول زبان
//! «real/positive» + `'clear'` (سند ۰۵ §۳ و §۱۲).
//!
//! **اصل صداقت (سند ۰۵ §۱۲):** قاعدهٔ نیم‌دامنه — قاعده‌ای که روی بخشی از
//! دامنه غلط است (مثل `sqrt(x²)=x`) **بدون فرض هرگز** اعمال نمی‌شود؛ با
//! فرضِ مناسب دقیقاً و فقط روی همان دامنه اعمال می‌شود. هر قاعده در
//! کامنتش اثبات دامنه‌اش را دارد.
//!
//! **حالت نگه‌داری:** فرض‌ها نشست‌محورند (فیلد `assumptions` در
//! `Environment` مفسر — مثل `format` جلسه‌محور و در snapshot
//! workspace نمی‌آید) و در این فاز فقط مسیر `simplify` آن‌ها را مصرف
//! می‌کند (diff/int/expand unaffected — مستند COMPATIBILITY). هستهٔ
//! mc-cas **خالص** است: `apply_assumptions(e, &Assum)` پارامتری و بدون
//! حالت سراسری.
//!
//! **زیرمجموعهٔ ورودی:** فقط فرم دومتلبی `assume(x, 'positive' | 'real' |
//! 'clear')` روی *نمادِ برهنه* (شکل معادله‌ای `assume(x>0)` متلب خارج از
//! v1 — مستند). `assumptions()` فهرست فعلی را Char می‌دهد (انحراف مستند:
//! متلب sym می‌دهد).

use num_traits::Zero;
use std::collections::BTreeMap;

use crate::sym::Sym;

/// نوع فرض — فقط همین دو دامنه در v1.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// نماد حقیقی (−∞, +∞).
    Real,
    /// نماد اکیداً مثبت (0, +∞).
    Positive,
}

impl Kind {
    /// برچسب متنی برای `assumptions()` و خطاها — همان رشتهٔ متلب.
    pub fn label(self) -> &'static str {
        match self {
            Kind::Real => "real",
            Kind::Positive => "positive",
        }
    }

    /// تجزیهٔ رشتهٔ متلب — فقط همین سه مقدار (با 'clear' در لایهٔ مفسر).
    pub fn parse(s: &str) -> Option<Kind> {
        match s {
            "real" => Some(Kind::Real),
            "positive" => Some(Kind::Positive),
            _ => None,
        }
    }
}

/// جدول فرض‌های نشست: نام نماد → دامنه.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Assum {
    map: BTreeMap<String, Kind>,
}

impl Assum {
    pub fn set(&mut self, name: &str, k: Kind) {
        self.map.insert(name.to_string(), k);
    }

    pub fn clear(&mut self, name: &str) {
        self.map.remove(name);
    }

    pub fn kind(&self, name: &str) -> Option<Kind> {
        self.map.get(name).copied()
    }

    /// فهرست مرتب (نام، دامنه) برای `assumptions()`.
    pub fn list(&self) -> Vec<(String, Kind)> {
        self.map.iter().map(|(k, v)| (k.clone(), *v)).collect()
    }

    pub fn is_empty(&self) -> bool {
        self.map.is_empty()
    }
}

/// عبور گیت‌شدهٔ نیم‌دامنه روی درخت کانونی — بازسازی bottom-up.
/// هر قاعده با اثبات دامنه‌اش:
///
/// * `abs(x) → x` برای x > 0 — بدیهی.
/// * `sqrt(x^n) → x^(n/2)` برای x > 0 و n زوج — x^n > 0 و توان دقیق.
/// * `(sqrt(x))^n → x^(n/2)` برای x > 0 و n زوج — sqrt(x) > 0 و توان صحیح.
/// * `exp(log(x)) → x` برای x > 0 — log روی ℝ⁺ وارون‌پذیر و exp وارونش.
/// * `abs(x^n) → x^n` برای x حقیقی و n زوج — x^n = (−x)^n ≥ 0.
/// * `log(exp(x)) → x` برای x حقیقی — exp روی ℝ وارون‌پذیر و log وارونش.
/// * `abs(sqrt(x)) → sqrt(x)` برای x > 0 — sqrt(x) > 0.
pub fn apply_assumptions(e: &Sym, a: &Assum) -> Sym {
    // ۱) بازسازی بازگشتی فرزندان (bottom-up)
    let rebuilt: Sym = match e {
        Sym::Add(v) => {
            let mut acc = apply_assumptions(&v[0], a);
            for t in &v[1..] {
                acc = Sym::plus(acc, apply_assumptions(t, a));
            }
            acc
        }
        Sym::Mul(v) => {
            let mut acc = apply_assumptions(&v[0], a);
            for t in &v[1..] {
                acc = Sym::times(acc, apply_assumptions(t, a));
            }
            acc
        }
        Sym::Pow(b, ex) => match Sym::pow(apply_assumptions(b, a), apply_assumptions(ex, a)) {
            Ok(p) => p,
            Err(_) => e.clone(), // گرهٔ نامعین را دست‌نخورده نگه می‌داریم
        },
        Sym::Fn(name, args) if name.as_ref() == "diff" => {
            // گرهٔ کانونی مشتق — دست‌نخورده (simplify جدا مدیریت می‌کند)
            e.clone()
        }
        Sym::Fn(name, args) => {
            let new_args: Vec<Sym> = args.iter().map(|x| apply_assumptions(x, a)).collect();
            Sym::Fn(name.clone(), new_args)
        }
        _ => e.clone(),
    };

    // ۲) قواعد گیت‌شده روی گرهٔ بازسازی‌شده
    rewrite_node(&rebuilt, a)
}

/// قواعد نیم‌دامنه روی یک گره (بعد از بازسازی فرزندان).
fn rewrite_node(e: &Sym, a: &Assum) -> Sym {
    match e {
        // abs(x) → x  (x > 0)
        Sym::Fn(name, args) if name.as_ref() == "abs" && args.len() == 1 => {
            if let Sym::Symbol(s) = &args[0] {
                if a.kind(s) == Some(Kind::Positive) {
                    return args[0].clone();
                }
            }
            // abs(sqrt(x)) → sqrt(x)  (x > 0)
            if let Sym::Fn(f2, a2) = &args[0] {
                if f2.as_ref() == "sqrt" && a2.len() == 1 {
                    if let Sym::Symbol(s) = &a2[0] {
                        if a.kind(s) == Some(Kind::Positive) {
                            return args[0].clone();
                        }
                    }
                }
            }
            // abs(x^n) → x^n  (x حقیقی، n زوج)
            if let Sym::Pow(b, ex) = &args[0] {
                if let (Sym::Symbol(s), Sym::Integer(n)) = (&**b, &**ex) {
                    if a.kind(s) == Some(Kind::Real) && !n.bit(0) && !n.is_zero() {
                        return args[0].clone();
                    }
                }
            }
            e.clone()
        }
        // sqrt(x^n) → x^(n/2)  (x > 0، n زوج)
        Sym::Fn(name, args) if name.as_ref() == "sqrt" && args.len() == 1 => {
            if let Sym::Pow(b, ex) = &args[0] {
                if let (Sym::Symbol(s), Sym::Integer(n)) = (&**b, &**ex) {
                    if a.kind(s) == Some(Kind::Positive) && !n.bit(0) && !n.is_zero() {
                        let half = n / 2;
                        return match Sym::pow((**b).clone(), Sym::Integer(half)) {
                            Ok(p) => p,
                            Err(_) => e.clone(),
                        };
                    }
                }
            }
            e.clone()
        }
        // (sqrt(x))^n → x^(n/2)  (x > 0، n زوج)
        // |x|^n → x^n  (x حقیقی، n زوج — |x|^n = (±x)^n = x^n)
        Sym::Pow(b, ex) => {
            if let (Sym::Fn(f3, a3), Sym::Integer(n2)) = (&**b, &**ex) {
                if f3.as_ref() == "abs" && a3.len() == 1 && !n2.is_zero() && !n2.bit(0) {
                    if let Sym::Symbol(s2) = &a3[0] {
                        if a.kind(s2) == Some(Kind::Real) {
                            return match Sym::pow(a3[0].clone(), Sym::Integer(n2.clone())) {
                                Ok(p) => p,
                                Err(_) => e.clone(),
                            };
                        }
                    }
                }
            }
            if let (Sym::Fn(f2, a2), Sym::Integer(n)) = (&**b, &**ex) {
                if f2.as_ref() == "sqrt" && a2.len() == 1 {
                    if let Sym::Symbol(s) = &a2[0] {
                        if a.kind(s) == Some(Kind::Positive) && !n.bit(0) && !n.is_zero() {
                            let half = n / 2;
                            // پایهٔ داخلی sqrt — نه خود sqrt (x^(n/2))
                            return match Sym::pow(a2[0].clone(), Sym::Integer(half)) {
                                Ok(p) => p,
                                Err(_) => e.clone(),
                            };
                        }
                    }
                }
            }
            e.clone()
        }
        Sym::Fn(name, args)
            if name.as_ref() == "exp"
                && args.len() == 1
                && matches!(&args[0], Sym::Fn(f2, _) if f2.as_ref() == "log") =>
        {
            if let Sym::Fn(_, a2) = &args[0] {
                if let Sym::Symbol(s) = &a2[0] {
                    if a.kind(s) == Some(Kind::Positive) {
                        return a2[0].clone();
                    }
                }
            }
            e.clone()
        }
        Sym::Fn(name, args)
            if name.as_ref() == "log"
                && args.len() == 1
                && matches!(&args[0], Sym::Fn(f2, _) if f2.as_ref() == "exp") =>
        {
            if let Sym::Fn(_, a2) = &args[0] {
                if let Sym::Symbol(s) = &a2[0] {
                    if a.kind(s) == Some(Kind::Real) {
                        return a2[0].clone();
                    }
                }
            }
            e.clone()
        }
        _ => e.clone(),
    }
}

/// اعتبارسنجی ورودی `assume` در لایهٔ مفسر: نماد برهنه.
pub fn is_bare_symbol(e: &Sym) -> bool {
    matches!(e, Sym::Symbol(_))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testkit::{add, int, neg, sym, times};

    fn disp(e: &Sym) -> String {
        crate::sym_display(e)
    }

    fn x() -> Sym {
        sym("x")
    }

    fn pos() -> Assum {
        let mut a = Assum::default();
        a.set("x", Kind::Positive);
        a
    }

    fn real() -> Assum {
        let mut a = Assum::default();
        a.set("x", Kind::Real);
        a
    }

    fn sqrt_of(e: Sym) -> Sym {
        Sym::fn_of("sqrt", vec![e]).expect("sqrt")
    }

    fn fn2(name: &str, e: Sym) -> Sym {
        Sym::fn_of(name, vec![e]).expect(name)
    }

    #[test]
    fn positive_guards() {
        // بدون فرض: sqrt(x^2) دست‌نخورده (اصل ۵ — هرگز بدون گارد)
        let e = sqrt_of(Sym::pow(x(), Sym::int(2)).expect("pow"));
        assert_eq!(disp(&apply_assumptions(&e, &Assum::default())), "sqrt(x^2)");
        // با فرض positive: sqrt(x^2) → x
        assert_eq!(disp(&apply_assumptions(&e, &pos())), "x");
        // sqrt(x^4) → x^2
        let e4 = sqrt_of(Sym::pow(x(), Sym::int(4)).expect("pow"));
        assert_eq!(disp(&apply_assumptions(&e4, &pos())), "x^2");
        // (sqrt(x))^2 → x
        let e5 = Sym::pow(sqrt_of(x()), Sym::int(2)).expect("pow");
        assert_eq!(disp(&apply_assumptions(&e5, &pos())), "x");
        // exp(log(x)) → x
        let e6 = fn2("exp", fn2("log", x()));
        assert_eq!(disp(&apply_assumptions(&e6, &pos())), "x");
        // abs(x) → x و abs(sqrt(x)) → sqrt(x)
        let e7 = fn2("abs", x());
        assert_eq!(disp(&apply_assumptions(&e7, &pos())), "x");
        let e8 = fn2("abs", sqrt_of(x()));
        assert_eq!(disp(&apply_assumptions(&e8, &pos())), "sqrt(x)");
        // قاعده روی نماد بدون فرض اجرا نمی‌شود
        let mut other = Assum::default();
        other.set("y", Kind::Positive);
        assert_eq!(disp(&apply_assumptions(&e, &other)), "sqrt(x^2)");
    }

    #[test]
    fn real_guards() {
        // abs(x^2) → x^2 (x حقیقی)
        let e = fn2("abs", Sym::pow(x(), Sym::int(2)).expect("pow"));
        assert_eq!(disp(&apply_assumptions(&e, &real())), "x^2");
        // بدون فرض: دست‌نخورده
        assert_eq!(disp(&apply_assumptions(&e, &Assum::default())), "abs(x^2)");
        // abs(x^3) با n فرد → دست‌نخورده (|x^3| ≠ x^3 روی ℝ)
        let e3 = fn2("abs", Sym::pow(x(), Sym::int(3)).expect("pow"));
        assert_eq!(disp(&apply_assumptions(&e3, &real())), "abs(x^3)");
        // log(exp(x)) → x (x حقیقی)
        let e4 = fn2("log", fn2("exp", x()));
        assert_eq!(disp(&apply_assumptions(&e4, &real())), "x");
        // با positive فقط — قاعدهٔ log(exp) را Real گیت کرده‌ایم؛
        // گیت سخت‌گیرانه‌تر = صادقانه‌تر
        assert_eq!(disp(&apply_assumptions(&e4, &pos())), "log(exp(x))");
    }

    #[test]
    fn structural_recursion() {
        // داخل جمع هم بازسازی می‌شود: sqrt(x^2) + 1 → x + 1
        let e = add(&[sqrt_of(Sym::pow(x(), Sym::int(2)).expect("pow")), int(1)]);
        assert_eq!(disp(&apply_assumptions(&e, &pos())), "x + 1");
        // داخل ضرب: 2*sqrt(x^2) → 2*x
        let e2 = times(&[int(2), sqrt_of(Sym::pow(x(), Sym::int(2)).expect("pow"))]);
        assert_eq!(disp(&apply_assumptions(&e2, &pos())), "2*x");
        // negate: -sqrt(x^2) → -x
        let e3 = neg(&sqrt_of(Sym::pow(x(), Sym::int(2)).expect("pow")));
        assert_eq!(disp(&apply_assumptions(&e3, &pos())), "-x");
    }

    #[test]
    fn kind_parse_and_list() {
        assert_eq!(Kind::parse("positive"), Some(Kind::Positive));
        assert_eq!(Kind::parse("real"), Some(Kind::Real));
        assert_eq!(Kind::parse("bogus"), None);
        let mut a = Assum::default();
        a.set("x", Kind::Positive);
        a.set("y", Kind::Real);
        let l = a.list();
        assert_eq!(l[0].0, "x");
        assert_eq!(l[0].1.label(), "positive");
        a.clear("x");
        assert!(a.kind("x").is_none());
        assert_eq!(a.kind("y"), Some(Kind::Real));
    }
}
