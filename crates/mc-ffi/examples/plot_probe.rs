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
    println!("closed = {:?}", r.closed_figures);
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
// کلیدها = نام فیلدهای DTO (snake_case)؛ قرارداد v4 کامل است تا رندرر Dart
// بتواند خروجی واقعی موتور را مستقل از FFI بکشد (چشم‌آزمایی تسک ۵۹).

use mathcraft::api::{
    Axes2D, Axes3D, Colormap, DashStyle, ErrorSeries2D, HAlign, HistNorm, LabelStyle, Legend,
    LegendPosition, Limits, LineStyle, Marker, PlotColor, PlotFigure, PlotSpec, Series2D, Series3D,
    Shading, TextAnnotation, Tick, VAlign,
};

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

fn f32s(v: &[f32]) -> String {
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

fn opt_num<T: std::fmt::Display>(v: Option<T>) -> String {
    v.map(|x| format!("{x}")).unwrap_or_else(|| "null".into())
}

fn color(c: PlotColor) -> String {
    match c {
        PlotColor::Palette(i) => format!("{{\"palette\":{i}}}"),
        PlotColor::Rgba { r, g, b, a } => format!("{{\"rgba\":[{r},{g},{b},{a}]}}"),
    }
}

fn opt_color(c: &Option<PlotColor>) -> String {
    c.map(color).unwrap_or_else(|| "null".into())
}

fn label_style(s: &LabelStyle) -> String {
    format!(
        "{{\"font_size\":{},\"bold\":{},\"italic\":{},\"color\":{}}}",
        opt_num(s.font_size),
        opt_num(s.bold),
        s.italic,
        opt_color(&s.color)
    )
}

fn style(s: &LineStyle) -> String {
    let dash = match s.dash {
        DashStyle::Solid => "solid",
        DashStyle::Dashed => "dashed",
        DashStyle::Dotted => "dotted",
        DashStyle::DashDot => "dashdot",
        DashStyle::Invisible => "invisible",
    };
    let marker = match s.marker {
        Marker::None => "none",
        Marker::Point => "point",
        Marker::Circle => "circle",
        Marker::Square => "square",
        Marker::Diamond => "diamond",
        Marker::Cross => "cross",
        Marker::Plus => "plus",
        Marker::Star => "star",
        Marker::TriangleUp => "triangleUp",
        Marker::TriangleDown => "triangleDown",
    };
    format!(
        "{{\"color\":{},\"width\":{},\"dash\":\"{dash}\",\"marker\":\"{marker}\",\"marker_size\":{},\"marker_edge_color\":{},\"marker_face_color\":{},\"marker_edge_width\":{}}}",
        color(s.color),
        s.width,
        opt_num(s.marker_size),
        opt_color(&s.marker_edge_color),
        opt_color(&s.marker_face_color),
        opt_num(s.marker_edge_width)
    )
}

fn limits(l: &Option<Limits>) -> String {
    l.map(|l| format!("{{\"min\":{},\"max\":{}}}", l.min, l.max))
        .unwrap_or_else(|| "null".into())
}

fn ticks(v: &[Tick]) -> String {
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

fn texts(v: &[TextAnnotation]) -> String {
    let h = |a: HAlign| match a {
        HAlign::Left => "left",
        HAlign::Center => "center",
        HAlign::Right => "right",
    };
    let vv = |a: VAlign| match a {
        VAlign::Top => "top",
        VAlign::Middle => "middle",
        VAlign::Bottom => "bottom",
    };
    let items: Vec<String> = v
        .iter()
        .map(|t| {
            format!(
                "{{\"x\":{},\"y\":{},\"text\":{},\"font_size\":{},\"color\":{},\"h_align\":\"{}\",\"v_align\":\"{}\"}}",
                t.x,
                t.y,
                esc(&t.text),
                opt_num(t.font_size),
                opt_color(&t.color),
                h(t.h_align),
                vv(t.v_align)
            )
        })
        .collect();
    format!("[{}]", items.join(","))
}

fn axes(a: &Axes2D) -> String {
    format!(
        "{{\"title\":{},\"xlabel\":{},\"ylabel\":{},\"grid\":{},\"x_limits\":{},\"y_limits\":{},\"equal_aspect\":{},\"log_x\":{},\"log_y\":{},\"visible\":{},\"x_ticks\":{},\"y_ticks\":{},\"grid_minor\":{},\"box_on\":{},\"square\":{},\"x_minor_ticks\":{},\"y_minor_ticks\":{},\"x_exponent\":{},\"y_exponent\":{},\"x_ticks_auto\":{},\"y_ticks_auto\":{},\"font_size\":{},\"font_name\":{},\"axes_line_width\":{},\"title_style\":{},\"xlabel_style\":{},\"ylabel_style\":{},\"texts\":{}}}",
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
        ticks(&a.y_ticks),
        a.grid_minor,
        a.box_on,
        a.square,
        f64s(&a.x_minor_ticks),
        f64s(&a.y_minor_ticks),
        opt_num(a.x_exponent),
        opt_num(a.y_exponent),
        a.x_ticks_auto,
        a.y_ticks_auto,
        a.font_size,
        opt_str(&a.font_name),
        a.axes_line_width,
        label_style(&a.title_style),
        label_style(&a.xlabel_style),
        label_style(&a.ylabel_style),
        texts(&a.texts)
    )
}

fn legend(l: &Option<Legend>) -> String {
    let pos = |p: LegendPosition| match p {
        LegendPosition::Best => "best",
        LegendPosition::North => "north",
        LegendPosition::South => "south",
        LegendPosition::East => "east",
        LegendPosition::West => "west",
        LegendPosition::NorthEast => "northEast",
        LegendPosition::NorthWest => "northWest",
        LegendPosition::SouthEast => "southEast",
        LegendPosition::SouthWest => "southWest",
        LegendPosition::NorthOutside => "northOutside",
        LegendPosition::SouthOutside => "southOutside",
        LegendPosition::EastOutside => "eastOutside",
        LegendPosition::WestOutside => "westOutside",
        LegendPosition::BestOutside => "bestOutside",
    };
    let Some(l) = l else {
        return "null".into();
    };
    let entries: Vec<String> = l.entries.iter().map(|e| esc(e)).collect();
    format!(
        "{{\"entries\":[{}],\"position\":\"{}\",\"horizontal\":{},\"num_columns\":{},\"box_on\":{},\"font_size\":{}}}",
        entries.join(","),
        pos(l.position),
        l.horizontal,
        opt_num(l.num_columns),
        l.box_on,
        opt_num(l.font_size)
    )
}

fn series2d(v: &[Series2D]) -> String {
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

fn band(b: &Option<mathcraft::api::ErrorBand>) -> String {
    b.as_ref()
        .map(|b| format!("{{\"neg\":{},\"pos\":{}}}", f64s(&b.neg), f64s(&b.pos)))
        .unwrap_or_else(|| "null".into())
}

fn error_series(v: &[ErrorSeries2D]) -> String {
    let items: Vec<String> = v
        .iter()
        .map(|s| {
            format!(
                "{{\"id\":{},\"raw_len\":{},\"x\":{},\"y\":{},\"x_err\":{},\"y_err\":{},\"style\":{}}}",
                s.id,
                s.raw_len,
                f64s(&s.x),
                f64s(&s.y),
                band(&s.x_err),
                band(&s.y_err),
                style(&s.style)
            )
        })
        .collect();
    items.join(",")
}

fn series3d(v: &[Series3D]) -> String {
    let items: Vec<String> = v
        .iter()
        .map(|s| {
            format!(
                "{{\"x\":{},\"y\":{},\"z\":{},\"style\":{},\"display_name\":{}}}",
                f64s(&s.x),
                f64s(&s.y),
                f64s(&s.z),
                style(&s.style),
                opt_str(&s.display_name)
            )
        })
        .collect();
    items.join(",")
}

fn grid(z: &[Vec<f64>]) -> String {
    let rows: Vec<String> = z.iter().map(|r| f64s(r)).collect();
    format!("[{}]", rows.join(","))
}

fn colormap(c: Colormap) -> &'static str {
    match c {
        Colormap::Parula => "parula",
        Colormap::Viridis => "viridis",
        Colormap::Jet => "jet",
        Colormap::Hot => "hot",
        Colormap::Cool => "cool",
        Colormap::Gray => "gray",
        Colormap::Copper => "copper",
    }
}

fn shading(s: Shading) -> &'static str {
    match s {
        Shading::Faceted => "faceted",
        Shading::Flat => "flat",
        Shading::Interp => "interp",
    }
}

fn axes3d(a: &Axes3D) -> String {
    format!(
        "{{\"title\":{},\"xlabel\":{},\"ylabel\":{},\"zlabel\":{},\"grid\":{},\"box_on\":{},\"view\":{{\"az\":{},\"el\":{}}},\"x_limits\":{},\"y_limits\":{},\"z_limits\":{}}}",
        opt_str(&a.title),
        opt_str(&a.xlabel),
        opt_str(&a.ylabel),
        opt_str(&a.zlabel),
        a.grid,
        a.box_on,
        a.view.az,
        a.view.el,
        limits(&Some(a.x_limits)),
        limits(&Some(a.y_limits)),
        limits(&Some(a.z_limits))
    )
}

/// بدنهٔ JSON یک spec (بدون آکولاد بیرونی) — همهٔ نوع‌های قرارداد v4.
fn spec_body(spec: &PlotSpec) -> String {
    match spec {
        PlotSpec::Line2D {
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
        PlotSpec::Scatter2D {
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
        PlotSpec::Bar2D {
            series,
            width,
            horizontal,
            stacked,
            axes: a,
            legend: l,
        } => {
            format!("\"kind\":\"bar2d\",\"series\":[{}],\"width\":{width},\"horizontal\":{horizontal},\"stacked\":{stacked},\"axes\":{},\"legend\":{}", series2d(series), axes(a), legend(l))
        }
        PlotSpec::Histogram {
            bin_edges,
            counts,
            norm,
            style: st,
            axes: a,
            legend: l,
        } => {
            let n = match norm {
                HistNorm::Count => "count",
                HistNorm::Pdf => "pdf",
                HistNorm::Cdf => "cdf",
            };
            format!("\"kind\":\"histogram\",\"bin_edges\":{},\"counts\":{},\"norm\":\"{n}\",\"style\":{},\"axes\":{},\"legend\":{}", f64s(bin_edges), f64s(counts), style(st), axes(a), legend(l))
        }
        PlotSpec::Area2D {
            series,
            baseline,
            axes: a,
            legend: l,
        } => {
            format!("\"kind\":\"area2d\",\"series\":[{}],\"baseline\":{baseline},\"axes\":{},\"legend\":{}", series2d(series), axes(a), legend(l))
        }
        PlotSpec::Fill2D { series, axes: a } => {
            format!(
                "\"kind\":\"fill2d\",\"series\":[{}],\"axes\":{}",
                series2d(series),
                axes(a)
            )
        }
        PlotSpec::Polar { series, legend: l } => {
            format!(
                "\"kind\":\"polar\",\"series\":[{}],\"legend\":{}",
                series2d(series),
                legend(l)
            )
        }
        PlotSpec::ErrorBar2D {
            series,
            axes: a,
            legend: l,
        } => {
            format!(
                "\"kind\":\"errorbar2d\",\"series\":[{}],\"axes\":{},\"legend\":{}",
                error_series(series),
                axes(a),
                legend(l)
            )
        }
        PlotSpec::Quiver {
            x,
            y,
            u,
            v,
            axes: a,
        } => {
            format!(
                "\"kind\":\"quiver\",\"x\":{},\"y\":{},\"u\":{},\"v\":{},\"axes\":{}",
                f64s(x),
                f64s(y),
                f64s(u),
                f64s(v),
                axes(a)
            )
        }
        PlotSpec::Surface {
            x,
            y,
            z,
            shading: sh,
            colormap: cm,
            caxis,
            colorbar,
            vertex_normals,
            axes: a,
        } => {
            format!("\"kind\":\"surface\",\"x\":{},\"y\":{},\"z\":{},\"shading\":\"{}\",\"colormap\":\"{}\",\"caxis\":{},\"colorbar\":{colorbar},\"vertex_normals\":{},\"axes\":{}", f64s(x), f64s(y), grid(z), shading(*sh), colormap(*cm), limits(caxis), f32s(vertex_normals), axes3d(a))
        }
        PlotSpec::Mesh {
            x,
            y,
            z,
            colormap: cm,
            caxis,
            colorbar,
            axes: a,
        } => {
            format!("\"kind\":\"mesh\",\"x\":{},\"y\":{},\"z\":{},\"colormap\":\"{}\",\"caxis\":{},\"colorbar\":{colorbar},\"axes\":{}", f64s(x), f64s(y), grid(z), colormap(*cm), limits(caxis), axes3d(a))
        }
        PlotSpec::Contour {
            x,
            y,
            z,
            levels,
            filled,
            colormap: cm,
            caxis,
            colorbar,
            axes: a,
            legend: l,
        } => {
            format!("\"kind\":\"contour\",\"x\":{},\"y\":{},\"z\":{},\"levels\":{},\"filled\":{filled},\"colormap\":\"{}\",\"caxis\":{},\"colorbar\":{colorbar},\"axes\":{},\"legend\":{}", f64s(x), f64s(y), grid(z), f64s(levels), colormap(*cm), limits(caxis), axes(a), legend(l))
        }
        PlotSpec::Plot3 {
            series,
            axes: a,
            legend: l,
        } => {
            format!(
                "\"kind\":\"plot3\",\"series\":[{}],\"axes\":{},\"legend\":{}",
                series3d(series),
                axes3d(a),
                legend(l)
            )
        }
        PlotSpec::Subplot { .. } => "\"kind\":\"nested-subplot-unsupported\"".into(),
    }
}

/// هر شکل: `{"figure_id":n,"touch_seq":n,"spec":{...}}` — بدنهٔ spec با
/// `kind` شروع می‌شود؛ subplot: `{"kind":"subplot","rows","cols","cells":[...]}`.
fn json_figures(figs: &[PlotFigure]) -> String {
    let mut out = String::from("[");
    for (i, f) in figs.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        let body = match &f.spec {
            PlotSpec::Subplot { rows, cols, cells } => {
                let items: Vec<String> = cells
                    .iter()
                    .map(|c| {
                        format!(
                            "{{\"row\":{},\"col\":{},\"cell\":{{{}}}}}",
                            c.row,
                            c.col,
                            spec_body(&c.spec)
                        )
                    })
                    .collect();
                format!(
                    "\"kind\":\"subplot\",\"rows\":{rows},\"cols\":{cols},\"cells\":[{}]",
                    items.join(",")
                )
            }
            other => spec_body(other),
        };
        out.push_str(&format!(
            "{{\"figure_id\":{},\"touch_seq\":{},\"spec\":{{{}}}}}",
            f.figure_id, f.touch_seq, body
        ));
    }
    out.push(']');
    out
}
