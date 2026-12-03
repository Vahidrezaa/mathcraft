// ابزار توسعه (تسک ۵۹): اجرای یک اسکریپت در موتور واقعی و چاپ DTO شکل‌ها
// cargo run -q -p mc-ffi --example plot_probe -- /path/to/script.m [--json out.json]
use mathcraft::api::{evaluate_line, ConsoleEvent};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let path = args
        .iter()
        .find(|a| !a.starts_with("--"))
        .expect("usage: plot_probe <script.m> [--json out.json]");
    let code = std::fs::read_to_string(path).unwrap_or_else(|e| panic!("{e}"));
    let r = evaluate_line(code);
    for e in &r.console_events {
        match e {
            ConsoleEvent::Print { text } => println!("[out] {text}"),
            ConsoleEvent::Error { err } => println!("[ERR] {:?}", err),
            other => println!("[ev] {other:?}"),
        }
    }
    println!("status = {:?}", r.status);
    println!("plots  = {}", r.plots.len());
    if let Some(i) = args.iter().position(|a| a == "--json") {
        let out = args.get(i + 1).expect("--json needs a path");
        std::fs::write(out, json_figures(&r.plots)).unwrap();
        println!("json   -> {out}");
        return;
    }
    for p in &r.plots {
        println!("{p:#?}");
    }
}

// ---------- JSON دست‌نویس (بدون وابستگی serde) — فقط برای fixture تست‌های Dart ----------

fn f64s(v: &[f64]) -> String {
    let mut s = String::from("[");
    for (i, x) in v.iter().enumerate() {
        if i > 0 {
            s.push(',');
        }
        if x.is_finite() {
            s.push_str(&format!("{x}"));
        } else {
            s.push_str("null");
        }
    }
    s.push(']');
    s
}

fn esc(s: &str) -> String {
    let mut o = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => o.push_str("\\\""),
            '\\' => o.push_str("\\\\"),
            '\n' => o.push_str("\\n"),
            c if (c as u32) < 0x20 => o.push_str(&format!("\\u{:04x}", c as u32)),
            c => o.push(c),
        }
    }
    o.push('"');
    o
}

fn opt_str(s: &Option<String>) -> String {
    s.as_ref().map(|t| esc(t)).unwrap_or_else(|| "null".into())
}

fn color(c: mathcraft::api::PlotColor) -> String {
    use mathcraft::api::PlotColor::*;
    match c {
        Palette(i) => format!("{{\"palette\":{i}}}"),
        Rgba { r, g, b, a } => format!("{{\"rgba\":[{r},{g},{b},{a}]}}"),
    }
}

fn style(s: &mathcraft::api::LineStyle) -> String {
    use mathcraft::api::{DashStyle::*, Marker::*};
    let dash = match s.dash {
        Solid => "solid",
        Dashed => "dashed",
        Dotted => "dotted",
        DashDot => "dashdot",
        Invisible => "invisible",
    };
    let marker = match s.marker {
        None => "none",
        Point => "point",
        Circle => "circle",
        Square => "square",
        Diamond => "diamond",
        Cross => "cross",
        Plus => "plus",
        Star => "star",
        TriangleUp => "triangleUp",
        TriangleDown => "triangleDown",
    };
    format!(
        "{{\"color\":{},\"width\":{},\"dash\":\"{dash}\",\"marker\":\"{marker}\",\"marker_size\":{}}}",
        color(s.color),
        s.width,
        s.marker_size.map(|m| format!("{m}")).unwrap_or_else(|| "null".into())
    )
}

fn limits(l: &Option<mathcraft::api::Limits>) -> String {
    l.map(|l| format!("{{\"min\":{},\"max\":{}}}", l.min, l.max))
        .unwrap_or_else(|| "null".into())
}

fn ticks(v: &[mathcraft::api::Tick]) -> String {
    let items: Vec<String> = v
        .iter()
        .map(|t| {
            format!(
                "{{\"position\":{},\"label\":{}}}",
                t.position,
                opt_str(&t.label)
            )
        })
        .collect();
    format!("[{}]", items.join(","))
}

fn axes(a: &mathcraft::api::Axes2D) -> String {
    format!(
        "{{\"title\":{},\"xlabel\":{},\"ylabel\":{},\"grid\":{},\"x_limits\":{},\"y_limits\":{},\"equal_aspect\":{},\"log_x\":{},\"log_y\":{},\"visible\":{},\"x_ticks\":{},\"y_ticks\":{}}}",
        opt_str(&a.title),
        opt_str(&a.xlabel),
        opt_str(&a.ylabel),
        a.grid,
        limits(&a.x_limits),
        limits(&a.y_limits),
        a.equal_aspect,
        a.log_x,
        a.log_y,
        a.visible,
        ticks(&a.x_ticks),
        ticks(&a.y_ticks)
    )
}

fn legend(l: &Option<mathcraft::api::Legend>) -> String {
    use mathcraft::api::LegendPosition::*;
    let Some(l) = l else {
        return "null".into();
    };
    let pos = match l.position {
        Best => "best",
        North => "north",
        South => "south",
        East => "east",
        West => "west",
        NorthEast => "northEast",
        NorthWest => "northWest",
        SouthEast => "southEast",
        SouthWest => "southWest",
    };
    let entries: Vec<String> = l.entries.iter().map(|e| esc(e)).collect();
    format!(
        "{{\"entries\":[{}],\"position\":\"{pos}\"}}",
        entries.join(",")
    )
}

