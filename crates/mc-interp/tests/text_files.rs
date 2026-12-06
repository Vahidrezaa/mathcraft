//! تست‌های توابع فایل متنی task61 — readtext/writetext/appendtext.
//!
//! رفتارهایی که اینجا قفل می‌شود:
//! - همه‌ی I/O از فاساد sandbox شده mc-fs می‌گذرد (سند ۰۲ §۶)
//! - مسیر نسبی نسبت به «ریشه کاربر» resolve می‌شود، نه cwd فرآیند
//! - بدون ریشه ست‌شده = خطای E7001 صریح (fail-closed)، نه رفتار سیستمی خام
//! - writetext/appendtext عدد موفقیت 1 برمی‌گردانند (سمانتیک fwrite متلب)
//! - محتوای چار حافظ کاربر با UTF-8 پشت‌به‌پشت round-trip می‌شود

use std::sync::{Mutex, OnceLock};

use mc_core::Value;
use mc_interp::{eval_program, Environment};
use mc_parser::parse;

/// ریشه mc-fs سراسری است (OnceLock) — تست‌ها پشت قفل مشترک، سریالی.
fn session_lock() -> std::sync::MutexGuard<'static, ()> {
    static LOCK: OnceLock<Mutex<()>> = OnceLock::new();
    LOCK.get_or_init(|| Mutex::new(()))
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

fn run(env: &mut Environment, src: &str) -> mc_interp::EvalOutcome {
    match parse(src) {
        Ok(p) => eval_program(&p, env),
        Err(e) => mc_interp::EvalOutcome {
            error: Some(e),
            ..Default::default()
        },
    }
}

fn ok(env: &mut Environment, src: &str) -> mc_interp::EvalOutcome {
    let out = run(env, src);
    assert!(
        out.error.is_none(),
        "expected success for `{src}`, got {:?}",
        out.error.unwrap()
    );
    out
}

fn string_of(env: &Environment, name: &str) -> String {
    match env.get(name) {
        Some(Value::Char(s)) => s.clone(),
        other => panic!("expected char '{name}', got {other:?}"),
    }
}

#[test]
fn text_file_roundtrip_and_errors() {
    let _session = session_lock();

    // ۱) بدون ریشه = fail-closed با کد E7001 (نه خطای سیستمی مبهم)
    let mut env = Environment::new();
    let out = run(&mut env, "readtext('x.txt')");
    let err = out.error.expect("error expected");
    assert!(err.id.contains("E7001"), "got id {}", err.id);

    // ۲) با ریشه: نوشتن، خواندن، الحاق — round-trip متن فارسی/متلب
    let base = std::env::temp_dir().join("mc-interp-fs-text");
    let _ = std::fs::remove_dir_all(&base);
    let root = format!("{}", base.to_string_lossy());
    mc_fs::init_user_root(root.clone()).expect("init");

    ok(&mut env, "writetext('proj/notes.txt', '% اولین خط')");
    ok(&mut env, "appendtext('proj/notes.txt', ' // ادامه')");
    ok(&mut env, "txt = readtext('proj/notes.txt')");
    let content = string_of(&env, "txt");
    assert_eq!(content, "% اولین خط // ادامه");

    // ۳) مسیر خارج از ریشه = خطای sandbox با E7001
    let out = run(&mut env, "readtext('/etc/passwd')");
    let err = out.error.expect("error expected");
    assert!(err.id.contains("E7001"), "got id {}", err.id);

    // ۴) فایل نبود = E7002 (نه null/تهی — صادقانه خطا)
    let out = run(&mut env, "readtext('nope.m')");
    let err = out.error.expect("error expected");
    assert!(err.id.contains("E7002"), "got id {}", err.id);

    // ۵) مقدار برگشتی writetext/appendtext = 1 (سمانتیک fwrite)
    let out = ok(&mut env, "n = writetext('proj/b.txt', 'b')");
    assert!(out.error.is_none());
    match env.get("n") {
        Some(Value::Double(m)) => assert_eq!(m.get(0, 0), 1.0),
        other => panic!("expected numeric 1, got {other:?}"),
    }

    // ۶) آرگومان غیر متن = خطای آموزشی واضح
    let out = run(&mut env, "writetext('proj/c.txt', 42)");
    assert!(out.error.is_some());

    // ۷) دیده‌شدن در which/did-you-mean (رجیستری کامل است)
    assert!(mc_interp::registry::contains("readtext"));
    assert!(mc_interp::registry::contains("writetext"));
    assert!(mc_interp::registry::contains("appendtext"));
}
