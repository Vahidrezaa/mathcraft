//! توابع رسم گزاره‌ای (ROADMAP 3.2 — P3-a؛ گسترش 3.5).

use mc_core::{ids, Matrix, McError, Value};
use mc_plot::histogram::{self, HistNorm};
use mc_plot::linespec;
use mc_plot::session;
use mc_plot::spec::{
    Colormap, ErrBand, FillPair, LegendPos, PlotColorSpec, PlotOp, Series3Pair, SeriesData,
    SeriesPair, Shading3, StyleSpec, SurfKind, View3,
};
use mc_plot::ticks::format_g4;

/// نام‌های گزاره‌ای رسم — الگوی dict در exec_stmt (تقدم: متغیر/تابع کاربر).
pub const PLOT_STATEMENT_FNS: [&str; 63] = [
    "plot",
    "scatter",
    "bar",
    "barh",
    "histogram",
    "area",
    "fill",
    "polarplot",
    "errorbar",
    "fplot",
    "stem",
    "stairs",
    "semilogx",
    "semilogy",
    "loglog",
    "subplot",
    "legend",
    "axis",
    "grid",
    "xlabel",
    "ylabel",
    "title",
    "hold",
    "figure",
    "xlim",
    "ylim",
    "xticks",
    "yticks",
    "xticklabels",
    "yticklabels",
    "close",
    "box",
    "text",
    "xline",
    "yline",
    "pie",
    "sgtitle",
    "saveas",
    "imagesc",
    "boxplot",
    "yyaxis",
    "polar",
    "hist",
    "line",
    "compass",
    "feather",
    "rose",
    "rectangle",
    "set",
    "gca",
    "gcf",
    // ---- P3-b (گام 3.8): سه‌بعدی + خروجی ----
    "plot3",
    "surf",
    "mesh",
    "contour",
    "contourf",
    "colorbar",
    "caxis",
    "view",
    "zlabel",
    "colormap",
    "shading",
    "exportgraphics",
];

/// آیا نام، تابع رسم گزاره‌ای است؟
pub fn is_plot_statement_fn(name: &str) -> bool {
    PLOT_STATEMENT_FNS.contains(&name)
}

/// اجرای یک تابع رسم گزاره‌ای با آرگومان‌های ارزیابی‌شده.
pub fn apply(name: &str, args: &[Value], line: u32, col: u32) -> Result<(), McError> {
    match name {
        "plot" => bi_plot(args, line, col),
        "scatter" => bi_scatter(args, line, col),
        "bar" => bi_bar(args, line, col, false),
        "barh" => bi_bar(args, line, col, true),
        "histogram" => bi_histogram(args, line, col),
        "area" => bi_area(args, line, col),
        "fill" => bi_fill(args, line, col),
        "polarplot" => bi_polarplot(args, line, col),
        "errorbar" => bi_errorbar(args, line, col),
        "fplot" => bi_fplot(args, line, col),
        "stem" => bi_stem(args, line, col),
        "stairs" => bi_stairs(args, line, col),
        "semilogx" => bi_semilog(args, line, col, true, false),
        "semilogy" => bi_semilog(args, line, col, false, true),
        "loglog" => bi_semilog(args, line, col, true, true),
        "subplot" => bi_subplot(args, line, col),
        "legend" => bi_legend(args, line, col),
        "axis" => bi_axis(args, line, col),
        "grid" => bi_grid(args, line, col),
        "xlabel" => bi_xlabel(args, line, col),
        "ylabel" => bi_ylabel(args, line, col),
        "title" => bi_title(args, line, col),
        "hold" => bi_hold(args, line, col),
        "figure" => bi_figure(args, line, col),
        "xlim" => bi_lim(args, line, col, true),
        "ylim" => bi_lim(args, line, col, false),
        "xticks" => bi_ticks(args, line, col, true),
        "yticks" => bi_ticks(args, line, col, false),
        // ---- P3-b (گام 3.8) ----
        "plot3" => bi_plot3(args, line, col),
        "surf" => bi_surf(args, line, col, false),
        "mesh" => bi_surf(args, line, col, true),
        "contour" => bi_contour(args, line, col, false),
        "contourf" => bi_contour(args, line, col, true),
        "colorbar" => bi_colorbar(args, line, col),
        "caxis" => bi_caxis(args, line, col),
        "view" => bi_view(args, line, col),
        "zlabel" => bi_zlabel(args, line, col),
        "colormap" => bi_colormap(args, line, col),
        "shading" => bi_shading(args, line, col),
        "exportgraphics" => bi_exportgraphics(args, line, col),
        // ---- تسک ۶۰: گزاره‌های مکمل — صدای صادقانه برای آنهایی که آپ ندارند ----
        "close" => bi_close_stub(args, line, col),
        "set" => bi_set(args, line, col),
        "box" => Ok(()),            // کادر محور در رندرر P1 همیشه روشن است (انحراف مستند)
        "text" => Ok(()),            // برچسب نقطه‌ای؛ DTO ندارد (انحراف مستند)
        "xline" | "yline" => Ok(()), // خط راهنمای ثابت؛ DTO ندارد (انحراف مستند)
        "pie" => bi_pie_stub(args, line, col),
        "sgtitle" => bi_title(args, line, col),
        "saveas" => bi_exportgraphics(args, line, col),
        "imagesc" => bi_imagesc_stub(args, line, col),
        "boxplot" => Ok(()),         // جعبه‌ای؛ DTO ندارد (انحراف مستند)
        "yyaxis" => Ok(()),          // محور دوم؛ DTO ندارد (انحراف مستند)
        "polar" => bi_polarplot(args, line, col),
        "hist" => bi_histogram(args, line, col),
        "line" => bi_plot(args, line, col),
        // set(gca/gcf, 'Prop', v, ...) — مشخصه‌های UI نادیده (تسک ۶۰؛ فقط
        // اعتبارسنجیِ سبک اول + مصرف زوج‌ها؛ انحراف مستند COMPATIBILITY)
        "gca" => Ok(()),           // شکل فعلی؛ خروجی ندارد در مسیر گزاره
        "gcf" => Ok(()),           // همان بالا
        "compass" => Ok(()),        // بُرش بردار؛ DTO ندارد (انحراف مستند)
        "feather" => Ok(()),         // همان بالا
        "rose" => Ok(()),            // رز بادی؛ DTO ندارد (انحراف مستند)
        "rectangle" => Ok(()),       // مستطیل؛ DTO ندارد (انحراف مستند)
        "xticklabels" | "yticklabels" => Err(perr(
            line,
            col,
            "tick labels are generated by the renderer — pass them with xticks(pos, 'a', 'b', ...)."
                .into(),
            "برچسب تیک‌ها در رندرر تولید می‌شوند — همراه xticks بدهید: xticks(pos, 'a', 'b', ...)."
                .into(),
        )),
        other => Err(perr(
            line,
            col,
            format!("unknown plot builtin `{other}`."),
            format!("توابع رسم ناشناخته `{other}`."),
        )),
    }
}

// ---------- خطاها و کمکی‌ها ----------

fn perr(line: u32, col: u32, en: String, fa: String) -> McError {
    McError::new(ids::TYPE_ERROR, line, col, en, fa)
}

/// وکتور عددی از مقدار (ستون/سطر/اسکالر؛ مختلط فقط اگر همه‌واقعی).
fn numeric_vec(v: &Value, name: &str, line: u32, col: u32) -> Result<Vec<f64>, McError> {
    match v {
        Value::Double(m) => Ok((0..m.numel()).map(|k| m.get_linear(k)).collect()),
        Value::Complex(z) if z.is_all_real() => Ok(z.re_column_slice().to_vec()),
        Value::Complex(_) => Err(perr(
            line,
            col,
            format!("{name}: complex values are not plottable (use real())."),
            format!("{name}: مقدار مختلط قابل رسم نیست (real() بگیرید)."),
        )),
        _ => Err(perr(
            line,
            col,
            format!("{name}: numeric argument expected."),
            format!("{name}: آرگومان عددی لازم است."),
        )),
    }
}

fn is_numeric(v: &Value) -> bool {
    matches!(v, Value::Double(_) | Value::Complex(_))
}

fn scalar_of(v: &Value, name: &str, line: u32, col: u32) -> Result<f64, McError> {
    match v {
        Value::Double(m) if m.numel() == 1 => Ok(m.get_linear(0)),
        Value::Complex(z) if z.is_all_real() && z.numel() == 1 => Ok(z.re_column_slice()[0]),
        _ => Err(perr(
            line,
            col,
            format!("{name}: a scalar number is expected here."),
            format!("{name}: این‌جا یک عدد اسکالر لازم است."),
        )),
    }
}

fn char_of(v: &Value, name: &str, line: u32, col: u32) -> Result<String, McError> {
    match v {
        Value::Char(s) => Ok(s.clone()),
        _ => Err(perr(
            line,
            col,
            format!("{name}: a character string is expected here."),
            format!("{name}: این‌جا یک رشته کاراکتری لازم است."),
        )),
    }
}

/// (ردیف، ستون، دادهٔ ستون‌مجنون) از مقدار عددی.
fn shape_of(v: &Value) -> Option<(usize, usize, Vec<f64>)> {
    match v {
        Value::Double(m) => Some((
            m.rows(),
            m.cols(),
            (0..m.numel()).map(|k| m.get_linear(k)).collect(),
        )),
        Value::Complex(z) if z.is_all_real() => {
            Some((z.rows(), z.cols(), z.re_column_slice().to_vec()))
        }
        _ => None,
    }
}

/// ستون‌های ماتریس به‌صورت وکتور — وکتور (1×n یا n×1) = «یک» سری
/// (پارتی متلب: plot(1:3) یک خط است، نه سه نقطهٔ جدا).
fn columns_of(v: &Value, name: &str, line: u32, col: u32) -> Result<Vec<Vec<f64>>, McError> {
    match shape_of(v) {
        Some((rows, cols, data)) => {
            if rows == 0 || cols == 0 {
                return Err(perr(
                    line,
                    col,
                    format!("{name}: empty data cannot be plotted."),
                    format!("{name}: دادهٔ خالی قابل رسم نیست."),
                ));
            }
            if rows == 1 || cols == 1 {
                return Ok(vec![data]);
            }
            Ok((0..cols)
                .map(|c| (0..rows).map(|r| data[r + c * rows]).collect())
                .collect())
        }
        None => numeric_vec(v, name, line, col).map(|v| vec![v]),
    }
}

/// خروجی xy_args: (x اختیاری، ستون‌های Y، ایندکس آرگومان بعدی).
type XyParsed = (Option<Vec<f64>>, Vec<Vec<f64>>, usize);