fn series2d(v: &[mathcraft::api::Series2D]) -> String {
    let items: Vec<String> = v
        .iter()
        .map(|s| {
            format!(
                "{{\"id\":{},\"raw_len\":{},\"x\":{},\"y\":{},\"style\":{},\"display_name\":{}}}",
                s.id,
                s.raw_len,
                f64s(&s.x),
                f64s(&s.y),
                style(&s.style),
                opt_str(&s.display_name)
            )
        })
        .collect();
    items.join(",")
}

/// هر شکل: {"figure_id":n,"kind":"line2d",...} — پشتیبانی‌شده: line2d /
/// scatter2d / bar2d / area2d / histogram (۲بعدی‌های اصلی)؛ بقیه kind خام.
fn json_figures(figs: &[mathcraft::api::PlotFigure]) -> String {
    use mathcraft::api::PlotSpec::*;
    let mut out = String::from("[");
    for (i, f) in figs.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        let body = match &f.spec {
            Line2D {
                series,
                axes: a,
                legend: l,
            } => {
                format!(
                    "\"kind\":\"line2d\",\"series\":[{}],\"axes\":{},\"legend\":{}",
                    series2d(series),
                    axes(a),
                    legend(l)
                )
            }
            Scatter2D {
                series,
                axes: a,
                legend: l,
            } => {
                format!(
                    "\"kind\":\"scatter2d\",\"series\":[{}],\"axes\":{},\"legend\":{}",
                    series2d(series),
                    axes(a),
                    legend(l)
                )
            }
            Area2D {
                series,
                baseline,
                axes: a,
                legend: l,
            } => {
                format!("\"kind\":\"area2d\",\"series\":[{}],\"baseline\":{baseline},\"axes\":{},\"legend\":{}", series2d(series), axes(a), legend(l))
            }
            Bar2D {
                series,
                width,
                horizontal,
                stacked,
                axes: a,
                legend: l,
            } => {
                format!("\"kind\":\"bar2d\",\"series\":[{}],\"width\":{width},\"horizontal\":{horizontal},\"stacked\":{stacked},\"axes\":{},\"legend\":{}", series2d(series), axes(a), legend(l))
            }
            Histogram {
                bin_edges,
                counts,
                norm,
                style: st,
                axes: a,
                legend: l,
            } => {
                let n = match norm {
                    mathcraft::api::HistNorm::Count => "count",
                    mathcraft::api::HistNorm::Pdf => "pdf",
                    mathcraft::api::HistNorm::Cdf => "cdf",
                };
                format!("\"kind\":\"histogram\",\"bin_edges\":{},\"counts\":{},\"norm\":\"{n}\",\"style\":{},\"axes\":{},\"legend\":{}", f64s(bin_edges), f64s(counts), style(st), axes(a), legend(l))
            }
            Subplot { rows, cols, cells } => {
                let items: Vec<String> = cells.iter().map(|c| {
                    let inner = match &c.spec {
                        Line2D { series, axes: a, legend: l } => format!("\"kind\":\"line2d\",\"series\":[{}],\"axes\":{},\"legend\":{}", series2d(series), axes(a), legend(l)),
                        Scatter2D { series, axes: a, legend: l } => format!("\"kind\":\"scatter2d\",\"series\":[{}],\"axes\":{},\"legend\":{}", series2d(series), axes(a), legend(l)),
                        Bar2D { series, width, horizontal, stacked, axes: a, legend: l } => format!("\"kind\":\"bar2d\",\"series\":[{}],\"width\":{width},\"horizontal\":{horizontal},\"stacked\":{stacked},\"axes\":{},\"legend\":{}", series2d(series), axes(a), legend(l)),
                        Histogram { bin_edges, counts, norm, style: st, axes: a, legend: l } => {
                            let n = match norm {
                                mathcraft::api::HistNorm::Count => "count",
                                mathcraft::api::HistNorm::Pdf => "pdf",
                                mathcraft::api::HistNorm::Cdf => "cdf",
                            };
                            format!("\"kind\":\"histogram\",\"bin_edges\":{},\"counts\":{},\"norm\":\"{n}\",\"style\":{},\"axes\":{},\"legend\":{}", f64s(bin_edges), f64s(counts), style(st), axes(a), legend(l))
                        }
                        other => format!("\"kind\":\"unsupported\",\"debug\":{}", esc(&format!("{other:?}").chars().take(200).collect::<String>())),
                    };
                    format!("{{\"row\":{},\"col\":{},\"cell\":{{{inner}}}}}", c.row, c.col)
                }).collect();
                format!(
                    "\"kind\":\"subplot\",\"rows\":{rows},\"cols\":{cols},\"cells\":[{}]",
                    items.join(",")
                )
            }
            other => format!(
                "\"kind\":\"unsupported\",\"debug\":{}",
                esc(&format!("{other:?}").chars().take(400).collect::<String>())
            ),
        };
        out.push_str(&format!(
            "{{\"figure_id\":{},\"spec\":{{{body}}}}}",
            f.figure_id
        ));
    }
    out.push(']');
    out
}
