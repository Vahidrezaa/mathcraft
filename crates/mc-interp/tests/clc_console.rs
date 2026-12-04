//! `clc` — پاک‌کردن کنسول (تسک ۶۰).
//!
//! سطح تست = دنبالهٔ `EvalOutcome.outputs` با `kind`: نشانگر `clc` در جای
//! دقیق خودش بین متن‌ها می‌نشیند (خروجی‌های پیش از آن پاک می‌شوند، بعد از آن
//! می‌مانند) — میزبان (mc-ffi → UI) بر همین ترتیب تصمیم می‌گیرد.

use mc_interp::{eval_program, Environment, OutputKind, StmtOutput};
use mc_parser::parse;

fn run(env: &mut Environment, src: &str) -> mc_interp::EvalOutcome {
    match parse(src) {
        Ok(p) => eval_program(&p, env),
        Err(e) => mc_interp::EvalOutcome {
            error: Some(e),
            ..Default::default()
        },
    }
}

fn text(t: &str) -> StmtOutput {
    StmtOutput {
        text: t.to_owned(),
        kind: OutputKind::Text,
    }
}

fn clear() -> StmtOutput {
    StmtOutput {
        text: String::new(),
        kind: OutputKind::ClearConsole,
    }
}

#[test]
fn clc_sits_between_outputs_in_order() {
    let mut env = Environment::new();
    let out = run(&mut env, "disp('before'); clc; disp('after')");
    assert!(out.error.is_none(), "unexpected error: {:?}", out.error);
    assert_eq!(
        out.outputs,
        vec![text("before\n"), clear(), text("after\n")]
    );
}

#[test]
fn clc_has_no_echo_and_no_ans() {
    let mut env = Environment::new();
    let out = run(&mut env, "clc");
    assert!(out.error.is_none(), "unexpected error: {:?}", out.error);
    assert_eq!(out.outputs, vec![clear()]);
    assert!(env.get("ans").is_none(), "clc must not create ans");
}

#[test]
fn clc_call_form_matches_bare_form() {
    let mut env = Environment::new();
    let out = run(&mut env, "clc(); disp(2)");
    assert!(out.error.is_none(), "unexpected error: {:?}", out.error);
    assert_eq!(out.outputs, vec![clear(), text("     2\n")]);
}

#[test]
fn clc_inside_a_block_and_loop_flows_out() {
    let mut env = Environment::new();
    let out = run(
        &mut env,
        "disp(1); if true, clc; end; for k = 1:2, disp(k); clc; end",
    );
    assert!(out.error.is_none(), "unexpected error: {:?}", out.error);
    assert_eq!(
        out.outputs,
        vec![
            text("     1\n"),
            clear(),
            text("     1\n"),
            clear(),
            text("     2\n"),
            clear()
        ]
    );
}

#[test]
fn clc_with_arguments_is_an_error() {
    let mut env = Environment::new();
    let out = run(&mut env, "clc(1)");
    let err = out.error.expect("expected error");
    assert!(err.message_en.contains("clc"), "{}", err.message_en);
    assert!(out.outputs.is_empty());
}

#[test]
fn user_variable_named_clc_overrides_the_command() {
    let mut env = Environment::new();
    let out = run(&mut env, "clc = 7; clc");
    assert!(out.error.is_none(), "unexpected error: {:?}", out.error);
    assert_eq!(out.outputs, vec![text("clc =\n     7\n")]);
}

#[test]
fn outputs_after_an_error_before_clc_are_kept() {
    // متلب: خروجی‌های قبل از خطا می‌مانند؛ clcِ بعد از خطا هرگز اجرا نمی‌شود.
    let mut env = Environment::new();
    let out = run(&mut env, "disp('kept'); undefined_fn_xyz(); clc");
    assert!(out.error.is_some(), "expected error");
    assert_eq!(out.outputs, vec![text("kept\n")]);
}

#[test]
fn clc_inside_a_run_script_keeps_its_place() {
    let mut env = Environment::new();
    let report =
        mc_interp::register_source(&mut env, "withclc", "disp('inner'); clc; disp('tail')")
            .expect("register");
    assert!(report.script_registered);
    let out = run(&mut env, "disp('outer'); run withclc; disp('end')");
    assert!(out.error.is_none(), "unexpected error: {:?}", out.error);
    assert_eq!(
        out.outputs,
        vec![
            text("outer\n"),
            text("inner\n"),
            clear(),
            text("tail\n"),
            text("end\n")
        ]
    );
}