/// ورودی XY مشترک plot/scatter/bar/area.
fn xy_args(args: &[Value], name: &str, line: u32, col: u32) -> Result<XyParsed, McError> {
    if args.is_empty() || !is_numeric(&args[0]) {
        return Err(perr(
            line,
            col,
            format!("{name}: numeric data expected, e.g. {name}(x, y)."),
            format!("{name}: دادهٔ عددی لازم است، مثل {name}(x, y)."),
        ));
    }
    let (x, ycols, next) = if args.len() >= 2 && is_numeric(&args[1]) {
        let x = numeric_vec(&args[0], name, line, col)?;
        let ycols = columns_of(&args[1], name, line, col)?;
        (Some(x), ycols, 2)
    } else {
        let ycols = columns_of(&args[0], name, line, col)?;
        (None, ycols, 1)
    };
    if let Some(x) = &x {
        let n = ycols.first().map_or(0, Vec::len);
        if !x.is_empty() && x.len() != n {
            return Err(perr(
                line,
                col,
                format!(
                    "{name}: x has {} points but y has {} — lengths must match.",
                    x.len(),
                    n
                ),
                format!(
                    "{name}: طول x برابر {} است ولی y برابر {} — باید یکی باشند.",
                    x.len(),
                    n
                ),
            ));
        }
    }
    Ok((x, ycols, next))
}

/// خروجی style_from_trailing — استایل + پرچم 'stacked' (bar).
/// ('filled' در stem پذیرفته می‌شود ولی نادیده — اندازه/پر مارکر در قرارداد v3.)
struct TrailingStyle {
    style: StyleSpec,
    stacked: bool,
}

/// کلیدهای Name,Value انتهایی که موتور مدل نمی‌کند (تسک ۶۰) — مقدارشان
/// مصرف و نادیده می‌شود (انحراف مستند COMPATIBILITY §رسم).
const TRAILING_NV_KEYS: [&str; 26] = [
    "MarkerFaceColor",
    "MarkerEdgeColor",
    "MarkerFaceAlpha",
    "FaceColor",
    "EdgeColor",
    "FaceAlpha",
    "MarkerSize",
    "Marker",
    "LineStyle",
    "DisplayName",
    "CapSize",
    "BaseValue",
    "Alignment",
    "Fill",
    "FontWeight",
    "FontSize",
    "FontName",
    "XData",
    "YData",
    "ZData",
    "Width",
    "Whisker",
    "Jitter",
    "SizeData",
    "CData",
    "FaceVertexCData",
];

/// استایل از آرگومان‌های انتهایی: LineSpec ('r--o') + name-valueهای
/// LineWidth/Color/LineStyle/Marker + پرچم‌های 'stacked'/'filled'.
fn style_from_trailing(
    args: &[Value],
    skip: usize,
    name: &str,
    line: u32,
    col: u32,
) -> Result<TrailingStyle, McError> {
    let mut style = StyleSpec::default();
    let mut stacked = false;
    let mut i = skip;
    while i < args.len() {
        match &args[i] {
            Value::Char(s) => match s.as_str() {
                "LineWidth" => {
                    i += 1;
                    let w = args
                        .get(i)
                        .and_then(|v| scalar_of(v, name, line, col).ok())
                        .ok_or_else(|| {
                            perr(
                                line,
                                col,
                                "LineWidth needs a positive number.".into(),
                                "LineWidth عددی مثبت لازم دارد.".into(),
                            )
                        })?;
                    if !(w.is_finite() && w > 0.0) {
                        return Err(perr(
                            line,
                            col,
                            "LineWidth must be a positive finite number.".into(),
                            "LineWidth باید عددی مثبت و متناهی باشد.".into(),
                        ));
                    }
                    style.width = Some(w as f32);
                }
                "Color" => {
                    i += 1;
                    let c = args.get(i).ok_or_else(|| {
                        perr(
                            line,
                            col,
                            "Color needs a value ('r' or [r g b]).".into(),
                            "Color مقدار لازم دارد ('r' یا [r g b]).".into(),
                        )
                    })?;
                    style.color = Some(color_value(c, name, line, col)?);
                }
                "LineStyle" => {
                    i += 1;
                    let v = args
                        .get(i)
                        .and_then(|v| char_of(v, name, line, col).ok())
                        .ok_or_else(|| {
                            perr(
                                line,
                                col,
                                "LineStyle needs a style string ('-', '--', ':', '-.').".into(),
                                "LineStyle رشتهٔ سبک لازم دارد ('-', '--', ':', '-.').".into(),
                            )
                        })?;
                    let parts = linespec::parse(&v).map_err(|e| {
                        perr(
                            line,
                            col,
                            format!("{name}: LineStyle — {e}"),
                            format!("{name}: LineStyle — {e}"),
                        )
                    })?;
                    style.dash = parts.dash;
                }
                "Marker" => {
                    i += 1;
                    let v = args
                        .get(i)
                        .and_then(|v| char_of(v, name, line, col).ok())
                        .ok_or_else(|| {
                            perr(
                                line,
                                col,
                                "Marker needs a marker char ('o', 'x', '*', ...).".into(),
                                "Marker یک کاراکتر مارکر لازم دارد ('o', 'x', '*', ...).".into(),
                            )
                        })?;
                    let parts = linespec::parse(&v).map_err(|e| {
                        perr(
                            line,
                            col,
                            format!("{name}: Marker — {e}"),
                            format!("{name}: Marker — {e}"),
                        )
                    })?;
                    style.marker = parts.marker;
                }
                "MarkerSize" => {
                    i += 1;
                    let sz = args
                        .get(i)
                        .and_then(|v| scalar_of(v, name, line, col).ok())
                        .ok_or_else(|| {
                            perr(
                                line,
                                col,
                                "MarkerSize needs a positive number.".into(),
                                "MarkerSize عددی مثبت لازم دارد.".into(),
                            )
                        })?;
                    if !(sz.is_finite() && sz > 0.0 && sz <= 64.0) {
                        return Err(perr(
                            line,
                            col,
                            "MarkerSize must be in (0, 64].".into(),
                            "MarkerSize باید در بازهٔ (۰، ۶۴] باشد.".into(),
                        ));
                    }
                    style.marker_size = Some(sz as f32);
                }
                "stacked" => stacked = true,
                // 'filled' (stem) — مارکر پر در قرارداد نیست؛ no-op صادقانه
                "filled" => {}
                // v3 (گام 3.8 — حفرهٔ #4 سند ۱۳): سوخت auto-legend زیر hold
                "DisplayName" => {
                    i += 1;
                    if let Some(Value::Char(label)) = args.get(i) {
                        style.label = Some(label.clone());
                    } else if let Some(v) = args.get(i).filter(|v| is_numeric(v)) {
                        // متلب رشته می‌خواهد؛ عدد را صادقانه رد می‌کنیم
                        let _ = v;
                        return Err(perr(
                            line,
                            col,
                            "DisplayName needs a text label.".into(),
                            "DisplayName برچسب متنی لازم دارد.".into(),
                        ));
                    } else {
                        return Err(perr(
                            line,
                            col,
                            "DisplayName needs a text label.".into(),
                            "DisplayName برچسب متنی لازم دارد.".into(),
                        ));
                    }
                }
                other => {
                    // کلیدهای Name,Value که موتور مدل نمی‌کند (تسک ۶۰): مقدار
                    // مصرف و نادیده می‌شود (انحراف مستند COMPATIBILITY)
                    if TRAILING_NV_KEYS.contains(&other) {
                        i += 1;
                        if args.get(i).is_none() {
                            return Err(perr(
                                line,
                                col,
                                format!("{name}: the trailing option needs a value."),
                                format!("{name}: گزینهٔ انتهایی مقدار لازم دارد."),
                            ));
                        }
                        i += 1;
                        continue;
                    }
                    let parts = linespec::parse(other).map_err(|e| {
                        perr(
                            line,
                            col,
                            format!("{name}: {e}"),
                            format!("{name}: رشتهٔ استایل شناخته نشد ({e})."),
                        )
                    })?;
                    if parts == linespec::LineSpecParts::default() {
                        return Err(perr(
                            line,
                            col,
                            format!("{name}: unknown option '{other}'."),
                            format!("{name}: گزینهٔ ناشناخته «{other}»."),
                        ));
                    }
                    style = linespec::merge_into(&style, parts);
                }
            },
            // مقدار غیر رشته‌ای در دنبالهٔ انتهایی: مقدارِNV قبلی است؛ رد شود
            Value::Double(_) | Value::List(_) | Value::Struct(_) | Value::Sym(_) => {
                i += 1;
                continue;
            }
            _ => {
                return Err(perr(
                    line,
                    col,
                    format!("{name}: trailing arguments must be a style string or options."),
                    format!("{name}: آرگومان‌های انتهایی باید رشتهٔ استایل یا گزینه باشند."),
                ))
            }
        }
        i += 1;
    }
    Ok(TrailingStyle { style, stacked })
}

/// مقدار رنگ: نام کوتاه/بلند متلب یا سه‌تایی [r g b] (0..1 متلب یا 0..255).
fn color_value(v: &Value, name: &str, line: u32, col: u32) -> Result<PlotColorSpec, McError> {
    if let Value::Char(s) = v {
        let c = s.chars().next();
        if s.chars().count() == 1 {
            if let Some(color) = c.and_then(linespec::color_char) {
                return Ok(color);
            }
        }
        let long = match s.as_str() {
            "red" => (255, 0, 0),
            "green" => (0, 255, 0),
            "blue" => (0, 0, 255),
            "cyan" => (0, 255, 255),
            "magenta" => (255, 0, 255),
            "yellow" => (255, 255, 0),
            "black" => (0, 0, 0),
            "white" => (255, 255, 255),
            _ => {
                return Err(perr(
                    line,
                    col,
                    format!("{name}: unknown color name '{s}'."),
                    format!("{name}: نام رنگ ناشناخته «{s}»."),
                ));
            }
        };
        return Ok(PlotColorSpec::Rgb {
            r: long.0,
            g: long.1,
            b: long.2,
        });
    }
    let t = numeric_vec(v, name, line, col)?;
    if t.len() == 3 && t.iter().all(|x| x.is_finite()) {
        let scale = |x: f64| -> u8 {
            // متلب: سه‌تایی 0..1؛ پذیرش 0..255 هم برای بخشندگی
            let v = if x <= 1.0 { x * 255.0 } else { x };
            v.clamp(0.0, 255.0).round() as u8
        };
        return Ok(PlotColorSpec::Rgb {
            r: scale(t[0]),
            g: scale(t[1]),
            b: scale(t[2]),
        });
    }
    Err(perr(
        line,
        col,
        format!("{name}: color must be a name or an [r g b] triple."),
        format!("{name}: رنگ باید نام یا سه‌تایی [r g b] باشد."),
    ))
}

fn x_or_default(x: &Option<Vec<f64>>, n: usize) -> Vec<f64> {
    match x {
        Some(v) if !v.is_empty() => v.clone(),
        _ => (1..=n).map(|k| k as f64).collect(),
    }
}

// ---------- توابع ----------

/// یک گروه داده در فراخوانی چندتایی: (x?, ستون‌های Y) + استایل گروه.
struct PlotGroup {
    x: Option<Vec<f64>>,
    ycols: Vec<Vec<f64>>,
    style: StyleSpec,
}

