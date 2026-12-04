// ابزار پوشش سناریوها (تسک ۶۰): اجرای «بردبار» سناریوهای دانشجویی روی موتور
// واقعی — هر گزارهٔ سطح‌بالا جدا اجرا می‌شود و خطاها ثبت می‌شوند؛ نتیجه JSON
// برای ماتریس پوشش (scripts/t60_coverage.py).
//
// cargo run -q -p mc-ffi --example scenario_probe -- out.json \
//     [--data rainfall.csv] [--helper drag_ode.m] name=/path/script.m ...
//
// `--data` فایل را در VFS همین نخ ثبت می‌کند (readmatrix/load) و `--helper`
// یک فایل تابع .m را با نام پایه‌اش در مخزن نشست هر سناریو ثبت می‌کند.
use mc_interp::{eval_program_lenient, Environment, LenientOutcome, OutputKind};
use mc_parser::parse;
use std::cell::RefCell;
use std::panic::AssertUnwindSafe;

thread_local! {
    static PANIC_MSG: RefCell<Option<String>> = const { RefCell::new(None) };
}

fn json_str(s: &str) -> String {
    let mut out = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

struct Scenario {
    name: String,
    path: String,
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let out_path = args
        .first()
        .expect("usage: scenario_probe <out.json> [--data f] [--helper f.m] name=script.m ...")
        .clone();
    let mut data_files = Vec::new();
    let mut helpers = Vec::new();
    let mut inputs: Vec<f64> = Vec::new();
    let mut scenarios = Vec::new();
    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--data" => {
                i += 1;
                data_files.push(args[i].clone());
            }
            "--helper" => {
                i += 1;
                helpers.push(args[i].clone());
            }
            "--inputs" => {
                i += 1;
                // صف ورودی interactive: «۲۴۰,۳۰۰» → MC_INPUTS ستونی (تسک ۶۰)
                inputs.extend(
                    args[i]
                        .split(',')
                        .filter(|s| !s.trim().is_empty())
                        .map(|s| s.trim().parse::<f64>().unwrap_or(f64::NAN)),
                );
            }
            a => {
                let (name, path) = a.split_once('=').expect("scenario must be name=path");
                scenarios.push(Scenario {
                    name: name.to_owned(),
                    path: path.to_owned(),
                });
            }
        }
        i += 1;
    }

    // پیام پنیک ثبت شود ولی روی stderr چاپ نشود
    std::panic::set_hook(Box::new(|info| {
        let msg = if let Some(s) = info.payload().downcast_ref::<&str>() {
            (*s).to_owned()
        } else if let Some(s) = info.payload().downcast_ref::<String>() {
            s.clone()
        } else {
            "unknown panic".to_owned()
        };
        PANIC_MSG.with(|m| *m.borrow_mut() = Some(msg));
    }));

    let helper_sources: Vec<(String, String)> = helpers
        .iter()
        .map(|p| {
            let stem = std::path::Path::new(p)
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("helper")
                .to_owned();
            let source = std::fs::read_to_string(p).unwrap_or_else(|e| panic!("{p}: {e}"));
            // فایل تابع باید خودش تجزیه شود؛ خطا همین‌جا آشکار شود
            mc_parser::parse(&source).unwrap_or_else(|e| panic!("{p}: parse error {e:?}"));
            (stem, source)
        })
        .collect();

    let mut results = Vec::new();
    for sc in &scenarios {
        let src = std::fs::read_to_string(&sc.path).unwrap_or_else(|e| panic!("{}: {e}", sc.path));
        let program = match parse(&src) {
            Ok(p) => p,
            Err(e) => {
                // خطای تجزیهٔ کل فایل = شکاف سطح نحو؛ ثبت و رد شدن
                eprintln!("{:34} PARSE ERROR {:?}", sc.name, e);
                results.push(format!(
                    "{{\"name\":{},\"file\":{},\"statements\":0,\"parse_error\":{},\"panics\":[],\"outputs\":[],\"errors\":[],\"plots\":0,\"files_written\":[]}}",
                    json_str(&sc.name),
                    json_str(&sc.path),
                    json_str(&format!("{e:?}"))
                ));
                continue;
            }
        };
        mc_io::vfs::clear_all();
        for d in &data_files {
            let name = std::path::Path::new(d)
                .file_name()
                .and_then(|s| s.to_str())
                .unwrap_or(d);
            let bytes = std::fs::read(d).unwrap_or_else(|e| panic!("{d}: {e}"));
            mc_io::vfs::register(name, bytes);
        }
        let mut env = Environment::new();
        if !inputs.is_empty() {
            // صف پاسخ‌های input() — سناریوی s07 (تسک ۶۰)
            let n = inputs.len();
            env.set(
                "MC_INPUTS",
                mc_core::Value::Double(mc_core::Matrix::from_columns(n, 1, inputs.clone())),
            );
        }
        for (stem, source) in &helper_sources {
            mc_interp::register_source(&mut env, stem, source)
                .unwrap_or_else(|e| panic!("helper {stem}: {e:?}"));
        }
        let mut out = LenientOutcome::default();
        PANIC_MSG.with(|m| *m.borrow_mut() = None);
        let panicked = std::panic::catch_unwind(AssertUnwindSafe(|| {
            eval_program_lenient(&program, &mut env, &mut out);
        }))
        .is_err();
        let panic_msg = PANIC_MSG.with(|m| m.borrow().clone());
        let files_written: Vec<String> = mc_io::vfs::take_outputs()
            .into_iter()
            .map(|(n, _)| n)
            .collect();

        let outputs: Vec<String> = out
            .outputs
            .iter()
            .filter(|o| o.kind == OutputKind::Text)
            .map(|o| json_str(&o.text))
            .collect();
        let errors: Vec<String> = out
            .errors
            .iter()
            .map(|e| {
                format!(
                    "{{\"line\":{},\"col\":{},\"id\":{},\"message\":{}}}",
                    e.line,
                    e.col,
                    json_str(&e.id),
                    json_str(&e.message_en)
                )
            })
            .collect();
        let panics: Vec<String> = panic_msg.iter().map(|m| json_str(m)).collect();
        println!(
            "{:34} stmts={:3} errors={:3} outputs={:3} plots={:3} panic={}",
            sc.name,
            program.stmts.len(),
            out.errors.len(),
            outputs.len(),
            out.plot_ops.len(),
            panicked
        );
        results.push(format!(
            "{{\"name\":{},\"file\":{},\"statements\":{},\"panics\":[{}],\"outputs\":[{}],\"errors\":[{}],\"plots\":{},\"files_written\":[{}]}}",
            json_str(&sc.name),
            json_str(&sc.path),
            program.stmts.len(),
            panics.join(","),
            outputs.join(","),
            errors.join(","),
            out.plot_ops.len(),
            files_written.iter().map(|f| json_str(f)).collect::<Vec<_>>().join(","),
        ));
    }
    std::fs::write(&out_path, format!("[{}]\n", results.join(",\n")))
        .unwrap_or_else(|e| panic!("{out_path}: {e}"));
    println!("json -> {out_path}");
}
