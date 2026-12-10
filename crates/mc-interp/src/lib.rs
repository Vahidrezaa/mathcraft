//! mc-interp — ارزیاب AST با سمانتیک MATLAB (سند ۰۳ بخش‌های ۵ و ۱۱).
//!
//! محدوده P0: محاسبات اسکالری `+ - * / ^`، بروز‌کست اسکالر↔ماتریس برای
//! `+ -`، جمع/تفریق هم‌شکل، `ans`، انتساب، نمایش `format short`.
//! اپراتورهای ماتریسی کامل (`*` ماتریسی، `\`، `.^`…) با dispatch درست در P1
//! به mc-num می‌روند (سند ۰۴ بخش ۳) — اینجا خطای صریح «بعدی» می‌گیرند.

#![cfg_attr(
    not(test),
    warn(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::todo,
        clippy::unimplemented
    )
)]

pub mod complex_ops;
pub mod env;
pub mod eval;
pub mod format;
pub mod io_builtins;
pub mod plot_builtins;
pub mod registry;
pub mod registry_mo;
pub mod registry_p2;
pub mod registry_p4a_num;
pub mod registry_t60_num;
pub mod registry_t60_stats;
pub mod registry_t60_util;
pub mod source;
pub mod stdio;
pub mod sym_ops;
pub mod sym_t60;

pub use env::Environment;
pub use eval::{
    eval_program, eval_program_lenient, EvalOutcome, LenientOutcome, OutputKind, StmtOutput,
};
pub use format::{format_short, format_value, DisplaySpec, NumFormat};
pub use source::{register_source, SourceReport};