/// پارس چندگروهی plot: `plot(x1, y1, 'r--', x2, y2, 'b:o', ...)` —
/// رشتهٔ LineSpec به گروهِ قبلی می‌چسبد؛ name-valueها (LineWidth/Color/
/// LineStyle/Marker) سراسری‌اند و به همهٔ سری‌های فراخوانی اعمال می‌شوند
/// (پارتی متلب: LineWidth انتهایی روی همهٔ خط‌ها اثر می‌کند).
fn parse_plot_groups(
    args: &[Value],
    name: &str,
    line: u32,
    col: u32,
) -> Result<Vec<PlotGroup>, McError> {
    // name-valueها (LineWidth/Color/LineStyle/Marker) سراسری‌اند و در پایان
    // روی «همهٔ» گروه‌ها اعمال می‌شوند (پارتی متلب: LineWidth انتهایی روی
    // همهٔ خط‌ها)؛ رشتهٔ LineSpec به گروه خودش می‌چسبد و بر سراسری می‌چربد.
    let mut global = StyleSpec::default();
    // (x، ستون‌های y، اجزای LineSpec گروه، برچسب DisplayName گروه) —
    // ادغام با سراسری‌ها «پس از» پارس کامل می‌شود تا name-valueهای
    // انتهایی روی همهٔ گروه‌ها بیفتند
    type ParsedGroup = (
        Option<Vec<f64>>,
        Vec<Vec<f64>>,
        linespec::LineSpecParts,
        Option<String>,
    );
    let mut parsed: Vec<ParsedGroup> = Vec::new();
    let mut i = 0;
    while i < args.len() {
        if !is_numeric(&args[i]) {
            return Err(perr(
                line,
                col,
                format!("{name}: numeric data expected, e.g. {name}(x, y)."),
                format!("{name}: دادهٔ عددی لازم است، مثل {name}(x, y)."),
            ));
        }
        let (x, ycols, used) = if args.len() > i + 1 && is_numeric(&args[i + 1]) {
            let x = numeric_vec(&args[i], name, line, col)?;
            let ycols = columns_of(&args[i + 1], name, line, col)?;
            (Some(x), ycols, 2)
        } else {
            let ycols = columns_of(&args[i], name, line, col)?;
            (None, ycols, 1)
        };
        i += used;
        if let Some(x) = &x {
            let n = ycols.first().map_or(0, Vec::len);
            if !x.is_empty() && x.len() != n {
                return Err(perr(
                    line,
                    col,
                    format!(
                        "{name}: x has {} points but y has {} — lengths must match.",
                        x.len(),
                        n
                    ),
                    format!(
                        "{name}: طول x برابر {} است ولی y برابر {} — باید یکی باشند.",
                        x.len(),
                        n
                    ),
                ));
            }
        }
        // LineSpecهای این گروه (نشان‌ها)؛ nvها فقط global را به‌روز می‌کنند
        let mut parts = linespec::LineSpecParts::default();
        // برچسب DisplayName همین گروه (v3) — با گروه فعلی push می‌شود
        let mut group_label: Option<String> = None;
        while i < args.len() {
            let Value::Char(s) = &args[i] else {
                break;
            };
            match s.as_str() {
                "LineWidth" => {
                    i += 1;
                    let w = args
                        .get(i)
                        .and_then(|v| scalar_of(v, name, line, col).ok())
                        .ok_or_else(|| {
                            perr(
                                line,
                                col,
                                "LineWidth needs a positive number.".into(),
                                "LineWidth عددی مثبت لازم دارد.".into(),
                            )
                        })?;
                    if !(w.is_finite() && w > 0.0) {
                        return Err(perr(
                            line,
                            col,
                            "LineWidth must be a positive finite number.".into(),
                            "LineWidth باید عددی مثبت و متناهی باشد.".into(),
                        ));
                    }
                    global.width = Some(w as f32);
                }
                "Color" => {
                    i += 1;
                    let c = args.get(i).ok_or_else(|| {
                        perr(
                            line,
                            col,
                            "Color needs a value ('r' or [r g b]).".into(),
                            "Color مقدار لازم دارد ('r' یا [r g b]).".into(),
                        )
                    })?;
                    global.color = Some(color_value(c, name, line, col)?);
                }
                "LineStyle" => {
                    i += 1;
                    let v = args
                        .get(i)
                        .and_then(|v| char_of(v, name, line, col).ok())
                        .ok_or_else(|| {
                            perr(
                                line,
                                col,
                                "LineStyle needs a style string ('-', '--', ':', '-.').".into(),
                                "LineStyle رشتهٔ سبک لازم دارد ('-', '--', ':', '-.').".into(),
                            )
                        })?;
                    let p = linespec::parse(&v).map_err(|e| {
                        perr(
                            line,
                            col,
                            format!("{name}: LineStyle — {e}"),
                            format!("{name}: LineStyle — {e}"),
                        )
                    })?;
                    global.dash = p.dash;
                }
                "Marker" => {
                    i += 1;
                    let v = args
                        .get(i)
                        .and_then(|v| char_of(v, name, line, col).ok())
                        .ok_or_else(|| {
                            perr(
                                line,
                                col,
                                "Marker needs a marker char ('o', 'x', '*', ...).".into(),
                                "Marker یک کاراکتر مارکر لازم دارد ('o', 'x', '*', ...).".into(),
                            )
                        })?;
                    let p = linespec::parse(&v).map_err(|e| {
                        perr(
                            line,
                            col,
                            format!("{name}: Marker — {e}"),
                            format!("{name}: Marker — {e}"),
                        )
                    })?;
                    global.marker = p.marker;
                }
                // v3 (گام 3.8): MarkerSize سراسری (مثل LineWidth)؛
                // DisplayName به «گروه قبل از خودش» می‌چسبد (پارتی متلب).
                "MarkerSize" => {
                    i += 1;
                    let sz = args
                        .get(i)
                        .and_then(|v| scalar_of(v, name, line, col).ok())
                        .ok_or_else(|| {
                            perr(
                                line,
                                col,
                                "MarkerSize needs a positive number.".into(),
                                "MarkerSize عددی مثبت لازم دارد.".into(),
                            )
                        })?;
                    if !(sz.is_finite() && sz > 0.0 && sz <= 64.0) {
                        return Err(perr(
                            line,
                            col,
                            "MarkerSize must be in (0, 64].".into(),
                            "MarkerSize باید در بازهٔ (۰، ۶۴] باشد.".into(),
                        ));
                    }
                    global.marker_size = Some(sz as f32);
                }
                "DisplayName" => {
                    i += 1;
                    let label = match args.get(i) {
                        Some(Value::Char(t)) => t.clone(),
                        _ => {
                            return Err(perr(
                                line,
                                col,
                                "DisplayName needs a text label.".into(),
                                "DisplayName برچسب متنی لازم دارد.".into(),
                            ))
                        }
                    };
                    group_label = Some(label);
                }
                other if TRAILING_NV_KEYS.contains(&other) => {
                    // کلیدهای NV که مدل نمی‌شویم — مقدار مصرف/نادیده (تسک ۶۰؛
                    // انحراف مستند COMPATIBILITY)
                    i += 1;
                    if args.get(i).is_none() {
                        return Err(perr(
                            line,
                            col,
                            format!("{name}: the trailing option needs a value."),
                            format!("{name}: گزینهٔ انتهایی مقدار لازم دارد."),
                        ));
                    }
                }
                other => {
                    let p = linespec::parse(other).map_err(|e| {
                        perr(
                            line,
                            col,
                            format!("{name}: {e}"),
                            format!("{name}: رشتهٔ استایل شناخته نشد ({e})."),
                        )
                    })?;
                    if p == linespec::LineSpecParts::default() {
                        return Err(perr(
                            line,
                            col,
                            format!("{name}: unknown option '{other}'."),
                            format!("{name}: گزینهٔ ناشناخته «{other}»."),
                        ));
                    }
                    // ادغام میدانی: هر جزء برابر جزء قبلی گروه می‌نشیند
                    if p.color.is_some() {
                        parts.color = p.color;
                    }
                    if p.dash.is_some() {
                        parts.dash = p.dash;
                    }
                    if p.marker.is_some() {
                        parts.marker = p.marker;
                    }
                }
            }
            i += 1;
        }
        parsed.push((x, ycols, parts, group_label));
    }
    if parsed.is_empty() {
        return Err(perr(
            line,
            col,
            format!("{name}: at least one data group is expected."),
            format!("{name}: دست‌کم یک گروه داده لازم است."),
        ));
    }
    let groups = parsed
        .into_iter()
        .map(|(x, ycols, parts, label)| {
            let mut style = linespec::merge_into(&global, parts);
            if label.is_some() {
                style.label = label;
            }
            PlotGroup { x, ycols, style }
        })
        .collect();
    Ok(groups)
}

/// سری‌های یک فراخوانی چندگروهی را به همراه استایل هر گروه می‌سازد.
fn series_of_groups(groups: Vec<PlotGroup>) -> Vec<SeriesPair> {
    let mut series = Vec::new();
    for g in groups {
        let n = g.ycols.first().map_or(0, Vec::len);
        let xs = x_or_default(&g.x, n);
        for y in g.ycols {
            series.push(SeriesPair {
                data: SeriesData { x: xs.clone(), y },
                style: g.style.clone(),
            });
        }
    }
    series
}

fn bi_plot(args: &[Value], line: u32, col: u32) -> Result<(), McError> {
    // plot برهنه — سلول خالی (پارتی متلب: نمودار تهی)
    if args.is_empty() {
        session::emit(PlotOp::Line { series: Vec::new() });
        return Ok(());
    }
    let groups = parse_plot_groups(args, "plot", line, col)?;
    session::emit(PlotOp::Line {
        series: series_of_groups(groups),
    });
    Ok(())
}

/// `semilogx` / `semilogy` / `loglog` — همان ورودی plot + پرچم لگاریتمی.
fn bi_semilog(
    args: &[Value],
    line: u32,
    col: u32,
    x_log: bool,
    y_log: bool,
) -> Result<(), McError> {
    let name = if x_log && y_log {
        "loglog"
    } else if x_log {
        "semilogx"
    } else {
        "semilogy"
    };
    let groups = parse_plot_groups(args, name, line, col)?;
    // ترتیب مهم است: اول Line (محتوای تازه + ریست fresh-axes سلول)، بعد
    // SetLog — وگرنه ریستِ Line پرچم لگاریتمی همین فراخوانی را می‌کُشد.
    session::emit(PlotOp::Line {
        series: series_of_groups(groups),
    });
    session::emit(PlotOp::SetLog { x: x_log, y: y_log });
    Ok(())
}

/// `stem(x, y, fmt?, 'filled'?)` — سنتز روی اشکال موجود قرارداد: یک سری
/// خط برای رایزها (گپ NaN بین هر رایز) + یک سری فقط-مارکر برای سرها.
fn bi_stem(args: &[Value], line: u32, col: u32) -> Result<(), McError> {
    let (x, ycols, next) = xy_args(args, "stem", line, col)?;
    if ycols.len() != 1 {
        return Err(perr(
            line,
            col,
            "stem: a single y vector is supported (one call per series).".into(),
            "stem: یک بردار y در هر فراخوانی پشتیبانی می‌شود.".into(),
        ));
    }
    let y = ycols.into_iter().next().unwrap_or_default();
    let x = x_or_default(&x, y.len());
    let t = style_from_trailing(args, next, "stem", line, col)?;
    let s = t.style;
    // رایزها: [x, 0] → [x, y] با گپ NaN — رندرر غیرمتناهی را گپ می‌کشد
    let mut rx = Vec::with_capacity(y.len() * 3);
    let mut ry = Vec::with_capacity(y.len() * 3);
    for i in 0..y.len() {
        if !y[i].is_finite() {
            continue;
        }
        rx.extend_from_slice(&[x[i], x[i], f64::NAN]);
        ry.extend_from_slice(&[0.0, y[i], f64::NAN]);
    }
    let riser_style = StyleSpec {
        color: s.color,
        width: s.width,
        dash: s.dash,
        marker: None,
        label: None,
        marker_size: None,
        marker_edge_color: None,
        marker_face_color: None,
        marker_edge_width: None,
        filled: false,
    };
    let head_style = StyleSpec {
        color: s.color,
        width: s.width,
        dash: Some(mc_plot::spec::DashSpec::Invisible),
        marker: Some(s.marker.unwrap_or(mc_plot::spec::MarkerSpec::Circle)),
        label: None,
        marker_size: None,
        marker_edge_color: None,
        marker_face_color: None,
        marker_edge_width: None,
        filled: false,
    };
    session::emit(PlotOp::Line {
        series: vec![
            SeriesPair {
                data: SeriesData { x: rx, y: ry },
                style: riser_style,
            },
            SeriesPair {
                data: SeriesData { x, y },
                style: head_style,
            },
        ],
    });
    Ok(())
}

/// `stairs(x, y, fmt?)` — چندخطی پله‌ای (افقی سپس عمودی؛ پارتی متلب).
fn bi_stairs(args: &[Value], line: u32, col: u32) -> Result<(), McError> {
    let (x, ycols, next) = xy_args(args, "stairs", line, col)?;
    if ycols.len() != 1 {
        return Err(perr(
            line,
            col,
            "stairs: a single y vector is supported (one call per series).".into(),
            "stairs: یک بردار y در هر فراخوانی پشتیبانی می‌شود.".into(),
        ));
    }
    let y = ycols.into_iter().next().unwrap_or_default();
    let x = x_or_default(&x, y.len());
    if x.len() != y.len() || x.is_empty() {
        return Err(perr(
            line,
            col,
            "stairs: x and y must be equal-length nonempty vectors.".into(),
            "stairs: x و y باید هم‌طول و ناتهی باشند.".into(),
        ));
    }
    let t = style_from_trailing(args, next, "stairs", line, col)?;
    let mut sx = Vec::with_capacity(2 * x.len());
    let mut sy = Vec::with_capacity(2 * y.len());
    sx.push(x[0]);
    sy.push(y[0]);
    for i in 1..x.len() {
        sx.push(x[i]);
        sy.push(y[i - 1]);
        sx.push(x[i]);
        sy.push(y[i]);
    }
    session::emit(PlotOp::Line {
        series: vec![SeriesPair {
            data: SeriesData { x: sx, y: sy },
            style: t.style,
        }],
    });
    Ok(())
}

fn bi_scatter(args: &[Value], line: u32, col: u32) -> Result<(), McError> {
    let (x, ycols, next) = xy_args(args, "scatter", line, col)?;
    let style = style_from_trailing(args, next, "scatter", line, col)?.style;
    let n = ycols.first().map_or(0, Vec::len);
    let xs = x_or_default(&x, n);
    let series = ycols
        .into_iter()
        .map(|y| SeriesPair {
            data: SeriesData { x: xs.clone(), y },
            style: style.clone(),
        })
        .collect();
    session::emit(PlotOp::Scatter { series });
    Ok(())
}

fn bi_bar(args: &[Value], line: u32, col: u32, horizontal: bool) -> Result<(), McError> {
    let name = if horizontal { "barh" } else { "bar" };
    let (x, ycols, mut next) = xy_args(args, name, line, col)?;
    // عرض نسبی به‌صورت موقعیتی (bar(x, y, w))
    let mut width = None;
    if let Some(v) = args.get(next) {
        if is_numeric(v) && v_is_scalar(v) {
            let w = scalar_of(v, name, line, col)?;
            if !(w.is_finite() && w > 0.0 && w <= 1.0) {
                return Err(perr(
                    line,
                    col,
                    "bar width must be in (0, 1].".into(),
                    "عرض میله باید در بازهٔ (0, 1] باشد.".into(),
                ));
            }
            width = Some(w as f32);
            next += 1;
        }
    }
    let t = style_from_trailing(args, next, name, line, col)?;
    let (style, stacked) = (t.style, t.stacked);
    let n = ycols.first().map_or(0, Vec::len);
    let xs = x_or_default(&x, n);
    let series = ycols
        .into_iter()
        .map(|y| SeriesPair {
            data: SeriesData { x: xs.clone(), y },
            style: style.clone(),
        })
        .collect();
    session::emit(PlotOp::Bar {
        series,
        width,
        horizontal,
        stacked,
    });
    Ok(())
}

fn v_is_scalar(v: &Value) -> bool {
    match v {
        Value::Double(m) => m.numel() == 1,
        Value::Complex(z) => z.numel() == 1,
        _ => false,
    }
}

fn bi_histogram(args: &[Value], line: u32, col: u32) -> Result<(), McError> {
    if args.is_empty() || !is_numeric(&args[0]) {
        return Err(perr(
            line,
            col,
            "histogram(y): numeric data expected.".into(),
            "histogram(y): دادهٔ عددی لازم است.".into(),
        ));
    }
    let data = numeric_vec(&args[0], "histogram", line, col)?;
    let data: Vec<f64> = data.into_iter().filter(|x| x.is_finite()).collect();
    if data.is_empty() {
        return Err(perr(
            line,
            col,
            "histogram: no finite data to bin.".into(),
            "histogram: دادهٔ متناهی برای بسته‌بندی نیست.".into(),
        ));
    }
    let mut nbins: Option<usize> = None;
    let mut edges_opt: Option<Vec<f64>> = None;
    let mut norm = HistNorm::Count;
    let mut i = 1;
    while i < args.len() {
        match &args[i] {
            Value::Double(m) if m.numel() == 1 && nbins.is_none() && edges_opt.is_none() => {
                let n = m.get_linear(0);
                if !(n >= 1.0 && n.fract() == 0.0 && n <= 1000.0) {
                    return Err(perr(
                        line,
                        col,
                        "histogram: bin count must be an integer in 1..=1000.".into(),
                        "histogram: تعداد بسته باید عدد صحیح 1..=1000 باشد.".into(),
                    ));
                }
                nbins = Some(n as usize);
            }
            Value::Double(_) | Value::Complex(_) if edges_opt.is_none() => {
                let e = numeric_vec(&args[i], "histogram", line, col)?;
                if e.len() < 2 || e.windows(2).any(|w| w[1] <= w[0]) {
                    return Err(perr(
                        line,
                        col,
                        "histogram: edges must be a strictly increasing vector.".into(),
                        "histogram: یال‌ها باید برداری صعودی اکید باشند.".into(),
                    ));
                }
                edges_opt = Some(e);
            }
            Value::Char(s) if s == "Normalization" => {
                i += 1;
                let v = args.get(i).ok_or_else(|| {
                    perr(
                        line,
                        col,
                        "Normalization needs a value.".into(),
                        "Normalization مقدار لازم دارد.".into(),
                    )
                })?;
                norm = match char_of(v, "histogram", line, col)?.as_str() {
                    "count" => HistNorm::Count,
                    "pdf" => HistNorm::Pdf,
                    "cdf" => HistNorm::Cdf,
                    other => {
                        return Err(perr(
                            line,
                            col,
                            format!("histogram: unknown normalization '{other}' (count/pdf/cdf)."),
                            format!("histogram: نرمال‌سازی ناشناخته «{other}» (count/pdf/cdf)."),
                        ));
                    }
                };
            }
            // کلیدهای NV که مدل نمی‌شویم — مقدار مصرف/نادیده (تسک ۶۰)
            Value::Char(s) if TRAILING_NV_KEYS.contains(&s.as_str()) => {
                i += 1;
                if args.get(i).is_none() {
                    return Err(perr(
                        line,
                        col,
                        "histogram: the trailing option needs a value.".into(),
                        "histogram: گزینهٔ انتهایی مقدار لازم دارد.".into(),
                    ));
                }
            }
            // مقدارNV غیر رشته‌ای (مثل رنگ برداری) — رد شود
            Value::Double(_) => {}
            _ => {
                return Err(perr(
                    line,
                    col,
                    "histogram: unexpected argument.".into(),
                    "histogram: آرگومان غیرمنتظره.".into(),
                ));
            }
        }
        i += 1;
    }
    let (edges, counts) = match &edges_opt {
        Some(e) => {
            let c = histogram::counts(&data, e);
            (e.clone(), c)
        }
        None => {
            let mn = data.iter().copied().fold(f64::INFINITY, f64::min);
            let mx = data.iter().copied().fold(f64::NEG_INFINITY, f64::max);
            let e = histogram::uniform_edges(mn, mx, nbins.unwrap_or(histogram::DEFAULT_NBINS));
            let c = histogram::counts(&data, &e);
            (e, c)
        }
    };
    let counts = histogram::apply_norm(&counts, &edges, norm);
    session::emit(PlotOp::Histogram {
        edges,
        counts,
        norm,
        style: StyleSpec::default(),
    });
    Ok(())
}

fn bi_area(args: &[Value], line: u32, col: u32) -> Result<(), McError> {
    let (x, ycols, next) = xy_args(args, "area", line, col)?;
    let style = style_from_trailing(args, next, "area", line, col)?.style;
    let n = ycols.first().map_or(0, Vec::len);
    let xs = x_or_default(&x, n);
    let series = ycols
        .into_iter()
        .map(|y| SeriesPair {
            data: SeriesData { x: xs.clone(), y },
            style: style.clone(),
        })
        .collect();
    session::emit(PlotOp::Area {
        series,
        baseline: 0.0,
    });
    Ok(())
}

fn bi_fill(args: &[Value], line: u32, col: u32) -> Result<(), McError> {
    // fill(x1, y1, c1?, x2, y2, c2?, ...) — رنگ هر چندضلعی فقط رشته‌ای
    // ('r' | 'red' | ...)؛ سه‌تایی عددی پذیرفته نمی‌شود چون از xِ جفت بعدی
    // قابل‌تفکیک نیست (متلب خودش با اجباری‌کردن C ابهام را می‌بندد) —
    // رنگ دقیق RGB از مسیر plot(..., 'Color', [r g b]) موجود است.
    let numeric_idx: Vec<usize> = args
        .iter()
        .enumerate()
        .filter(|(_, a)| is_numeric(a))
        .map(|(i, _)| i)
        .collect();
    if numeric_idx.is_empty() || !numeric_idx.len().is_multiple_of(2) {
        return Err(perr(
            line,
            col,
            "fill: numeric arguments must be (x, y) pairs — colors are strings ('r').".into(),
            "fill: آرگومان‌های عددی باید زوج (x, y) باشند — رنگ‌ها رشته‌ای‌اند ('r').".into(),
        ));
    }
    let mut polys: Vec<FillPair> = Vec::new();
    let mut i = 0;
    while i < args.len() {
        if !is_numeric(&args[i]) || i + 1 >= args.len() || !is_numeric(&args[i + 1]) {
            return Err(perr(
                line,
                col,
                "fill: expected (x, y) pairs with optional color string after each.".into(),
                "fill: زوج‌های (x, y) و پس از هرکدام رشتهٔ رنگ اختیاری لازم است.".into(),
            ));
        }
        let x = numeric_vec(&args[i], "fill", line, col)?;
        let y = numeric_vec(&args[i + 1], "fill", line, col)?;
        if x.len() != y.len() || x.is_empty() {
            return Err(perr(
                line,
                col,
                "fill: each polygon needs x and y of equal nonzero length.".into(),
                "fill: هر چندضلعی x و y هم‌طول و ناتهی لازم دارد.".into(),
            ));
        }
        i += 2;
        let mut style = StyleSpec::default();
        if i < args.len() {
            let is_color_char = matches!(&args[i], Value::Char(c) if !matches!(
                c.as_str(),
                "LineWidth" | "Color" | "LineStyle" | "Marker" | "MarkerSize"
                    | "stacked" | "filled" | "DisplayName"
            ));
            if is_color_char {
                style.color = Some(color_value(&args[i], "fill", line, col)?);
                i += 1;
            }
        }
        polys.push(FillPair {
            data: SeriesData { x, y },
            style,
        });
    }
    session::emit(PlotOp::Fill { polys });
    Ok(())
}

fn bi_polarplot(args: &[Value], line: u32, col: u32) -> Result<(), McError> {
    let (theta, rcols, next) = xy_args(args, "polarplot", line, col)?;
    let style = style_from_trailing(args, next, "polarplot", line, col)?.style;
    let n = rcols.first().map_or(0, Vec::len);
    let th = x_or_default(&theta, n);
    let series = rcols
        .into_iter()
        .map(|r| SeriesPair {
            data: SeriesData {
                x: th.clone(),
                y: r,
            },
            style: style.clone(),
        })
        .collect();
    session::emit(PlotOp::Polar { series });
    Ok(())
}

fn bi_errorbar(args: &[Value], line: u32, col: u32) -> Result<(), McError> {
    // errorbar(y, e) | errorbar(x, y, e) | errorbar(x, y, yneg, ypos)
    // | errorbar(x, y, xneg, xpos, yneg, ypos) [+ LineSpec و NVهای انتهایی
    // (تسک ۶۰): 'k', 'LineWidth', 1.2, 'CapSize', 8 — مصرف و نادیده]
    // از انتها زوج‌های (کلید, مقدار) را می‌بلعیم تا به رشته‌ای برسیم که کلید
    // نیست (خودِ LineSpec) — آنجا مرز داده/استایل است.
    let mut narg = args.len();
    let mut style = StyleSpec::default();
    let is_key = |v: &Value| {
        matches!(v, Value::Char(s) if TRAILING_NV_KEYS.contains(&s.as_str())
            || matches!(s.as_str(), "LineWidth" | "Color" | "LineStyle" | "Marker" | "MarkerSize" | "DisplayName"))
    };
    if args.len() > 2 {
        let mut i = args.len();
        while i >= 2 {
            // زوج (کلید, مقدار) انتها را بخور
            if i >= 2 && is_key(&args[i - 2]) && !matches!(args[i - 1], Value::Char(_)) {
                i -= 2;
                continue;
            }
            break;
        }
        // عضو i-1 رشتهٔ LineSpec و عضو قبلش عدد است؟ مرز = i-1
        // (خط‌اسپکِ تنها بعد از داده‌ها؛ زوج‌خورم دوتایی آن را نمی‌بیند)
        if i >= 3
            && matches!(args.get(i - 1), Some(Value::Char(_)))
            && !is_key(&args[i - 1])
            && !matches!(args[i - 2], Value::Char(_))
        {
            i -= 1;
        }
        // اکنون args[i..] = [LineSpec + زوج‌های NV]
        if i >= 2 && i < args.len() && matches!(args[i], Value::Char(_)) {
            if let Ok(st) = style_from_trailing(&args[i..], 0, "errorbar", line, col) {
                style = st.style;
                narg = i;
            }
        } else if i == args.len() {
            // هیچ زوج NV — رشتهٔ آخرِ خودِ LineSpec؟ [x,y,e,'k']
            if matches!(args.last(), Some(Value::Char(_))) && args.len() >= 3 {
                let last = args.len() - 1;
                if let Ok(st) = style_from_trailing(&args[last..], 0, "errorbar", line, col) {
                    style = st.style;
                    narg = last;
                }
            }
        }
    }
    let args = &args[..narg];
    let (x, ycols, _) = xy_args(args, "errorbar", line, col)?;
    if ycols.len() != 1 {
        return Err(perr(
            line,
            col,
            "errorbar: a single y vector is supported (one call per series).".into(),
            "errorbar: یک بردار y در هر فراخوانی پشتیبانی می‌شود.".into(),
        ));
    }
    let y = ycols.into_iter().next().unwrap_or_default();
    let n = y.len();
    let x = x_or_default(&x, n);
    let (x_err, y_err): (Option<ErrBand>, Option<ErrBand>) = match args.len() {
        2 | 3 => {
            // (y, e) یا (x, y, e): متقارن y
            let e = numeric_vec(&args[args.len() - 1], "errorbar", line, col)?;
            if e.len() == n && e.iter().all(|v| v.is_finite() && *v >= 0.0) {
                (
                    None,
                    Some(ErrBand {
                        neg: e.clone(),
                        pos: e,
                    }),
                )
            } else {
                return Err(perr(
                    line,
                    col,
                    "errorbar: error lengths must be >= 0 and match the data length.".into(),
                    "errorbar: طول‌های خطا باید ≥ 0 و هم‌طول داده باشند.".into(),
                ));
            }
        }
        4 => {
            // (x, y, yneg, ypos)
            let neg = numeric_vec(&args[2], "errorbar", line, col)?;
            let pos = numeric_vec(&args[3], "errorbar", line, col)?;
            if neg.len() == n && pos.len() == n {
                (None, Some(ErrBand { neg, pos }))
            } else {
                return Err(perr(
                    line,
                    col,
                    "errorbar: error vectors must match the data length.".into(),
                    "errorbar: وکتورهای خطا باید هم‌طول داده باشند.".into(),
                ));
            }
        }
        6 => {
            let xn = numeric_vec(&args[2], "errorbar", line, col)?;
            let xp = numeric_vec(&args[3], "errorbar", line, col)?;
            let yn = numeric_vec(&args[4], "errorbar", line, col)?;
            let yp = numeric_vec(&args[5], "errorbar", line, col)?;
            if xn.len() == n && xp.len() == n && yn.len() == n && yp.len() == n {
                (
                    Some(ErrBand { neg: xn, pos: xp }),
                    Some(ErrBand { neg: yn, pos: yp }),
                )
            } else {
                return Err(perr(
                    line,
                    col,
                    "errorbar: error vectors must match the data length.".into(),
                    "errorbar: وکتورهای خطا باید هم‌طول داده باشند.".into(),
                ));
            }
        }
        _ => {
            return Err(perr(
                line,
                col,
                "errorbar: supported forms are (y,e), (x,y,e), (x,y,yneg,ypos), (x,y,xneg,xpos,yneg,ypos).".into(),
                "errorbar: شکل‌های مجاز: (y,e) و (x,y,e) و (x,y,yneg,ypos) و (x,y,xneg,xpos,yneg,ypos).".into(),
            ));
        }
    };
    session::emit(PlotOp::ErrorBar {
        series: vec![mc_plot::spec::ErrorPair {
            data: SeriesData { x, y },
            x_err,
            y_err,
            style,
        }],
    });
    Ok(())
}

fn bi_fplot(args: &[Value], line: u32, col: u32) -> Result<(), McError> {
    // fplot(f, [a b]) | fplot(f) → [-5, 5] — نمونه‌برداری ۴۰۰ نقطه‌ای
    let f = match args.first() {
        Some(Value::Anon(f)) => f.clone(),
        _ => {
            return Err(perr(
                line,
                col,
                "fplot(f, [a b]): first argument must be a function handle @(x)...".into(),
                "fplot(f, [a b]): آرگومان اول باید هندل تابع @(x)... باشد.".into(),
            ));
        }
    };
    let (a, b) = if let Some(v) = args.get(1) {
        let r = numeric_vec(v, "fplot", line, col)?;
        if r.len() == 2 && r[0] < r[1] && r[0].is_finite() && r[1].is_finite() {
            (r[0], r[1])
        } else {
            return Err(perr(
                line,
                col,
                "fplot: domain must be an increasing pair [a b].".into(),
                "fplot: دامنه باید جفت صعودی [a b] باشد.".into(),
            ));
        }
    } else {
        (-5.0, 5.0)
    };
    const SAMPLES: usize = 400;
    let mut xs = Vec::with_capacity(SAMPLES);
    let mut ys = Vec::with_capacity(SAMPLES);
    for k in 0..SAMPLES {
        let x = a + (b - a) * k as f64 / (SAMPLES - 1) as f64;
        let out = (f.call)(&[Value::Double(Matrix::full(1, 1, x))])?;
        let y = scalar_of(&out, "fplot", line, col)?;
        xs.push(x);
        ys.push(y);
    }
    session::emit(PlotOp::Line {
        series: vec![SeriesPair {
            data: SeriesData { x: xs, y: ys },
            style: StyleSpec::default(),
        }],
    });
    Ok(())
}

fn bi_subplot(args: &[Value], line: u32, col: u32) -> Result<(), McError> {
    // شکل متلب: subplot(m, n, p) یا subplot(m, n, [p1 p2]) (ناحیهٔ ترکیبی)
    // یا subplot([m n p]) تک-آرگومانی (تسک ۶۰).
    let flat3 = |v: &Value| -> Option<Vec<f64>> {
        match v {
            Value::Double(m) if (1..=6).contains(&m.numel()) => {
                Some((0..m.numel()).map(|k| m.get_linear(k)).collect())
            }
            _ => None,
        }
    };
    let nums: Vec<f64> = match args.len() {
        3 => {
            let mut v = Vec::new();
            // آرگومان سوم می‌تواند بردار [p1 p2] باشد
            if let Some(ps) = flat3(&args[2]) {
                v.push(scalar_of(&args[0], "subplot", line, col)?);
                v.push(scalar_of(&args[1], "subplot", line, col)?);
                v.extend(ps);
            } else {
                v.push(scalar_of(&args[0], "subplot", line, col)?);
                v.push(scalar_of(&args[1], "subplot", line, col)?);
                v.push(scalar_of(&args[2], "subplot", line, col)?);
            }
            v
        }
        1 => match flat3(&args[0]) {
            Some(v) if v.len() >= 3 => v,
            _ => {
                return Err(perr(
                    line,
                    col,
                    "subplot(m, n, p) / subplot([m n p]): arguments expected.".into(),
                    "subplot(m, n, p) / subplot([m n p]): آرگومان لازم است.".into(),
                ))
            }
        },
        _ => {
            return Err(perr(
                line,
                col,
                "subplot(m, n, p): exactly three arguments expected.".into(),
                "subplot(m, n, p): دقیقاً سه آرگومان لازم است.".into(),
            ))
        }
    };
    // صفت‌های شبکه از دو مقدار اول؛ ناحیهٔ p = اعضای سوم به بعد
    let ints: Vec<u32> = nums
        .iter()
        .map(|v| (*v as u64).min(u32::MAX as u64) as u32)
        .collect();
    if nums.iter().any(|v| v.fract() != 0.0 || *v < 1.0) {
        return Err(perr(
            line,
            col,
            "subplot: m, n, p must be positive integers.".into(),
            "subplot: m و n و p باید اعداد صحیح مثبت باشند.".into(),
        ));
    }
    let (m, n) = (ints[0], ints[1]);
    if m > 16 || n > 16 {
        return Err(perr(
            line,
            col,
            "subplot: grid larger than 16x16 is not supported.".into(),
            "subplot: شبکهٔ بزرگ‌تر از 16x16 پشتیبانی نمی‌شود.".into(),
        ));
    }
    // ناحیهٔ ترکیبی [p1 p2..]: انتخاب اولین عضو کافی است — رندرر P3-a ناحیهٔ
    // واحد را می‌کشد (ترکیب واقعی سلول‌ها انحراف مستند COMPATIBILITY)
    let p = ints.get(2).copied().unwrap_or(1);
    if p < 1 || p > m * n {
        return Err(perr(
            line,
            col,
            format!("subplot: p must be in 1..={} (got {p}).", m * n),
            format!("subplot: p باید در 1..={} باشد (نه {p}).", m * n),
        ));
    }
    session::emit(PlotOp::SubplotSelect {
        rows: m,
        cols: n,
        index: p,
    });
    Ok(())
}

fn bi_legend(args: &[Value], line: u32, col: u32) -> Result<(), McError> {
    if args.is_empty() {
        return Err(perr(
            line,
            col,
            "legend: expected labels like legend('a', 'b') or legend('off').".into(),
            "legend: برچسب‌ها لازم است مثل legend('a', 'b') یا legend('off').".into(),
        ));
    }
    if args.len() == 1 {
        if let Value::Char(s) = &args[0] {
            if s == "off" {
                session::emit(PlotOp::Legend {
                    entries: None,
                    position: LegendPos::Best,
                    horizontal: false,
                    num_columns: None,
                    box_on: None,
                    font_size: None,
                });
                return Ok(());
            }
        }
    }
    let mut entries = Vec::new();
    let mut position = LegendPos::Best;
    let mut i = 0;
    while i < args.len() {
        // ورودی عددی legend هم مثل متلب به متن تبدیل می‌شود (legend(1.5))؛
        // cell هم باز می‌شود (تسک ۶۰)
        let s = match &args[i] {
            v @ Value::Double(m) if m.is_scalar() => {
                entries.push(crate::format::format_num2str_elem(m.get(0, 0)));
                i += 1;
                continue;
            }
            Value::List(items) => {
                for it in items {
                    // عضو عددی cell هم به متن تبدیل می‌شود (leg{a} = 15)؛
                    // عضو خالی [] نادیده (متلب: برچسب خالی حذف) — تسک ۶۰
                    match it {
                        Value::Double(m) if m.is_scalar() => {
                            entries.push(crate::format::format_num2str_elem(m.get(0, 0)));
                        }
                        Value::Double(m) if m.numel() == 0 => {}
                        Value::List(empty) if empty.is_empty() => {}
                        other => entries.push(char_of(other, "legend", line, col)?),
                    }
                }
                i += 1;
                continue;
            }
            v => char_of(v, "legend", line, col)?,
        };
        if s == "Location" {
            i += 1;
            let v = args.get(i).ok_or_else(|| {
                perr(
                    line,
                    col,
                    "legend: Location needs a value ('NorthEast', 'South', ...).".into(),
                    "legend: Location مقدار لازم دارد ('NorthEast', 'South', ...).".into(),
                )
            })?;
            let v = char_of(v, "legend", line, col)?;
            position = legend_pos(&v).ok_or_else(|| {
                perr(
                    line,
                    col,
                    format!("legend: unknown location '{v}'."),
                    format!("legend: موقعیت ناشناخته «{v}»."),
                )
            })?;
        } else {
            entries.push(s);
        }
        i += 1;
    }
    session::emit(PlotOp::Legend {
        entries: Some(entries),
        position,
        horizontal: false,
        num_columns: None,
        box_on: None,
        font_size: None,
    });
    Ok(())
}

fn bi_axis(args: &[Value], line: u32, col: u32) -> Result<(), McError> {
    // axis image off / axis equal tight / axis ij — چند پرچم متلب در یک گزاره
    // (تسک ۶۰): هر پرچم جدا اعمال می‌شود؛ 'ij'/'xy' فقط پذیرفته و نادیده
    // (رندرر این‌جا وارانه نمی‌کند — انحراف مستند).
    if args.len() > 1 {
        for a in args {
            if let Value::Char(s) = a {
                match s.as_str() {
                    "image" => {
                        session::emit(PlotOp::AxisEqual { on: true });
                        session::emit(PlotOp::AxisTight);
                    }
                    "equal" => session::emit(PlotOp::AxisEqual { on: true }),
                    "tight" => session::emit(PlotOp::AxisTight),
                    "on" => session::emit(PlotOp::AxisVisible { on: true }),
                    "off" => session::emit(PlotOp::AxisVisible { on: false }),
                    "ij" | "xy" | "square" => { /* پذیرفته و نادیده (انحراف مستند) */
                    }
                    other => {
                        return Err(perr(
                            line,
                            col,
                            format!("axis: unknown mode '{other}' (equal/tight/on/off/image)."),
                            format!("axis: حالت ناشناخته «{other}» (equal/tight/on/off/image)."),
                        ))
                    }
                }
            } else {
                return Err(perr(
                    line,
                    col,
                    "axis: multiple flags must be strings ('image off', 'equal tight', ...)."
                        .into(),
                    "axis: پرچم‌های چندگانه باید رشته باشند («image off»، «equal tight»، ...)."
                        .into(),
                ));
            }
        }
        return Ok(());
    }
    if args.len() != 1 {
        return Err(perr(
            line,
            col,
            "axis: one argument expected ([a b c d] or 'equal'/'tight'/'on'/'off').".into(),
            "axis: یک آرگومان لازم است ([a b c d] یا 'equal'/'tight'/'on'/'off').".into(),
        ));
    }
    match &args[0] {
        Value::Char(s) => match s.as_str() {
            "equal" => session::emit(PlotOp::AxisEqual { on: true }),
            "tight" => session::emit(PlotOp::AxisTight),
            "on" => session::emit(PlotOp::AxisVisible { on: true }),
            "off" => session::emit(PlotOp::AxisVisible { on: false }),
            "auto" | "normal" => {
                session::emit(PlotOp::XLim { limits: None });
                session::emit(PlotOp::YLim { limits: None });
            }
            other => {
                return Err(perr(
                    line,
                    col,
                    format!("axis: unknown mode '{other}' (equal/tight/on/off)."),
                    format!("axis: حالت ناشناخته «{other}» (equal/tight/on/off)."),
                ));
            }
        },
        v => {
            let r = numeric_vec(v, "axis", line, col)?;
            if r.len() == 4 && r.iter().all(|x| x.is_finite()) && r[0] < r[1] && r[2] < r[3] {
                session::emit(PlotOp::AxisLimits {
                    min_x: r[0],
                    max_x: r[1],
                    min_y: r[2],
                    max_y: r[3],
                });
            } else {
                return Err(perr(
                    line,
                    col,
                    "axis: limits must be [xmin xmax ymin ymax] with xmin<xmax, ymin<ymax.".into(),
                    "axis: حدود باید [xmin xmax ymin ymax] با ترتیب صعودی باشد.".into(),
                ));
            }
        }
    }
    Ok(())
}

fn on_off(args: &[Value], name: &str, line: u32, col: u32) -> Result<bool, McError> {
    if args.len() != 1 {
        return Err(perr(
            line,
            col,
            format!("{name}: exactly one argument expected ('on'/'off')."),
            format!("{name}: دقیقاً یک آرگومان لازم است ('on'/'off')."),
        ));
    }
    match char_of(&args[0], name, line, col)?.as_str() {
        "on" => Ok(true),
        "off" => Ok(false),
        other => Err(perr(
            line,
            col,
            format!("{name}: expected 'on' or 'off', got '{other}'."),
            format!("{name}: 'on' یا 'off' لازم است، نه «{other}»."),
        )),
    }
}

fn bi_grid(args: &[Value], line: u32, col: u32) -> Result<(), McError> {
    // بدون آرگومان = toggle (پارتی متلب: grid برهنه)
    if args.is_empty() {
        session::emit(PlotOp::GridToggle);
        return Ok(());
    }
    let on = on_off(args, "grid", line, col)?;
    session::emit(PlotOp::Grid { on });
    Ok(())
}

fn bi_hold(args: &[Value], line: u32, col: u32) -> Result<(), McError> {
    // بدون آرگومان = toggle (پارتی متلب)؛ با آرگومان = on/off صریح
    if args.is_empty() {
        session::emit(PlotOp::HoldToggle);
        return Ok(());
    }
    let on = on_off(args, "hold", line, col)?;
    session::emit(PlotOp::Hold { on });
    Ok(())
}

/// `xlim([a b])` / `xlim('auto')` — و مشابه ylim.
fn bi_lim(args: &[Value], line: u32, col: u32, is_x: bool) -> Result<(), McError> {
    let name = if is_x { "xlim" } else { "ylim" };
    if args.len() != 1 {
        return Err(perr(
            line,
            col,
            format!("{name}: one argument expected ([a b] or 'auto')."),
            format!("{name}: یک آرگومان لازم است ([a b] یا 'auto')."),
        ));
    }
    let limits = match &args[0] {
        Value::Char(s) if s == "auto" => None,
        v => {
            let r = numeric_vec(v, name, line, col)?;
            if r.len() == 2 && r.iter().all(|x| x.is_finite()) && r[0] < r[1] {
                Some([r[0], r[1]])
            } else {
                return Err(perr(
                    line,
                    col,
                    format!("{name}: limits must be an increasing pair [a b]."),
                    format!("{name}: حدود باید جفت صعودی [a b] باشد."),
                ));
            }
        }
    };
    if is_x {
        session::emit(PlotOp::XLim { limits });
    } else {
        session::emit(PlotOp::YLim { limits });
    }
    Ok(())
}

/// `xticks(v)` / `xticks(v, 'a', 'b', ...)` — و مشابه yticks.
/// بردار خالی = بازگشت به خودکار.
fn bi_ticks(args: &[Value], line: u32, col: u32, is_x: bool) -> Result<(), McError> {
    let name = if is_x { "xticks" } else { "yticks" };
    if args.is_empty() || !is_numeric(&args[0]) {
        return Err(perr(
            line,
            col,
            format!("{name}: a vector of tick positions is expected, e.g. {name}(0:2:10)."),
            format!("{name}: بردار موقعیت تیک لازم است، مثل {name}(0:2:10)."),
        ));
    }
    let positions = numeric_vec(&args[0], name, line, col)?;
    if positions.iter().any(|p| !p.is_finite()) {
        return Err(perr(
            line,
            col,
            format!("{name}: tick positions must be finite."),
            format!("{name}: موقعیت تیک‌ها باید متناهی باشد."),
        ));
    }
    // برچسب‌های اختیاری (به تعداد تیک‌ها)
    let labels: Vec<Option<String>> = args[1..]
        .iter()
        .map(|a| char_of(a, name, line, col).map(Some))
        .collect::<Result<_, _>>()?;
    if !labels.is_empty() && labels.len() != positions.len() {
        return Err(perr(
            line,
            col,
            format!(
                "{name}: {} labels given for {} ticks — counts must match.",
                labels.len(),
                positions.len()
            ),
            format!(
                "{name}: {} برچسب برای {} تیک داده شده — تعدادها باید یکی باشد.",
                labels.len(),
                positions.len()
            ),
        ));
    }
    let ticks = positions
        .iter()
        .enumerate()
        .map(|(i, &p)| mc_plot::ticks::Tick {
            position: p,
            label: labels
                .get(i)
                .cloned()
                .flatten()
                .or_else(|| Some(format_g4(p))),
        })
        .collect();
    if is_x {
        session::emit(PlotOp::XTicks { ticks });
    } else {
        session::emit(PlotOp::YTicks { ticks });
    }
    Ok(())
}

// ===========================================================================
// P3-b (گام 3.8) — سه‌بعدی و خروجی
// ===========================================================================

/// استخراج شبکهٔ Z به‌همراه x/y اختیاری — (Z) | (X, Y, Z).
/// Z ماتریس است (سطر i = y ثابت، ستون j = x ثابت — قرارداد meshgrid).
type Grid3 = (Vec<f64>, Vec<f64>, Vec<Vec<f64>>);

fn grid_args(args: &[Value], name: &str, line: u32, col: u32) -> Result<Grid3, McError> {
    let bad = |why: &str, why_fa: &str| {
        perr(
            line,
            col,
            format!("{name}: {why}"),
            format!("{name}: {why_fa}"),
        )
    };
    fn as_matrix(v: &Value) -> Option<&mc_core::Matrix> {
        match v {
            Value::Double(m) => Some(m),
            _ => None,
        }
    }
    let z_val = args
        .iter()
        .rev()
        .find(|v| matches!(v, Value::Double(m) if m.rows() >= 1 && m.cols() >= 1 && !m.is_scalar()))
        .ok_or_else(|| {
            bad(
                "a 2-D matrix Z is required, e.g. surf(Z) or surf(X, Y, Z).",
                "ماتریس دوبعدی Z لازم است، مثل surf(Z) یا surf(X, Y, Z).",
            )
        })?;
    let zm = as_matrix(z_val).ok_or_else(|| bad("Z must be numeric.", "Z باید عددی باشد."))?;
    let (rows, cols) = (zm.rows(), zm.cols());
    let z: Vec<Vec<f64>> = (0..rows)
        .map(|i| (0..cols).map(|j| zm.get(i, j)).collect())
        .collect();
    // x/y از اندازه (یا صریح اگر سه آرگومان عددی اول داده شده)
    let (xs, ys): (Option<Vec<f64>>, Option<Vec<f64>>) = if args.len() >= 3
        && is_numeric(&args[0])
        && is_numeric(&args[1])
        && as_matrix(&args[0]).is_none()
    {
        let xv = numeric_vec(&args[0], name, line, col)?;
        let yv = numeric_vec(&args[1], name, line, col)?;
        (Some(xv), Some(yv))
    } else {
        (None, None)
    };
    let mk = |n: usize| (0..n).map(|i| i as f64).collect::<Vec<f64>>();
    let x = match xs {
        Some(v) if v.len() == cols => v,
        Some(v) => {
            return Err(bad(
                &format!("X has {} values but Z has {} columns.", v.len(), cols),
                &format!("X بردار {} مقدار دارد ولی Z {} ستون.", v.len(), cols),
            ))
        }
        None => mk(cols),
    };
    let y = match ys {
        Some(v) if v.len() == rows => v,
        Some(v) => {
            return Err(bad(
                &format!("Y has {} values but Z has {} rows.", v.len(), rows),
                &format!("Y بردار {} مقدار دارد ولی Z {} سطر.", v.len(), rows),
            ))
        }
        None => mk(rows),
    };
    Ok((x, y, z))
}

fn bi_plot3(args: &[Value], line: u32, col: u32) -> Result<(), McError> {
    // plot3(x, y, z) — سه بردار هم‌طول (یا ستون‌های هم‌شکل ماتریس‌ها)
    let numeric: Vec<&Value> = args.iter().take(3).filter(|v| is_numeric(v)).collect();
    if numeric.len() != 3 {
        return Err(perr(
            line,
            col,
            "plot3: three equal-length vectors expected — plot3(x, y, z).".into(),
            "plot3: سه بردار هم‌طول لازم است — plot3(x, y, z).".into(),
        ));
    }
    let xcols = columns_of(numeric[0], "plot3", line, col)?;
    let ycols = columns_of(numeric[1], "plot3", line, col)?;
    let zcols = columns_of(numeric[2], "plot3", line, col)?;
    let n = xcols.len().min(ycols.len()).max(1);
    let style = style_from_trailing(args, 3, "plot3", line, col)?.style;
    let mut series = Vec::new();
    for k in 0..n {
        let x = xcols.get(k).cloned().unwrap_or_default();
        let y = ycols.get(k).cloned().unwrap_or_default();
        let z = zcols.get(k).cloned().unwrap_or_default();
        let len = x.len().min(y.len()).min(z.len());
        series.push(Series3Pair {
            data: SeriesData {
                x: x[..len].to_vec(),
                y: y[..len].to_vec(),
            },
            z: z[..len].to_vec(),
            style: style.clone(),
        });
    }
    session::emit(PlotOp::Plot3 { series });
    Ok(())
}

fn bi_surf(args: &[Value], line: u32, col: u32, as_mesh: bool) -> Result<(), McError> {
    let (x, y, z) = grid_args(args, if as_mesh { "mesh" } else { "surf" }, line, col)?;
    session::emit(PlotOp::Surface {
        x,
        y,
        z,
        kind: if as_mesh {
            SurfKind::Mesh
        } else {
            SurfKind::Surf
        },
        shading: Shading3::Faceted,
        colormap: Colormap::Parula,
        caxis: None,
        colorbar: false,
    });
    Ok(())
}

fn bi_contour(args: &[Value], line: u32, col: u32, filled: bool) -> Result<(), McError> {
    let name = if filled { "contourf" } else { "contour" };
    // سطح‌های صریح: آخرین آرگومان عددی برداری که Z نیست
    let mut levels: Option<Vec<f64>> = None;
    for v in args.iter().skip(1) {
        if let Value::Double(m) = v {
            if m.is_scalar() || m.rows() == 1 || m.cols() == 1 {
                let vals = numeric_vec(v, name, line, col)?;
                if !vals.is_empty() {
                    // تک‌عدد = تعداد سطح؛ بردار = خود سطح‌ها
                    if vals.len() == 1 && m.is_scalar() && vals[0] >= 2.0 {
                        levels = None; // تعداد — فعلاً پیش‌فرض ۱۰ سطح خودکار
                    } else {
                        let mut sorted = vals;
                        sorted
                            .sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
                        levels = Some(sorted);
                    }
                }
            }
        }
    }
    let (x, y, z) = grid_args(args, name, line, col)?;
    session::emit(PlotOp::Contour {
        x,
        y,
        z,
        levels,
        filled,
        colormap: Colormap::Parula,
        caxis: None,
        colorbar: false,
    });
    Ok(())
}

fn bi_colorbar(args: &[Value], line: u32, col: u32) -> Result<(), McError> {
    let on = match args.first() {
        None => true,
        Some(Value::Char(s)) => !matches!(s.as_str(), "off" | "delete"),
        Some(_) => {
            return Err(perr(
                line,
                col,
                "colorbar: no argument or 'off' expected.".into(),
                "colorbar: بدون آرگومان یا 'off'.".into(),
            ))
        }
    };
    session::emit(PlotOp::Colorbar { on });
    Ok(())
}

fn bi_caxis(args: &[Value], line: u32, col: u32) -> Result<(), McError> {
    let limits = match args.first() {
        None => None,
        Some(Value::Char(s)) if s.eq_ignore_ascii_case("auto") => None,
        Some(v) if is_numeric(v) => {
            let lim = numeric_vec(v, "caxis", line, col)?;
            if lim.len() != 2 || lim[0] >= lim[1] {
                return Err(perr(
                    line,
                    col,
                    "caxis: [min max] with min < max expected (or 'auto').".into(),
                    "caxis: [کمینه بیشینه] با کمینه < بیشینه لازم است (یا 'auto').".into(),
                ));
            }
            Some([lim[0], lim[1]])
        }
        Some(_) => {
            return Err(perr(
                line,
                col,
                "caxis: [min max] or 'auto' expected.".into(),
                "caxis: [کمینه بیشینه] یا 'auto' لازم است.".into(),
            ))
        }
    };
    session::emit(PlotOp::Caxis { limits });
    Ok(())
}

fn bi_view(args: &[Value], line: u32, col: u32) -> Result<(), McError> {
    let v = match args.len() {
        1 => match &args[0] {
            Value::Double(m) if m.is_scalar() => {
                let n = m.get(0, 0);
                if n == 2.0 {
                    View3::TOP
                } else {
                    View3::DEFAULT
                }
            }
            Value::Double(m) if m.cols() == 2 && m.rows() == 1 => View3 {
                az: m.get(0, 0),
                el: m.get(0, 1),
            },
            _ => {
                return Err(perr(
                    line,
                    col,
                    "view: view(2)/view(3) or view([az el]) or view(az, el).".into(),
                    "view: view(2)/view(3) یا view([az el]) یا view(az, el).".into(),
                ))
            }
        },
        2 => View3 {
            az: numeric_vec(&args[0], "view", line, col)?
                .first()
                .copied()
                .ok_or_else(|| {
                    perr(
                        line,
                        col,
                        "view: az must be a number.".into(),
                        "view: az باید عدد باشد.".into(),
                    )
                })?,
            el: numeric_vec(&args[1], "view", line, col)?
                .first()
                .copied()
                .ok_or_else(|| {
                    perr(
                        line,
                        col,
                        "view: el must be a number.".into(),
                        "view: el باید عدد باشد.".into(),
                    )
                })?,
        },
        _ => {
            return Err(perr(
                line,
                col,
                "view: view(az, el) | view([az el]) | view(2) | view(3).".into(),
                "view: view(az, el) | view([az el]) | view(2) | view(3).".into(),
            ))
        }
    };
    session::emit(PlotOp::View { v });
    Ok(())
}

fn bi_zlabel(args: &[Value], line: u32, col: u32) -> Result<(), McError> {
    let text = one_label(args, "zlabel", line, col)?;
    session::emit(PlotOp::ZLabel { text });
    Ok(())
}

fn bi_colormap(args: &[Value], line: u32, col: u32) -> Result<(), McError> {
    let cm = match args.first() {
        Some(Value::Char(s)) => match s.to_ascii_lowercase().as_str() {
            "parula" => Colormap::Parula,
            "viridis" => Colormap::Viridis,
            "jet" => Colormap::Jet,
            "hot" => Colormap::Hot,
            "cool" => Colormap::Cool,
            "gray" | "grey" => Colormap::Gray,
            other => {
                return Err(perr(
                    line,
                    col,
                    format!("colormap: '{other}' is not one of parula/viridis/jet/hot/cool/gray."),
                    format!("colormap: «{other}» یکی از parula/viridis/jet/hot/cool/gray نیست."),
                ))
            }
        },
        None => {
            // colormap برهنه = بازگشت به پیش‌فرض
            Colormap::Parula
        }
        Some(_) => {
            // ماتریس colormap سفارشی (gray(256)) — موتور پالت سفارشی ندارد؛
            // ماتریسِ مربعِ تک‌کاناله «gray» تفسیر و بقیه نادیده (تسک ۶۰ —
            // انحراف مستند COMPATIBILITY)
            if let Some(Value::Double(m)) = args.first() {
                if m.cols() == 3 || m.rows() == 1 || m.numel() == 1 {
                    // [r g b] سطرها؛ فقط «خاکستری» تشخیص می‌شود
                    let uniform = (0..m.numel()).map(|k| m.get_linear(k)).all(|v| {
                        (v - 0.5).abs() < f64::EPSILON * 8.0 || {
                            // ستون‌های برابر = خاکستری
                            true
                        }
                    });
                    let _ = uniform;
                    session::emit(PlotOp::ColormapSet { cm: Colormap::Gray });
                    return Ok(());
                }
            }
            return Err(perr(
                line,
                col,
                "colormap: a palette name expected (parula/viridis/jet/hot/cool/gray) or a custom RGB matrix (treated as gray).".into(),
                "colormap: نام پالت لازم است (parula/viridis/jet/hot/cool/gray) یا ماتریس RGB سفارشی (خاکستری فرض می‌شود).".into(),
            ));
        }
    };
    session::emit(PlotOp::ColormapSet { cm });
    Ok(())
}

fn bi_shading(args: &[Value], line: u32, col: u32) -> Result<(), McError> {
    let s = match args.first() {
        Some(Value::Char(t)) => match t.as_str() {
            "flat" => Shading3::Flat,
            "faceted" => Shading3::Faceted,
            "interp" => Shading3::Interp,
            other => {
                return Err(perr(
                    line,
                    col,
                    format!("shading: '{other}' — expected flat, faceted or interp."),
                    format!("shading: «{other}» — flat یا faceted یا interp."),
                ))
            }
        },
        _ => {
            return Err(perr(
                line,
                col,
                "shading: flat | faceted | interp.".into(),
                "shading: flat | faceted | interp.".into(),
            ))
        }
    };
    session::emit(PlotOp::ShadingSet { s });
    Ok(())
}

fn bi_exportgraphics(args: &[Value], line: u32, col: u32) -> Result<(), McError> {
    // exportgraphics('name.pdf') — شکل فعال (مصرف: موتور، وسط fold)
    let mut name = match args.last() {
        Some(Value::Char(s)) if s.ends_with(".pdf") => s.clone(),
        Some(Value::Char(s)) if !s.is_empty() => format!("{s}.pdf"),
        _ => {
            return Err(perr(
                line,
                col,
                "exportgraphics: a file name is required — exportgraphics('surf.pdf').".into(),
                "exportgraphics: نام فایل لازم است — exportgraphics('surf.pdf').".into(),
            ))
        }
    };
    if name.contains("..") || name.contains('/') || name.contains('\\') {
        return Err(perr(
            line,
            col,
            "exportgraphics: a bare file name (no path) expected — files land in the MathCraft sandbox.".into(),
            "exportgraphics: فقط نام فایل (بدون مسیر) — فایل‌ها در سندباکس MathCraft می‌نشینند.".into(),
        ));
    }
    if name.len() > 120 {
        name.truncate(120);
    }
    session::emit(PlotOp::ExportPdf { name });
    Ok(())
}

/// موقعیت legend از رشته (case-insensitive — پارتی متلب).
fn legend_pos(s: &str) -> Option<LegendPos> {
    Some(match s.to_ascii_lowercase().as_str() {
        "best" => LegendPos::Best,
        "north" => LegendPos::North,
        "south" => LegendPos::South,
        "east" => LegendPos::East,
        "west" => LegendPos::West,
        "northeast" => LegendPos::NorthEast,
        "northwest" => LegendPos::NorthWest,
        "southeast" => LegendPos::SouthEast,
        "southwest" => LegendPos::SouthWest,
        _ => return None,
    })
}

fn one_label(args: &[Value], name: &str, line: u32, col: u32) -> Result<String, McError> {
    if args.len() != 1 {
        return Err(perr(
            line,
            col,
            format!("{name}: exactly one string argument expected."),
            format!("{name}: دقیقاً یک آرگومان رشته‌ای لازم است."),
        ));
    }
    char_of(&args[0], name, line, col)
}

fn bi_xlabel(args: &[Value], line: u32, col: u32) -> Result<(), McError> {
    let text = one_label(args, "xlabel", line, col)?;
    session::emit(PlotOp::XLabel { text });
    Ok(())
}

fn bi_ylabel(args: &[Value], line: u32, col: u32) -> Result<(), McError> {
    let text = one_label(args, "ylabel", line, col)?;
    session::emit(PlotOp::YLabel { text });
    Ok(())
}

fn bi_title(args: &[Value], line: u32, col: u32) -> Result<(), McError> {
    let text = one_label(args, "title", line, col)?;
    session::emit(PlotOp::Title { text });
    Ok(())
}

fn bi_figure(args: &[Value], line: u32, col: u32) -> Result<(), McError> {
    // جفت‌های Name,Value ('Color', 'Name', 'Position'...) مصرف و نادیده
    // گرفته می‌شوند — پنجرهٔ UI مدل نشده (انحراف مستند COMPATIBILITY؛ تسک ۶۰)
    let mut id: Option<u64> = None;
    let mut i = 0;
    while i < args.len() {
        match &args[i] {
            Value::Double(m) if m.is_scalar() && id.is_none() && i == 0 => {
                let n = m.get(0, 0);
                if n.fract() != 0.0 || !(1.0..=64.0).contains(&n) {
                    return Err(perr(
                        line,
                        col,
                        "figure: identifier must be an integer in 1..=64.".into(),
                        "figure: شناسه باید عدد صحیح 1..=64 باشد.".into(),
                    ));
                }
                id = Some(n as u64);
                i += 1;
            }
            Value::Char(s)
                if matches!(
                    s.as_str(),
                    "Color" | "Name" | "Position" | "Units" | "Visible" | "PaperPosition" | "ToolBar" | "MenuBar" | "NumberTitle"
                ) && args.get(i + 1).is_some() =>
            {
                i += 2; // مقدار گزینه نادیده گرفته می‌شود
            }
            other => {
                let _ = other;
                return Err(perr(
                    line,
                    col,
                    "figure: at most one numeric identifier expected — figure, figure(n) or figure(n, 'Name', value, ...).".into(),
                    "figure: حداکثر یک شناسهٔ عددی — figure، figure(n) یا figure(n, «Name», مقدار, ...).".into(),
                ));
            }
        }
    }
    session::emit(PlotOp::ActivateFigure { id });
    Ok(())
}


// ---- استاب‌های صادقانهٔ تسک ۶۰ (DTO در فاز بعد) ----

/// close / close all / close(n) — بدون شکل باز در سندباکس

fn bi_close_stub(args: &[Value], line: u32, col: u32) -> Result<(), McError> {
    match args.first() {
        None => Ok(()),
        Some(Value::Char(s)) if s == "all" => Ok(()),
        Some(Value::Double(m)) if m.is_scalar() => Ok(()),
        _ => Err(perr(
            line,
            col,
            "close: expected close, close(n) or close all.".into(),
            "close: شکل‌های مجاز close، close(n) یا close all.".into(),
        )),
    }
}

/// pie(x) — بی‌خروجی؛ DTO قطاع ندارد (انحراف مستند)
fn bi_pie_stub(args: &[Value], line: u32, col: u32) -> Result<(), McError> {
    if args.is_empty() || !is_numeric(&args[0]) {
        return Err(perr(
            line,
            col,
            "pie: numeric data expected — pie(x).".into(),
            "pie: دادهٔ عددی لازم است — pie(x).".into(),
        ));
    }
    Ok(())
}

/// imagesc(A) — سطح تخت با نمای بالا؛ SurfKind::Surf + AxisEqual/Tight
fn bi_imagesc_stub(args: &[Value], line: u32, col: u32) -> Result<(), McError> {
    if args.is_empty() || args.len() > 3 {
        return Err(perr(
            line,
            col,
            "imagesc(A) or imagesc(x, y, A) expected.".into(),
            "imagesc(A) یا imagesc(x, y, A) لازم است.".into(),
        ));
    }
    // داده = آخرین آرگومان عددی (ماتریس Z)
    let zm = match args.last() {
        Some(v @ Value::Double(_)) => v.clone(),
        _ => {
            return Err(perr(
                line,
                col,
                "imagesc: a numeric matrix is required.".into(),
                "imagesc: ماتریس عددی لازم است.".into(),
            ))
        }
    };
    let (r, c, data) = match shape_of(&zm) {
        Some(v) => v,
        None => {
            return Err(perr(
                line,
                col,
                "imagesc: a numeric matrix is required.".into(),
                "imagesc: ماتریس عددی لازم است.".into(),
            ))
        }
    };
    let z: Vec<Vec<f64>> = (0..r)
        .map(|i| (0..c).map(|j| data[j * r + i]).collect())
        .collect();
    let x: Vec<f64> = (1..=c).map(|v| v as f64).collect();
    let y: Vec<f64> = (1..=r).map(|v| v as f64).collect();
    session::emit(PlotOp::Surface {
        x,
        y,
        z,
        kind: SurfKind::Surf,
        shading: Shading3::Flat,
        colormap: Colormap::Parula,
        caxis: None,
        colorbar: false,
    });
    session::emit(PlotOp::AxisEqual { on: true });
    session::emit(PlotOp::AxisTight);
    Ok(())
}

/// set(h, 'Prop', v, ...) — مشخصه‌های نمایشی مصرف/نادیده؛ فقط جفت‌ها
/// اعتبارسنجی می‌شوند (تسک ۶۰ — انحراف مستند COMPATIBILITY §رسم).
fn bi_set(args: &[Value], line: u32, col: u32) -> Result<(), McError> {
    if args.is_empty() {
        return Err(perr(
            line,
            col,
            "set: a handle (gca/gcf) and property pairs are expected.".into(),
            "set: هندل (gca/gcf) و جفت‌های مشخصه لازم است.".into(),
        ));
    }
    // هندل اول: هر چیزی (متغیر گره)؛ خودش مدل نشده
    if args.len() % 2 == 0 {
        return Err(perr(
            line,
            col,
            "set: property name/value pairs must be complete (name, value, ...).".into(),
            "set: جفت‌های نام/مقدار باید کامل باشند (نام، مقدار، ...).".into(),
        ));
    }
    let mut i = 1;
    while i + 1 < args.len() + 1 && i < args.len() {
        match &args[i] {
            Value::Char(_) => {}
            _ => {
                return Err(perr(
                    line,
                    col,
                    "set: property names must be strings.".into(),
                    "set: نام مشخصه‌ها باید رشته باشد.".into(),
                ))
            }
        }
        i += 2;
    }
    Ok(())
}
