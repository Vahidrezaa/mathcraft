//! توابع رسم گزاره‌ای (ROADMAP 3.2 — P3-a؛ گسترش 3.5).

use mc_core::{ids, Matrix, McError, Value};
use mc_plot::histogram::{self, HistNorm};
use mc_plot::linespec;
use mc_plot::session;
use mc_plot::spec::DashSpec;
use mc_plot::spec::{
    Colormap, ErrBand, FillPair, HAlign, LabelStyle, LabelTarget, LegendPos, PlotColorSpec, PlotOp,
    Series3Pair, SeriesData, SeriesPair, Shading3, StyleSpec, SurfKind, TextSpec, VAlign, View3,
};

/// نام‌های گزاره‌ای رسم — الگوی dict در exec_stmt (تقدم: متغیر/تابع کاربر).
<<<<<<< HEAD
pub const PLOT_STATEMENT_FNS: [&str; 61] = [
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
    "box",
    "text",
    "clf",
    "close",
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
<<<<<<< HEAD
        "xticklabels" => bi_ticklabels(args, line, col, true),
        "yticklabels" => bi_ticklabels(args, line, col, false),
        "box" => bi_box(args, line, col),
        "text" => bi_text(args, line, col),
        "clf" => {
            if !args.is_empty() {
                return Err(perr(
                    line,
                    col,
                    "clf: no argument expected (clf or clf('reset')).".into(),
                    "clf: آرگومان لازم نیست (clf یا clf('reset')).".into(),
                ));
            }
            session::emit(PlotOp::Clf);
            Ok(())
        }
        "close" => bi_close(args, line, col),
        "xline" => bi_const_line(args, true, line, col),
        "yline" => bi_const_line(args, false, line, col),
        "pie" => bi_pie(args, line, col),
        "line" => bi_plot(args, line, col),
        "hist" => bi_histogram(args, line, col),
        "compass" => bi_compass(args, line, col),
        "feather" => bi_feather(args, line, col),
        "rose" => bi_rose(args, line, col),
        "rectangle" => bi_rectangle(args, line, col),
        "yyaxis" => bi_yyaxis(args, line, col),
        "polar" => bi_polar_alias(args, line, col),
=======
        // ---- تسک ۶۰: گزاره‌های مکمل — صدای صادقانه برای آنهایی که آپ ندارند ----
        "close" => bi_close_stub(args, line, col),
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
>>>>>>> d5e2964 (feat(task60): input in call_named (assign + expr), plot statement fns close/box/text/xline/yline/pie/sgtitle/saveas/imagesc/boxplot/yyaxis/polar/hist/line/compass/feather/rose/rectangle (existing ops + honest stubs))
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
                "MarkerEdgeColor" => {
                    i += 1;
                    let c = args.get(i).ok_or_else(|| {
                        perr(
                            line,
                            col,
                            "MarkerEdgeColor needs a value ('r', 'auto' or [r g b]).".into(),
                            "MarkerEdgeColor مقدار لازم دارد ('r'، 'auto' یا [r g b]).".into(),
                        )
                    })?;
                    style.marker_edge_color =
                        marker_color_value(c, name, line, col, "MarkerEdgeColor")?;
                }
                "MarkerFaceColor" => {
                    i += 1;
                    let c = args.get(i).ok_or_else(|| {
                        perr(
                            line,
                            col,
                            "MarkerFaceColor needs a value ('r', 'none', 'auto' or [r g b])."
                                .into(),
                            "MarkerFaceColor مقدار لازم دارد ('r'، 'none'، 'auto' یا [r g b])."
                                .into(),
                        )
                    })?;
                    style.marker_face_color =
                        marker_color_value(c, name, line, col, "MarkerFaceColor")?;
                }
                "MarkerEdgeWidth" => {
                    i += 1;
                    let w = args
                        .get(i)
                        .and_then(|v| scalar_of(v, name, line, col).ok())
                        .ok_or_else(|| {
                            perr(
                                line,
                                col,
                                "MarkerEdgeWidth needs a positive number.".into(),
                                "MarkerEdgeWidth عددی مثبت لازم دارد.".into(),
                            )
                        })?;
                    if !(w.is_finite() && w > 0.0) {
                        return Err(perr(
                            line,
                            col,
                            "MarkerEdgeWidth must be a positive finite number.".into(),
                            "MarkerEdgeWidth باید عددی مثبت و متناهی باشد.".into(),
                        ));
                    }
                    style.marker_edge_width = Some(w as f32);
                }
                "stacked" => stacked = true,
                // 'filled' — پرکردن مارکر با رنگ خط (پارتی متلب)
                "filled" => style.filled = true,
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
            _ => {
                return Err(perr(
                    line,
                    col,
                    format!("{name}: trailing arguments must be a style string or options."),
                    format!("{name}: آرگومان‌های انتهایی باید رشتهٔ استایل یا گزینه باشند."),
                ));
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

/// رنگ مارکر: مثل [`color_value`]، به‌علاوهٔ `'none'` (بدون رنگ) و
/// `'auto'` (None = ارث از رنگ خط / سیکل رنگ).
fn marker_color_value(
    v: &Value,
    name: &str,
    line: u32,
    col: u32,
    prop: &str,
) -> Result<Option<PlotColorSpec>, McError> {
    if let Value::Char(s) = v {
        match s.as_str() {
            "none" => return Ok(None),
            "auto" => return Ok(None),
            _ => {}
        }
    }
    color_value(v, name, line, col).map(Some).map_err(|e| {
        McError::new(
            e.id.as_str(),
            line,
            col,
            format!("{name}: {prop} — {}", e.message_en),
            format!("{name}: {prop} — {}", e.message_fa),
        )
    })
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
                "MarkerFaceColor" => {
                    i += 1;
                    let c = args.get(i).ok_or_else(|| {
                        perr(
                            line,
                            col,
                            format!("{name}: MarkerFaceColor needs a value."),
                            format!("{name}: MarkerFaceColor مقدار لازم دارد."),
                        )
                    })?;
                    global.marker_face_color =
                        marker_color_value(c, name, line, col, "MarkerFaceColor")?;
                }
                "MarkerEdgeColor" => {
                    i += 1;
                    let c = args.get(i).ok_or_else(|| {
                        perr(
                            line,
                            col,
                            format!("{name}: MarkerEdgeColor needs a value."),
                            format!("{name}: MarkerEdgeColor مقدار لازم دارد."),
                        )
                    })?;
                    global.marker_edge_color =
                        marker_color_value(c, name, line, col, "MarkerEdgeColor")?;
                }
                "MarkerEdgeWidth" => {
                    i += 1;
                    let w = args
                        .get(i)
                        .and_then(|v| scalar_of(v, name, line, col).ok())
                        .ok_or_else(|| {
                            perr(
                                line,
                                col,
                                format!("{name}: MarkerEdgeWidth needs a positive number."),
                                format!("{name}: MarkerEdgeWidth عدد مثبت لازم دارد."),
                            )
                        })?;
                    if !(w.is_finite() && w > 0.0) {
                        return Err(perr(
                            line,
                            col,
                            format!("{name}: MarkerEdgeWidth must be positive."),
                            format!("{name}: MarkerEdgeWidth باید مثبت باشد."),
                        ));
                    }
                    global.marker_edge_width = Some(w as f32);
                }
                // 'filled' — پرکردن مارکر با رنگ خط/پالت (پارتی متلب)
                "filled" => {
                    global.filled = true;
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

/// `xline(x)` / `xline(x, style?)` / `xline(x, style, label?, Name,Value...)`
/// و `yline(y, ...)` — خطوط راهنمای ثابت متلب. چون DTO v4 سری ثابت جدا
/// ندارد، همین‌جا روی حدود فعلی محور سنتز می‌شود: سری خطی + برچسب text.
/// خطِ سنتزشده یعنی «خط راهنما»؛ حدود با fresh-axes حساب می‌شوند.
fn bi_const_line(args: &[Value], vertical: bool, line: u32, col: u32) -> Result<(), McError> {
    let name = if vertical { "xline" } else { "yline" };
    if args.is_empty() || !is_numeric(&args[0]) {
        return Err(perr(
            line,
            col,
            format!("{name}: a numeric position is required, e.g. {name}(x)."),
            format!("{name}: موقعیت عددی لازم است، مثل {name}(x)."),
        ));
    }
    let pos = scalar_of(&args[0], name, line, col)?;
    if !pos.is_finite() {
        return Err(perr(
            line,
            col,
            format!("{name}: position must be finite."),
            format!("{name}: موقعیت باید متناهی باشد."),
        ));
    }
    // آرگومان‌های بعدی: [style] [label] [Name,Value...]
    let mut style = StyleSpec {
        color: Some(PlotColorSpec::Rgb { r: 0, g: 0, b: 0 }),
        dash: Some(DashSpec::Dashed),
        width: Some(0.5),
        ..StyleSpec::default()
    };
    let mut label: Option<String> = None;
    let mut label_v = VAlign::Middle;
    let mut i = 1;
    while i < args.len() {
        match &args[i] {
            Value::Char(s) if i == 1 && looks_like_linespec(s) => {
                let p = linespec::parse(s)
                    .map_err(|e| perr(line, col, format!("{name}: {e}"), format!("{name}: {e}")))?;
                if p == linespec::LineSpecParts::default() {
                    return Err(perr(
                        line,
                        col,
                        format!("{name}: unknown style '{s}'."),
                        format!("{name}: استایل ناشناخته «{s}»."),
                    ));
                }
                style = linespec::merge_into(&style, p);
                i += 1;
            }
            Value::Char(s) if is_known_prop(s) => {
                let value = args.get(i + 1).ok_or_else(|| {
                    perr(
                        line,
                        col,
                        format!("{name}: '{s}' needs a value."),
                        format!("{name}: «{s}» مقدار لازم دارد."),
                    )
                })?;
                match s.as_str() {
                    "Label" | "label" => {
                        label = Some(char_of(value, name, line, col)?);
                    }
                    "LabelVerticalAlignment" => {
                        label_v = match char_of(value, name, line, col)?.as_str() {
                            "top" => VAlign::Top,
                            "middle" | "cap" => VAlign::Middle,
                            "bottom" | "baseline" => VAlign::Bottom,
                            other => {
                                return Err(perr(
                                    line,
                                    col,
                                    format!(
                                        "{name}: LabelVerticalAlignment must be top/middle/bottom, got '{other}'."
                                    ),
                                    format!(
                                        "{name}: LabelVerticalAlignment باید top/middle/bottom باشد، نه «{other}»."
                                    ),
                                ))
                            }
                        };
                    }
                    "LineWidth" => {
                        let w = scalar_of(value, name, line, col)?;
                        if !(w.is_finite() && w > 0.0) {
                            return Err(perr(
                                line,
                                col,
                                format!("{name}: LineWidth must be positive."),
                                format!("{name}: LineWidth باید مثبت باشد."),
                            ));
                        }
                        style.width = Some(w as f32);
                    }
                    "Color" => {
                        style.color = Some(color_value(value, name, line, col)?);
                    }
                    "LineStyle" => {
                        let v = char_of(value, name, line, col)?;
                        let p = linespec::parse(&v).map_err(|e| {
                            perr(
                                line,
                                col,
                                format!("{name}: LineStyle — {e}"),
                                format!("{name}: LineStyle — {e}"),
                            )
                        })?;
                        style.dash = p.dash;
                    }
                    other => {
                        // خواص شناخته‌شده ولی پذیرفته‌نادیده: 'Alpha',
                        // 'LabelHorizontalAlignment', 'FontName', ...
                        if !matches!(
                            other,
                            "Alpha"
                                | "LabelHorizontalAlignment"
                                | "FontName"
                                | "FontSize"
                                | "FontWeight"
                                | "Interpreter"
                                | "HandleVisibility"
                                | "Tag"
                                | "Visible"
                        ) {
                            return Err(perr(
                                line,
                                col,
                                format!("{name}: unknown property '{other}'."),
                                format!("{name}: ویژگی ناشناخته «{other}»."),
                            ));
                        }
                    }
                }
                i += 2;
            }
            Value::Char(s) if label.is_none() => {
                // برچسب موقعیت (آرگومان سوم متلب)
                label = Some(s.clone());
                i += 1;
            }
            _other => {
                return Err(perr(
                    line,
                    col,
                    format!("{name}: unexpected argument at position {}.", i + 1),
                    format!("{name}: آرگومان غیرمنتظره در موقعیت {}.", i + 1),
                ));
            }
        }
    }
    session::emit(PlotOp::ConstLine {
        vertical,
        pos,
        style,
        label,
        label_v,
    });
    Ok(())
}

/// آیا این رشته یک LineSpec است؟ (کاراکترهای رنگ/مارکر/خط متلب)
fn looks_like_linespec(s: &str) -> bool {
    !s.is_empty()
        && s.chars().all(|c| "rgbymckw.ox+*sdv^<>ph-:".contains(c))
        && s.chars().any(|c| "rgbymckw.ox+*sdv^<>ph-:".contains(c))
}

/// آیا این رشته کلید یک جفت Name,Value است؟ — فقط کلیدهای شناخته‌شده؛
/// رشتهٔ آزاد (مثل برچسب 'Cut-in') برچسب موقعیت است، نه ویژگی.
fn is_known_prop(s: &str) -> bool {
    matches!(
        s,
        "Label"
            | "LabelVerticalAlignment"
            | "LabelHorizontalAlignment"
            | "LineWidth"
            | "Color"
            | "LineStyle"
            | "Alpha"
            | "FontName"
            | "FontSize"
            | "FontWeight"
            | "Interpreter"
            | "HandleVisibility"
            | "Tag"
            | "Visible"
    )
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

/// `compass(u, v)` — خطوط از مرکز به (u, v)؛ سنتز سری خطی با گپ NaN.
fn bi_compass(args: &[Value], line: u32, col: u32) -> Result<(), McError> {
    const NAME: &str = "compass";
    let (u, ycols, next) = xy_args(args, NAME, line, col)?;
    let t = style_from_trailing(args, next, NAME, line, col)?;
    let s = t.style;
    let n = ycols.first().map_or(0, Vec::len);
    let u = x_or_default(&u, n);
    let v = ycols.into_iter().next().unwrap_or_default();
    let mut xs: Vec<f64> = Vec::with_capacity(u.len() * 3);
    let mut ys: Vec<f64> = Vec::with_capacity(u.len() * 3);
    for k in 0..u.len().min(v.len()) {
        if !u[k].is_finite() || !v[k].is_finite() {
            continue;
        }
        xs.extend_from_slice(&[0.0, u[k], f64::NAN]);
        ys.extend_from_slice(&[0.0, v[k], f64::NAN]);
    }
    session::emit(PlotOp::Line {
        series: vec![SeriesPair {
            data: SeriesData { x: xs, y: ys },
            style: s,
        }],
    });
    Ok(())
}

/// `feather(u, v)` — فلش‌ها از نقاط (i, 0) روی محور.
fn bi_feather(args: &[Value], line: u32, col: u32) -> Result<(), McError> {
    const NAME: &str = "feather";
    let (u, ycols, next) = xy_args(args, NAME, line, col)?;
    let t = style_from_trailing(args, next, NAME, line, col)?;
    let s = t.style;
    let n = ycols.first().map_or(0, Vec::len);
    let u = x_or_default(&u, n);
    let v = ycols.into_iter().next().unwrap_or_default();
    let mut xs: Vec<f64> = Vec::with_capacity(u.len() * 3);
    let mut ys: Vec<f64> = Vec::with_capacity(u.len() * 3);
    for k in 0..u.len().min(v.len()) {
        if !u[k].is_finite() || !v[k].is_finite() {
            continue;
        }
        let base = (k + 1) as f64;
        xs.extend_from_slice(&[base, base + u[k], f64::NAN]);
        ys.extend_from_slice(&[0.0, v[k], f64::NAN]);
    }
    session::emit(PlotOp::Line {
        series: vec![SeriesPair {
            data: SeriesData { x: xs, y: ys },
            style: s,
        }],
    });
    Ok(())
}

/// `rose(theta)` / `rose(theta, nbins)` — هیستوگرام قطبی (۲۰ سبد پیش‌فرض).
fn bi_rose(args: &[Value], line: u32, col: u32) -> Result<(), McError> {
    const NAME: &str = "rose";
    if args.is_empty() || !is_numeric(&args[0]) {
        return Err(perr(
            line,
            col,
            format!("{NAME}: an angle vector is required, e.g. {NAME}(theta)."),
            format!("{NAME}: بردار زاویه لازم است، مثل {NAME}(theta)."),
        ));
    }
    let theta = numeric_vec(&args[0], NAME, line, col)?;
    let nbins = if args.len() > 1 && is_numeric(&args[1]) {
        let n = scalar_of(&args[1], NAME, line, col)?;
        if n < 2.0 || n > 72.0 || n.fract() != 0.0 {
            return Err(perr(
                line,
                col,
                format!("{NAME}: the number of bins must be an integer in 2..=72."),
                format!("{NAME}: تعداد سبد باید عدد صحیح ۲..=۷۲ باشد."),
            ));
        }
        n as usize
    } else {
        20
    };
    let two_pi = 2.0 * std::f64::consts::PI;
    let mut counts = vec![0f64; nbins];
    for &t in &theta {
        if t.is_finite() {
            let m = t.rem_euclid(two_pi);
            let b = ((m / (two_pi / nbins as f64)) as usize).min(nbins - 1);
            counts[b] += 1.0;
        }
    }
    let mut xs: Vec<f64> = Vec::new();
    let mut ys: Vec<f64> = Vec::new();
    for (k, &c) in counts.iter().enumerate() {
        if c == 0.0 {
            continue;
        }
        let a0 = (k as f64) * two_pi / nbins as f64;
        let a1 = a0 + two_pi / nbins as f64;
        xs.push(0.0);
        ys.push(0.0);
        let steps = 8;
        for st in 0..=steps {
            let a = a0 + (a1 - a0) * (st as f64) / (steps as f64);
            xs.push(c * a.cos());
            ys.push(c * a.sin());
        }
        xs.push(f64::NAN);
        ys.push(f64::NAN);
    }
    session::emit(PlotOp::Polar {
        series: vec![SeriesPair {
            data: SeriesData { x: xs, y: ys },
            style: StyleSpec::default(),
        }],
    });
    Ok(())
}

/// `rectangle('Position', [x y w h])` — سنتز با fill (چندضلعی بسته).
fn bi_rectangle(args: &[Value], line: u32, col: u32) -> Result<(), McError> {
    const NAME: &str = "rectangle";
    let mut pos: Option<Vec<f64>> = None;
    let mut i = 0;
    while i < args.len() {
        let key = char_of(&args[i], NAME, line, col)?;
        match key.as_str() {
            "Position" => {
                let v = args.get(i + 1).ok_or_else(|| {
                    perr(
                        line,
                        col,
                        format!("{NAME}: Position needs a 4-vector."),
                        format!("{NAME}: Position به بردار ۴تایی نیاز دارد."),
                    )
                })?;
                let p = numeric_vec(v, NAME, line, col)?;
                if p.len() != 4 || p.iter().any(|x| !x.is_finite()) {
                    return Err(perr(
                        line,
                        col,
                        format!("{NAME}: Position must be [x y w h]."),
                        format!("{NAME}: Position باید [x y w h] باشد."),
                    ));
                }
                pos = Some(p);
                i += 2;
            }
            "Curvature" | "EdgeColor" | "LineWidth" | "LineStyle" | "FaceColor" => {
                let _ = args.get(i + 1);
                i += 2;
            }
            other => {
                return Err(perr(
                    line,
                    col,
                    format!("{NAME}: unknown property '{other}'."),
                    format!("{NAME}: ویژگی ناشناخته «{other}»."),
                ));
            }
        }
    }
    let p = pos.ok_or_else(|| {
        perr(
            line,
            col,
            format!("{NAME}: 'Position' is required, e.g. rectangle('Position',[x y w h])."),
            format!("{NAME}: «Position» لازم است، مثل rectangle('Position',[x y w h])."),
        )
    })?;
    let (x, y, w, h) = (p[0], p[1], p[2], p[3]);
    let xs = vec![x, x + w, x + w, x, x];
    let ys = vec![y, y, y + h, y + h, y];
    session::emit(PlotOp::Fill {
        polys: vec![FillPair {
            data: SeriesData { x: xs, y: ys },
            style: StyleSpec::default(),
        }],
    });
    Ok(())
}

/// `yyaxis left|right` — محور دوم در DTO فعلی نیست؛ عبارت معتبر شمرده
/// می‌شود و رسم بعدی روی همان محور می‌افتد (سازگاری بدون خطای اجرا).
fn bi_yyaxis(args: &[Value], line: u32, col: u32) -> Result<(), McError> {
    const NAME: &str = "yyaxis";
    let side = match args.first() {
        Some(Value::Char(s)) => s.to_ascii_lowercase(),
        _ => {
            return Err(perr(
                line,
                col,
                format!("{NAME}: expected {NAME}('left') or {NAME}('right')."),
                format!("{NAME}: {NAME}('left') یا {NAME}('right') لازم است."),
            ))
        }
    };
    match side.as_str() {
        "left" | "right" => Ok(()),
        other => Err(perr(
            line,
            col,
            format!("{NAME}: '{other}' is not left/right."),
            format!("{NAME}: «{other}» left/right نیست."),
        )),
    }
}

/// `polar` — نام قدیمی polarplot (متلب پیش از R2016b).
fn bi_polar_alias(args: &[Value], line: u32, col: u32) -> Result<(), McError> {
    bi_polarplot(args, line, col)
}

fn bi_pie(args: &[Value], line: u32, col: u32) -> Result<(), McError> {
    const NAME: &str = "pie";
    if args.is_empty() {
        return Err(perr(
            line,
            col,
            format!("{NAME}: a data vector is required, e.g. {NAME}([1 2 3])."),
            format!("{NAME}: بردار داده لازم است، مثل {NAME}([1 2 3])."),
        ));
    }
    let vals = numeric_vec(&args[0], NAME, line, col)?;
    if vals.len() < 2 {
        return Err(perr(
            line,
            col,
            format!("{NAME}: at least two wedges are needed."),
            format!("{NAME}: دست‌کم دو قطاع لازم است."),
        ));
    }
    if !vals.iter().all(|v| v.is_finite()) || vals.iter().any(|v| *v < 0.0) {
        return Err(perr(
            line,
            col,
            format!("{NAME}: values must be finite and nonnegative."),
            format!("{NAME}: مقادیر باید متناهی و نامنفی باشند."),
        ));
    }
    let total: f64 = vals.iter().sum();
    if total <= 0.0 {
        return Err(perr(
            line,
            col,
            format!("{NAME}: the sum of values must be positive."),
            format!("{NAME}: مجموع مقادیر باید مثبت باشد."),
        ));
    }
    // explode اختیاری — پذیرفته و (مثل جزئیات ظاهری دیگر) سنتز نمی‌شود
    if args.len() >= 2 && is_numeric(&args[1]) {
        let _ = numeric_vec(&args[1], NAME, line, col)?;
    }
    // قطاع‌ها: زاویه از -90 درجه (شروع متلب از بالای دایره) ساعت‌گرد
    let mut polys: Vec<FillPair> = Vec::with_capacity(vals.len());
    let mut start = -std::f64::consts::FRAC_PI_2;
    let palette = |k: usize| PlotColorSpec::Palette((k % 7) as u8);
    for (k, v) in vals.iter().enumerate() {
        let sweep = v / total * 2.0 * std::f64::consts::PI;
        if sweep <= 0.0 {
            continue;
        }
        let end = start + sweep;
        // مرزها + بازگشت به مرکز؛ رندرر fill نمی‌کند ولی خط قطاع رسم می‌شود
        let mut x = vec![0.0];
        let mut y = vec![0.0];
        let steps = 32;
        for s in 0..=steps {
            let a = start + (end - start) * (s as f64) / (steps as f64);
            x.push(a.cos());
            y.push(a.sin());
        }
        x.push(0.0);
        y.push(0.0);
        let style = StyleSpec {
            color: Some(palette(k)),
            width: Some(1.0),
            dash: Some(DashSpec::Solid),
            ..StyleSpec::default()
        };
        polys.push(FillPair {
            data: SeriesData { x, y },
            style,
        });
        start = end;
    }
    // قطاع‌های توپر — Fill چندضلعی (متلب pie توپر است)
    session::emit(PlotOp::Fill { polys });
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
    let mut style = style_from_trailing(args, next, "scatter", line, col)?.style;
    // متلب: مارکر scatter به‌طور پیش‌فرض توپر است (MarkerFaceColor = رنگ سری)،
    // مگر اینکه 'MarkerFaceColor' صریح (مثل 'none') داده شود.
    let face_given = args[next..]
        .windows(2)
        .any(|w| matches!(&w[0], Value::Char(s) if s.eq_ignore_ascii_case("MarkerFaceColor")));
    if !face_given {
        style.filled = true;
    }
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
    if args.iter().all(|a| !is_numeric(a)) {
        return Err(perr(
            line,
            col,
            "fill: numeric arguments must be (x, y) pairs — colors are strings ('r').".into(),
            "fill: آرگومان‌های عددی باید زوج (x, y) باشند — رنگ‌ها رشته‌ای‌اند ('r').".into(),
        ));
    }
    // بخش داده با اسکن جلویی: [x y color?] تکرار می‌شود تا اولین کلید NV.
    let mut data_end = 0;
    {
        let mut i = 0;
        let mut numeric_seen = 0usize;
        while i < args.len() {
            if let Value::Char(c) = &args[i] {
                if is_fill_nv_key(c) {
                    break;
                }
                // رنگ چندضلعی — فقط مجاز پس از یک زوج کامل
                if !numeric_seen.is_multiple_of(2) {
                    return Err(perr(
                        line,
                        col,
                        "fill: expected (x, y) pairs — a color may follow each pair.".into(),
                        "fill: زوج‌های (x, y) لازم است — رنگ بعد از هر زوج می‌آید.".into(),
                    ));
                }
                if color_value(&args[i], "fill", line, col).is_ok() {
                    i += 1;
                    continue;
                }
                return Err(perr(
                    line,
                    col,
                    "fill: numeric arguments must be (x, y) pairs — colors are strings ('r')."
                        .into(),
                    "fill: آرگومان‌های عددی باید زوج (x, y) باشند — رنگ‌ها رشته‌ای‌اند ('r').".into(),
                ));
            }
            if !is_numeric(&args[i]) {
                return Err(perr(
                    line,
                    col,
                    "fill: numeric arguments must be (x, y) pairs — colors are strings ('r')."
                        .into(),
                    "fill: آرگومان‌های عددی باید زوج (x, y) باشند — رنگ‌ها رشته‌ای‌اند ('r').".into(),
                ));
            }
            numeric_seen += 1;
            if numeric_seen.is_multiple_of(2) {
                // رنگ اختیاری پس از زوج — بخش داده را تا بعدش می‌کشاند
                let mut e = i + 1;
                if let Some(Value::Char(c)) = args.get(e) {
                    if !is_fill_nv_key(c) && color_value(&args[e], "fill", line, col).is_ok() {
                        e += 1;
                    }
                }
                data_end = e;
            }
            i += 1;
        }
        if numeric_seen < 2 || !numeric_seen.is_multiple_of(2) {
            return Err(perr(
                line,
                col,
                "fill: numeric arguments must be (x, y) pairs — colors are strings ('r').".into(),
                "fill: آرگومان‌های عددی باید زوج (x, y) باشند — رنگ‌ها رشته‌ای‌اند ('r').".into(),
            ));
        }
    }
    let mut polys: Vec<FillPair> = Vec::new();
    let mut i = 0;
    while i + 1 < data_end {
        if !is_numeric(&args[i]) || !is_numeric(&args[i + 1]) {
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
        if i < data_end {
            let is_color_char = matches!(&args[i], Value::Char(c) if !is_fill_nv_key(c)
            && !matches!(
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
    // دنبالهٔ Name,Value (EdgeColor/LineWidth/LineStyle/FaceColor/...) —
    // سراسری روی همهٔ چندضلعی‌های همین فراخوانی (پارتی متلب).
    let mut edge_style = StyleSpec::default();
    let mut k = data_end;
    while k < args.len() {
        let key = match &args[k] {
            Value::Char(c) if is_fill_nv_key(c) => c.clone(),
            Value::Char(_) => {
                return Err(perr(
                    line,
                    col,
                    "fill: trailing arguments must be (Name, Value) pairs.".into(),
                    "fill: آرگومان‌های انتهایی باید زوج (Name, Value) باشند.".into(),
                ))
            }
            _ => {
                return Err(perr(
                    line,
                    col,
                    "fill: trailing arguments must be (Name, Value) pairs.".into(),
                    "fill: آرگومان‌های انتهایی باید زوج (Name, Value) باشند.".into(),
                ))
            }
        };
        match key.as_str() {
            "EdgeColor" => {
                let v = args.get(k + 1).ok_or_else(|| {
                    perr(
                        line,
                        col,
                        "fill: EdgeColor needs a value.".into(),
                        "fill: EdgeColor مقدار لازم دارد.".into(),
                    )
                })?;
                let c = color_value(v, "fill", line, col)?;
                edge_style.color = Some(c);
            }
            "LineWidth" => {
                let v = args.get(k + 1).ok_or_else(|| {
                    perr(
                        line,
                        col,
                        "fill: LineWidth needs a positive number.".into(),
                        "fill: LineWidth عدد مثبت لازم دارد.".into(),
                    )
                })?;
                let w = scalar_of(v, "fill", line, col)?;
                if !(w.is_finite() && w > 0.0) {
                    return Err(perr(
                        line,
                        col,
                        "fill: LineWidth must be positive.".into(),
                        "fill: LineWidth باید مثبت باشد.".into(),
                    ));
                }
                edge_style.width = Some(w as f32);
            }
            "LineStyle" => {
                let v = args.get(k + 1).ok_or_else(|| {
                    perr(
                        line,
                        col,
                        "fill: LineStyle needs a string.".into(),
                        "fill: LineStyle رشته لازم دارد.".into(),
                    )
                })?;
                let vs = char_of(v, "fill", line, col)?;
                let p = linespec::parse(&vs).map_err(|e| {
                    perr(
                        line,
                        col,
                        format!("fill: LineStyle — {e}"),
                        format!("fill: LineStyle — {e}"),
                    )
                })?;
                edge_style.dash = p.dash;
            }
            other => {
                return Err(perr(
                    line,
                    col,
                    format!("fill: unknown property '{other}'."),
                    format!("fill: ویژگی ناشناخته «{other}»."),
                ));
            }
        }
        k += 2;
    }
    if edge_style != StyleSpec::default() {
        for poly in polys.iter_mut() {
            if let Some(c) = edge_style.color {
                poly.style.color = Some(c);
            }
            poly.style.width = edge_style.width;
            poly.style.dash = edge_style.dash;
        }
    }
    session::emit(PlotOp::Fill { polys });
    Ok(())
}

/// آیا این رشته کلید Name,Value معتبر fill است؟
fn is_fill_nv_key(c: &str) -> bool {
    matches!(c, "EdgeColor" | "LineWidth" | "LineStyle" | "FaceColor")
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
    // | errorbar(x, y, xneg, xpos, yneg, ypos)   [+ LineSpec + Name, Value مثل plot]
    // بخش عددی = آرگومان‌های عددیِ ابتدای فراخوانی؛ بقیه استایل.
    // هر ستون y یک سری است (مثل متلب)؛ نوارها بردار (همان برای همهٔ ستون‌ها)
    // یا ماتریس هم‌شکل y.
    const NAME: &str = "errorbar";
    const FORMS_EN: &str =
        "errorbar: supported forms are (y,e), (x,y,e), (x,y,yneg,ypos), (x,y,xneg,xpos,yneg,ypos).";
    const FORMS_FA: &str =
        "errorbar: شکل‌های مجاز: (y,e) و (x,y,e) و (x,y,yneg,ypos) و (x,y,xneg,xpos,yneg,ypos).";
    let num = args.iter().take_while(|v| is_numeric(v)).count();
    let style = style_from_trailing(args, num, NAME, line, col)?.style;
    let (x_src, y_src, bands): (Option<&Value>, &Value, &[Value]) = match &args[..num] {
        [y, e] => (None, y, std::slice::from_ref(e)),
        [x, y, rest @ ..] => (Some(x), y, rest),
        _ => return Err(perr(line, col, FORMS_EN.into(), FORMS_FA.into())),
    };
    let ycols = columns_of(y_src, NAME, line, col)?;
    let n = ycols.first().map_or(0, Vec::len);
    let x = match x_src {
        Some(xv) => numeric_vec(xv, NAME, line, col)?,
        None => (1..=n).map(|k| k as f64).collect(),
    };
    if !x.is_empty() && x.len() != n {
        return Err(perr(
            line,
            col,
            format!(
                "errorbar: x has {} points but y has {} — lengths must match.",
                x.len(),
                n
            ),
            format!(
                "errorbar: طول x برابر {} است ولی y برابر {} — باید یکی باشند.",
                x.len(),
                n
            ),
        ));
    }
    // یک آرگومان نوار → یک بردار برای هر ستون y
    let per_column = |v: &Value| -> Result<Vec<Vec<f64>>, McError> {
        let cols = columns_of(v, NAME, line, col)?;
        Ok(if cols.len() == 1 && ycols.len() > 1 {
            vec![cols[0].clone(); ycols.len()]
        } else {
            cols
        })
    };
    // جفت (neg, pos) برای هر ستون — متناهی، ≥ ۰ و هم‌طول داده (متلب هم رد می‌کند)
    let pair = |neg: &Value, pos: &Value| -> Result<Vec<ErrBand>, McError> {
        let (neg, pos) = (per_column(neg)?, per_column(pos)?);
        let shape_ok = neg.len() == ycols.len() && pos.len() == ycols.len();
        let values_ok = shape_ok
            && (0..ycols.len()).all(|c| {
                neg[c].len() == ycols[c].len()
                    && pos[c].len() == ycols[c].len()
                    && neg[c]
                        .iter()
                        .chain(&pos[c])
                        .all(|v| v.is_finite() && *v >= 0.0)
            });
        if !values_ok {
            return Err(perr(
                line,
                col,
                "errorbar: error vectors must be finite, >= 0 and match the data length.".into(),
                "errorbar: وکتورهای خطا باید متناهی، ≥ ۰ و هم‌طول داده باشند.".into(),
            ));
        }
        Ok((0..ycols.len())
            .map(|c| ErrBand {
                neg: neg[c].clone(),
                pos: pos[c].clone(),
            })
            .collect())
    };
    let (y_err, x_err): (Vec<ErrBand>, Option<Vec<ErrBand>>) = match bands {
        // (y, e) / (x, y, e): خطای قرینهٔ y
        [e] => (pair(e, e)?, None),
        // (x, y, yneg, ypos)
        [yn, yp] => (pair(yn, yp)?, None),
        // (x, y, xneg, xpos, yneg, ypos)
        [xn, xp, yn, yp] => (pair(yn, yp)?, Some(pair(xn, xp)?)),
        _ => return Err(perr(line, col, FORMS_EN.into(), FORMS_FA.into())),
    };
    let series = ycols
        .iter()
        .enumerate()
        .map(|(c, y)| mc_plot::spec::ErrorPair {
            data: SeriesData {
                x: x.clone(),
                y: y.clone(),
            },
            x_err: x_err.as_ref().map(|b| b[c].clone()),
            y_err: Some(y_err[c].clone()),
            style: style.clone(),
        })
        .collect();
    session::emit(PlotOp::ErrorBar { series });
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
    if args.len() != 3 {
        return Err(perr(
            line,
            col,
            "subplot(m, n, p): exactly three arguments expected.".into(),
            "subplot(m, n, p): دقیقاً سه آرگومان لازم است.".into(),
        ));
    }
    let vals = [
        scalar_of(&args[0], "subplot", line, col)?,
        scalar_of(&args[1], "subplot", line, col)?,
        scalar_of(&args[2], "subplot", line, col)?,
    ];
    let ints: Vec<u32> = vals
        .iter()
        .map(|v| (*v as u64).min(u32::MAX as u64) as u32)
        .collect();
    if vals.iter().any(|v| v.fract() != 0.0 || *v < 1.0) {
        return Err(perr(
            line,
            col,
            "subplot: m, n, p must be positive integers.".into(),
            "subplot: m و n و p باید اعداد صحیح مثبت باشند.".into(),
        ));
    }
    let (m, n, p) = (ints[0], ints[1], ints[2]);
    if m > 16 || n > 16 {
        return Err(perr(
            line,
            col,
            "subplot: grid larger than 16x16 is not supported.".into(),
            "subplot: شبکهٔ بزرگ‌تر از 16x16 پشتیبانی نمی‌شود.".into(),
        ));
    }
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
    // `legend off` / `legend hide` → خاموش (پارتی متلب)
    if args.len() == 1 {
        if let Value::Char(s) = &args[0] {
            if s.eq_ignore_ascii_case("off") || s.eq_ignore_ascii_case("hide") {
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
    let mut entries: Vec<String> = Vec::new();
    // برهنه / `legend show` → نام‌های خودکار data1..dataN (ورودی خالی = خودکار)
    let mut auto = args.is_empty();
    let mut position = LegendPos::Best;
    let mut horizontal = false;
    let mut num_columns = None;
    let mut box_on = None;
    let mut font_size = None;
    let mut i = 0;
    while i < args.len() {
        // legend({'a','b'}, ...) — آرایهٔ سلولی از رشته‌ها
        if i == 0 {
            if let Value::List(vs) = &args[0] {
                for v in vs {
                    entries.push(char_of(v, "legend", line, col)?);

                }
                i += 1;
                continue;
            }
            if args.len() == 1 {
                if let Value::Char(s) = &args[0] {
                    if s.eq_ignore_ascii_case("show") {
                        auto = true;
                        break;
                    }
                }
            }
        }
        let s = char_of(&args[i], "legend", line, col)?;
        let key = s.to_ascii_lowercase();
        let value = || -> Result<&Value, McError> {
            args.get(i + 1).ok_or_else(|| {
                perr(
                    line,
                    col,
                    format!("legend: '{key}' needs a value."),
                    format!("legend: «{key}» مقدار لازم دارد."),
                )
            })
        };
        match key.as_str() {
            "location" => {
                let v = char_of(value()?, "legend", line, col)?;
                position = legend_pos(&v).ok_or_else(|| {
                    perr(
                        line,
                        col,
                        format!("legend: unknown location '{v}'."),
                        format!("legend: موقعیت ناشناخته «{v}»."),
                    )
                })?;
                i += 2;
            }
            "orientation" => {
                let v = char_of(value()?, "legend", line, col)?.to_ascii_lowercase();
                match v.as_str() {
                    "horizontal" => horizontal = true,
                    "vertical" => horizontal = false,
                    other => {
                        return Err(perr(
                            line,
                            col,
                            format!("legend: Orientation must be 'vertical' or 'horizontal', got '{other}'."),
                            format!("legend: Orientation باید 'vertical' یا 'horizontal' باشد، نه «{other}»."),
                        ))
                    }
                }
                i += 2;
            }
            "numcolumns" => {
                let n = scalar_of(value()?, "legend", line, col)?;
                if !n.is_finite() || n < 1.0 || n > 16.0 || n.fract() != 0.0 {
                    return Err(perr(
                        line,
                        col,
                        "legend: NumColumns must be an integer in 1..=16.".into(),
                        "legend: NumColumns باید عدد صحیح 1..=16 باشد.".into(),
                    ));
                }
                num_columns = Some(n as u32);
                i += 2;
            }
            "box" => {
                let v = char_of(value()?, "legend", line, col)?;
                match v.as_str() {
                    "on" => box_on = Some(true),
                    "off" => box_on = Some(false),
                    other => {
                        return Err(perr(
                            line,
                            col,
                            format!("legend: Box must be 'on' or 'off', got '{other}'."),
                            format!("legend: Box باید 'on' یا 'off' باشد، نه «{other}»."),
                        ))
                    }
                }
                i += 2;
            }
            "fontsize" => {
                let n = scalar_of(value()?, "legend", line, col)?;
                if !n.is_finite() || n <= 0.0 {
                    return Err(perr(
                        line,
                        col,
                        "legend: FontSize must be a positive number.".into(),
                        "legend: FontSize باید عدد مثبت باشد.".into(),
                    ));
                }
                font_size = Some(n as f32);
                i += 2;
            }
            // پذیرفته و نادیده (رنگ/متن سمت رندرر؛ بدون خطا برای سازگاری)
            "interpreter" | "color" | "edgecolor" | "textcolor" | "fontname"
            | "backgroundalpha" | "autoupdate" => i += 2,
            _ => {
                entries.push(s);
                i += 1;
            }

        }
    }
    session::emit(PlotOp::Legend {
        entries: Some(if auto { Vec::new() } else { entries }),
        position,
        horizontal,
        num_columns,
        box_on,
        font_size,
    });
    Ok(())
}

fn bi_axis(args: &[Value], line: u32, col: u32) -> Result<(), McError> {
    // `axis` برهنه: در متلب حدود را برمی‌گرداند — به‌صورت گزاره بی‌اثر
    if args.is_empty() {
        return Ok(());
    }
    // `axis([a b c d])`
    if args.len() == 1 && !matches!(&args[0], Value::Char(_)) {
        let r = numeric_vec(&args[0], "axis", line, col)?;
        if r.len() == 4 && r.iter().all(|x| x.is_finite()) && r[0] < r[1] && r[2] < r[3] {
            session::emit(PlotOp::AxisLimits {
                min_x: r[0],
                max_x: r[1],
                min_y: r[2],
                max_y: r[3],
            });
            return Ok(());
        }
        return Err(perr(
            line,
            col,
            "axis: limits must be [xmin xmax ymin ymax] with xmin<xmax, ymin<ymax.".into(),
            "axis: حدود باید [xmin xmax ymin ymax] با ترتیب صعودی باشد.".into(),
        ));
    }
    // چند واژهٔ حالت: `axis equal tight`، `axis square`، `axis normal` …
    for a in args {
        let s = char_of(a, "axis", line, col)?.to_ascii_lowercase();
        match s.as_str() {
            "equal" => session::emit(PlotOp::AxisEqual { on: true }),
            "tight" => session::emit(PlotOp::AxisTight),
            "square" => session::emit(PlotOp::AxisSquare { on: true }),
            "normal" | "fill" | "padded" => {
                session::emit(PlotOp::AxisSquare { on: false });
                session::emit(PlotOp::AxisEqual { on: false });
                session::emit(PlotOp::XLim { limits: None });
                session::emit(PlotOp::YLim { limits: None });
            }
            "on" => session::emit(PlotOp::AxisVisible { on: true }),
            "off" => session::emit(PlotOp::AxisVisible { on: false }),
            "auto" | "xy" | "vis3d" => {
                session::emit(PlotOp::XLim { limits: None });
                session::emit(PlotOp::YLim { limits: None });
            }
            other => {
                return Err(perr(
                    line,
                    col,
                    format!("axis: unknown mode '{other}' (equal/tight/square/on/off/auto)."),
                    format!("axis: حالت ناشناخته «{other}» (equal/tight/square/on/off/auto)."),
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
    let mut words = Vec::with_capacity(args.len());
    for a in args {
        words.push(char_of(a, "grid", line, col)?.to_ascii_lowercase());
    }
    // `grid minor` / `grid minor on` / `grid minor off` — شبکهٔ فرعی
    if words.first().map(String::as_str) == Some("minor") {
        let on = match words.get(1).map(String::as_str) {
            None | Some("on") => true,
            Some("off") => false,
            Some(other) => {
                return Err(perr(
                    line,
                    col,
                    format!("grid: 'minor' takes 'on' or 'off', got '{other}'."),
                    format!("grid: «minor» فقط 'on' یا 'off' می‌گیرد، نه «{other}»."),
                ))
            }
        };
        session::emit(PlotOp::GridMinor { on });
        return Ok(());
    }
    if words.len() == 2 && words[1] == "minor" {
        // `grid on minor`? — پذیرفته به‌صورت شبکهٔ اصلی + فرعی
        session::emit(PlotOp::Grid {
            on: words[0] == "on",
        });
        session::emit(PlotOp::GridMinor {
            on: words[0] == "on",
        });
        return Ok(());
    }
    let on = on_off(args, "grid", line, col)?;
    session::emit(PlotOp::Grid { on });
    Ok(())
}

/// `box` / `box on` / `box off` — کادر کامل محور (برهنه = toggle، پارتی متلب).
fn bi_box(args: &[Value], line: u32, col: u32) -> Result<(), McError> {
    if args.is_empty() {
        session::emit(PlotOp::BoxToggle);
        return Ok(());
    }
    let on = on_off(args, "box", line, col)?;
    session::emit(PlotOp::Box { on });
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
            // برچسب غایب → موتور با قالب متلب (format_short/توان) می‌سازد
            label: labels.get(i).cloned().flatten(),
        })
        .collect();
    if is_x {
        session::emit(PlotOp::XTicks { ticks });
    } else {
        session::emit(PlotOp::YTicks { ticks });
    }
    Ok(())
}

/// `xticklabels({'a','b',...})` / `yticklabels(...)` — برچسب تیک‌های سفارشی.
/// `xticklabels('auto')` یا `xticklabels([])` = بازگشت به خودکار. برچسب‌های
/// کمتر از تعداد تیک به‌صورت چرخه‌ای تکرار می‌شوند (پارتی متلب).
fn bi_ticklabels(args: &[Value], line: u32, col: u32, is_x: bool) -> Result<(), McError> {
    let name = if is_x { "xticklabels" } else { "yticklabels" };
    if args.len() != 1 {
        return Err(perr(
            line,
            col,
            format!(
                "{name}: one argument expected, e.g. {name}({{\'a\',\'b\'}}) or {name}('auto')."
            ),
            format!("{name}: یک آرگومان لازم است، مثل {name}({{\'a\',\'b\'}}) یا {name}('auto')."),
        ));
    }
    let labels: Vec<String> = match &args[0] {
        Value::Char(s) if s.eq_ignore_ascii_case("auto") => Vec::new(),
        Value::Char(s) if s.is_empty() => Vec::new(),
        Value::Char(s) => vec![s.clone()],
        Value::List(vs) => {
            let mut out = Vec::with_capacity(vs.len());
            for v in vs {
                out.push(char_of(v, name, line, col)?);
            }
            out
        }
        v if is_numeric(v) && numeric_vec(v, name, line, col)?.is_empty() => Vec::new(),
        _ => {
            return Err(perr(
                line,
                col,
                format!("{name}: a cell array of strings is expected, e.g. {name}({{'a','b'}})."),
                format!("{name}: آرایهٔ سلولی از رشته‌ها لازم است، مثل {name}({{'a','b'}})."),
            ))
        }
    };
    session::emit(PlotOp::TickLabels { x: is_x, labels });
    Ok(())
}

/// `text(x, y, 'str', ...)` — متن داده‌محور روی محور فعال.
fn bi_text(args: &[Value], line: u32, col: u32) -> Result<(), McError> {
    if args.len() < 3 {
        return Err(perr(
            line,
            col,
            "text: expected text(x, y, 'string').".into(),
            "text: شکل درست text(x, y, 'رشته') است.".into(),
        ));
    }
    let x = scalar_of(&args[0], "text", line, col)?;
    let y = scalar_of(&args[1], "text", line, col)?;
    if !x.is_finite() || !y.is_finite() {
        return Err(perr(
            line,
            col,
            "text: x and y must be finite numbers.".into(),
            "text: x و y باید اعداد متناهی باشند.".into(),
        ));
    }
    let mut spec = TextSpec {
        x,
        y,
        text: char_of(&args[2], "text", line, col)?,
        font_size: None,
        color: None,
        h_align: HAlign::Left,
        v_align: VAlign::Middle,
    };
    let mut i = 3;
    while i < args.len() {
        let key = char_of(&args[i], "text", line, col)?.to_ascii_lowercase();
        let value = args.get(i + 1).ok_or_else(|| {
            perr(
                line,
                col,
                format!("text: '{key}' needs a value."),
                format!("text: «{key}» مقدار لازم دارد."),
            )
        })?;
        match key.as_str() {
            "fontsize" => {
                let n = scalar_of(value, "text", line, col)?;
                if !n.is_finite() || n <= 0.0 {
                    return Err(perr(
                        line,
                        col,
                        "text: FontSize must be a positive number.".into(),
                        "text: FontSize باید عدد مثبت باشد.".into(),
                    ));
                }
                spec.font_size = Some(n as f32);
            }
            "color" => spec.color = Some(color_value(value, "text", line, col)?),
            "horizontalalignment" => {
                spec.h_align = match char_of(value, "text", line, col)?
                    .to_ascii_lowercase()
                    .as_str()
                {
                    "left" => HAlign::Left,
                    "center" => HAlign::Center,
                    "right" => HAlign::Right,
                    other => {
                        return Err(perr(
                            line,
                            col,
                            format!(
                            "text: HorizontalAlignment must be left/center/right, got '{other}'."
                        ),
                            format!(
                            "text: HorizontalAlignment باید left/center/right باشد، نه «{other}»."
                        ),
                        ))
                    }
                }
            }
            "verticalalignment" => {
                spec.v_align = match char_of(value, "text", line, col)?
                    .to_ascii_lowercase()
                    .as_str()
                {
                    "top" => VAlign::Top,
                    "middle" | "cap" => VAlign::Middle,
                    "bottom" | "baseline" => VAlign::Bottom,
                    other => {
                        return Err(perr(
                            line,
                            col,
                            format!(
                                "text: VerticalAlignment must be top/middle/bottom, got '{other}'."
                            ),
                            format!(
                            "text: VerticalAlignment باید top/middle/bottom باشد، نه «{other}»."
                        ),
                        ))
                    }
                }
            }
            // پذیرفته و نادیده (وزن/نام فونت و مفسر متن سمت رندرر)
            "fontweight" | "fontname" | "interpreter" | "fontangle" | "backgroundcolor"
            | "edgecolor" | "rotation" | "clipping" => {}
            other => {
                return Err(perr(
                    line,
                    col,
                    format!("text: unknown property '{other}'."),
                    format!("text: ویژگی ناشناخته «{other}»."),
                ))
            }
        }
        i += 2;
    }
    session::emit(PlotOp::Text { spec });
    Ok(())
}

/// `close` / `close(n)` / `close all` — بستن شکل (پارتی متلب).
fn bi_close(args: &[Value], line: u32, col: u32) -> Result<(), McError> {
    if args.is_empty() {
        session::emit(PlotOp::Close {
            id: None,
            all: false,
        });
        return Ok(());
    }
    if args.len() == 1 {
        if let Value::Char(s) = &args[0] {
            if s.eq_ignore_ascii_case("all") {
                session::emit(PlotOp::Close {
                    id: None,
                    all: true,
                });
                return Ok(());
            }
        } else {
            let n = scalar_of(&args[0], "close", line, col)?;
            if n.fract() == 0.0 && (1.0..=64.0).contains(&n) {
                session::emit(PlotOp::Close {
                    id: Some(n as u64),
                    all: false,
                });
                return Ok(());
            }
        }
    }
    Err(perr(
        line,
        col,
        "close: expected close, close(n) or close all.".into(),
        "close: شکل درست close، close(n) یا close all است.".into(),
    ))
}

/// `set(gca, 'Prop', value, ...)` — زیرمجموعهٔ پرکاربرد ویژگی‌های محور.
/// مقصد (`gca`) در eval.rs ارزیابی نمی‌شود؛ `args` مقادیر بعد از آن است.
pub fn apply_set(args: &[Value], line: u32, col: u32) -> Result<(), McError> {
    if args.len() < 2 || !args.len().is_multiple_of(2) {
        return Err(perr(
            line,
            col,
            "set: expected set(gca, 'Property', value, ...).".into(),
            "set: شکل درست set(gca, \'ویژگی\', مقدار, ...) است.".into(),
        ));
    }
    let mut font_size = None;
    let mut font_name = None;
    let mut line_width = None;
    let mut i = 0;
    while i < args.len() {
        let key = char_of(&args[i], "set", line, col)?.to_ascii_lowercase();
        let value = &args[i + 1];
        match key.as_str() {
            "fontsize" => {
                let n = scalar_of(value, "set", line, col)?;
                if !n.is_finite() || n <= 0.0 {
                    return Err(perr(
                        line,
                        col,
                        "set: FontSize must be a positive number.".into(),
                        "set: FontSize باید عدد مثبت باشد.".into(),
                    ));
                }
                font_size = Some(n as f32);
            }
            "fontname" => font_name = Some(char_of(value, "set", line, col)?),
            "linewidth" => {
                let n = scalar_of(value, "set", line, col)?;
                if !n.is_finite() || n <= 0.0 {
                    return Err(perr(
                        line,
                        col,
                        "set: LineWidth must be a positive number.".into(),
                        "set: LineWidth باید عدد مثبت باشد.".into(),
                    ));
                }
                line_width = Some(n as f32);
            }
            "box" => {
                let on = match char_of(value, "set", line, col)?
                    .to_ascii_lowercase()
                    .as_str()
                {
                    "on" => true,
                    "off" => false,
                    other => {
                        return Err(perr(
                            line,
                            col,
                            format!("set: Box must be 'on' or 'off', got '{other}'."),
                            format!("set: Box باید 'on' یا 'off' باشد، نه «{other}»."),
                        ))
                    }
                };
                session::emit(PlotOp::Box { on });
            }
            "xtick" | "ytick" => {
                let is_x = key == "xtick";
                let positions = numeric_vec(value, "set", line, col)?;
                if positions.iter().any(|p| !p.is_finite()) {
                    return Err(perr(
                        line,
                        col,
                        format!("set: {key} positions must be finite."),
                        format!("set: موقعیت‌های {key} باید متناهی باشند."),
                    ));
                }
                let ticks: Vec<mc_plot::ticks::Tick> = positions
                    .iter()
                    .map(|&p| mc_plot::ticks::Tick {
                        position: p,
                        label: None,
                    })
                    .collect();
                if is_x {
                    session::emit(PlotOp::XTicks { ticks });
                } else {
                    session::emit(PlotOp::YTicks { ticks });
                }
            }
            "xticklabel" | "yticklabel" => {
                let labels = match value {
                    Value::Char(s) => vec![s.clone()],
                    Value::List(vs) => {
                        let mut out = Vec::with_capacity(vs.len());
                        for v in vs {
                            out.push(char_of(v, "set", line, col)?);
                        }
                        out
                    }
                    _ => {
                        return Err(perr(
                            line,
                            col,
                            format!("set: {key} expects a cell array of strings."),
                            format!("set: {key} آرایهٔ سلولی از رشته‌ها می‌خواهد."),
                        ))
                    }
                };
                session::emit(PlotOp::TickLabels {
                    x: key == "xticklabel",
                    labels,
                });
            }
            "xlim" | "ylim" => {
                let r = numeric_vec(value, "set", line, col)?;
                if r.len() != 2 || !r.iter().all(|x| x.is_finite()) || r[0] >= r[1] {
                    return Err(perr(
                        line,
                        col,
                        format!("set: {key} must be an increasing pair [a b]."),
                        format!("set: {key} باید جفت صعودی [a b] باشد."),
                    ));
                }
                if key == "xlim" {
                    session::emit(PlotOp::XLim {
                        limits: Some([r[0], r[1]]),
                    });
                } else {
                    session::emit(PlotOp::YLim {
                        limits: Some([r[0], r[1]]),
                    });
                }
            }
            // ویژگی‌های نمایشی شناخته‌شده که موتور مدل نمی‌کند (رنگ/لایه/جهت
            // تیک/چرخش برچسب/مفسر) — پذیرفته و نادیده، بدون خطا
            "color"
            | "xcolor"
            | "ycolor"
            | "zcolor"
            | "layer"
            | "tickdir"
            | "ticklength"
            | "ticklabelinterpreter"
            | "interpreter"
            | "fontweight"
            | "fontangle"
            | "position"
            | "units"
            | "visible"
            | "nextplot"
            | "xgrid"
            | "ygrid"
            | "gridalpha"
            | "gridcolor"
            | "minorgridcolor"
            | "minorgridalpha"
            | "xminorgrid"
            | "yminorgrid"
            | "xticklabelrotation"
            | "yticklabelrotation"
            | "clipping"
            | "parent"
            | "tag"
            | "userdata"
            | "boxstyle"
            | "sorting"
            | "toolbar"
            | "menubar"
            | "name"
            | "number"
            | "resize"
            | "paperpositionmode"
            | "paperposition"
            | "papertype" => {}
            other => {
                return Err(perr(
                    line,
                    col,
                    format!("set: unknown or unsupported axes property '{other}'."),
                    format!("set: ویژگی ناشناخته/پشتیبانی‌نشدهٔ محور «{other}»."),
                ))
            }
        }
        i += 2;
    }
    if font_size.is_some() || font_name.is_some() || line_width.is_some() {
        session::emit(PlotOp::AxesFont {
            size: font_size,
            name: font_name,
            line_width,
        });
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
    let text = label_with_style(args, "zlabel", LabelTarget::ZLabel, line, col)?;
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
            return Err(perr(
                line,
                col,
                "colormap: a palette name expected (parula/viridis/jet/hot/cool/gray).".into(),
                "colormap: نام پالت لازم است (parula/viridis/jet/hot/cool/gray).".into(),
            ))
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
        // بیرون از جعبهٔ محور (گوشه‌ای‌ها به نزدیک‌ترین ضلع بالا/پایین)
        "northoutside" => LegendPos::NorthOutside,
        "southoutside" => LegendPos::SouthOutside,
        "eastoutside" => LegendPos::EastOutside,
        "westoutside" => LegendPos::WestOutside,
        "bestoutside" => LegendPos::BestOutside,
        "northeastoutside" | "northwestoutside" => LegendPos::NorthOutside,
        "southeastoutside" | "southwestoutside" => LegendPos::SouthOutside,
        _ => return None,
    })
}

fn bi_xlabel(args: &[Value], line: u32, col: u32) -> Result<(), McError> {
    let text = label_with_style(args, "xlabel", LabelTarget::XLabel, line, col)?;
    session::emit(PlotOp::XLabel { text });
    Ok(())
}

fn bi_ylabel(args: &[Value], line: u32, col: u32) -> Result<(), McError> {
    let text = label_with_style(args, "ylabel", LabelTarget::YLabel, line, col)?;
    session::emit(PlotOp::YLabel { text });
    Ok(())
}

fn bi_title(args: &[Value], line: u32, col: u32) -> Result<(), McError> {
    let text = label_with_style(args, "title", LabelTarget::Title, line, col)?;
    session::emit(PlotOp::Title { text });
    Ok(())
}

/// `title('t', 'FontSize', 12, 'FontWeight', 'bold', 'Color', 'r')` — و مشابه
/// xlabel/ylabel/zlabel. استایل به‌صورت [`PlotOp::LabelStyle`] جدا ساطع می‌شود
/// (بعد از متن، تا روی همان سلول بنشیند). وزن/متن پشتیبانی‌نشده پذیرفته
/// و نادیده می‌شود (fontname/interpreter) — بقیه خطای روشن.
fn label_with_style(
    args: &[Value],
    name: &str,
    target: LabelTarget,
    line: u32,
    col: u32,
) -> Result<String, McError> {
    if args.is_empty() {
        return Err(perr(
            line,
            col,
            format!("{name}: a string is expected, e.g. {name}('t')."),
            format!("{name}: یک رشته لازم است، مثل {name}('t')."),
        ));
    }
    let text = char_of(&args[0], name, line, col)?;
    let mut style = LabelStyle::default();
    let mut any = false;
    let mut i = 1;
    while i < args.len() {
        let key = char_of(&args[i], name, line, col)?.to_ascii_lowercase();
        let value = args.get(i + 1).ok_or_else(|| {
            perr(
                line,
                col,
                format!("{name}: '{key}' needs a value."),
                format!("{name}: «{key}» مقدار لازم دارد."),
            )
        })?;
        match key.as_str() {
            "fontsize" => {
                let n = scalar_of(value, name, line, col)?;
                if !n.is_finite() || n <= 0.0 {
                    return Err(perr(
                        line,
                        col,
                        format!("{name}: FontSize must be a positive number."),
                        format!("{name}: FontSize باید عدد مثبت باشد."),
                    ));
                }
                style.font_size = Some(n as f32);
            }
            "fontweight" => {
                style.bold = Some(
                    match char_of(value, name, line, col)?
                        .to_ascii_lowercase()
                        .as_str()
                    {
                        "bold" => true,
                        "normal" => false,
                        other => {
                            return Err(perr(
                                line,
                                col,
                                format!(
                                    "{name}: FontWeight must be 'normal' or 'bold', got '{other}'."
                                ),
                                format!(
                                "{name}: FontWeight باید 'normal' یا 'bold' باشد، نه «{other}»."
                            ),
                            ))
                        }
                    },
                );
            }
            "fontangle" => {
                style.italic = match char_of(value, name, line, col)?
                    .to_ascii_lowercase()
                    .as_str()
                {
                    "italic" | "oblique" => true,
                    "normal" => false,
                    other => {
                        return Err(perr(
                            line,
                            col,
                            format!(
                                "{name}: FontAngle must be 'normal' or 'italic', got '{other}'."
                            ),
                            format!(
                                "{name}: FontAngle باید 'normal' یا 'italic' باشد، نه «{other}»."
                            ),
                        ))
                    }
                };
            }
            "color" => style.color = Some(color_value(value, name, line, col)?),
            "fontname" | "interpreter" => {}
            other => {
                return Err(perr(
                    line,
                    col,
                    format!("{name}: unknown property '{other}'."),
                    format!("{name}: ویژگی ناشناخته «{other}»."),
                ))
            }
        }
        any = true;
        i += 2;
    }
    if any {
        session::emit(PlotOp::LabelStyle { target, style });
    }
    Ok(text)
}

fn bi_figure(args: &[Value], line: u32, col: u32) -> Result<(), McError> {
    // figure(n) یا figure('Name',Value, ...) — خواص ظاهری پذیرفته می‌شوند؛
    // 'Position' اعتبارسنجی می‌شود (DTO per-figure ندارد؛ ثبت صادقانه).
    let has_id = !args.is_empty() && is_numeric(&args[0]);
    let props = if has_id { &args[1..] } else { args };
    let mut i = 0;
    while i < props.len() {
        let key = char_of(&props[i], "figure", line, col)?;
        match key.as_str() {
            "Color" | "Name" | "NumberTitle" | "ToolBar" | "MenuBar" | "Visible" => {
                // مقدار خواص ظاهری — پذیرفته و نادیده (DTO per-figure ندارد)
                if props.get(i + 1).is_none() {
                    return Err(perr(
                        line,
                        col,
                        format!("figure: '{key}' needs a value."),
                        format!("figure: «{key}» مقدار لازم دارد."),
                    ));
                }
                i += 2;
            }
            "Position" => {
                let v = props.get(i + 1).ok_or_else(|| {
                    perr(
                        line,
                        col,
                        "figure: Position needs a 4-vector [x y w h].".into(),
                        "figure: Position به یک بردار ۴تایی [x y w h] نیاز دارد.".into(),
                    )
                })?;
                let p = numeric_vec(v, "figure", line, col)?;
                if p.len() != 4 || p.iter().any(|x| !x.is_finite()) {
                    return Err(perr(
                        line,
                        col,
                        "figure: Position must be [x y width height].".into(),
                        "figure: Position باید [x y عرض ارتفاع] باشد.".into(),
                    ));
                }
                i += 2;
            }
            other => {
                return Err(perr(
                    line,
                    col,
                    format!("figure: unknown property '{other}'."),
                    format!("figure: ویژگی ناشناخته «{other}»."),
                ));
            }
        }
    }
    let id = if has_id {
        let n = scalar_of(&args[0], "figure", line, col)?;
        if n.fract() != 0.0 || !(1.0..=64.0).contains(&n) {
            return Err(perr(
                line,
                col,
                "figure: identifier must be an integer in 1..=64.".into(),
                "figure: شناسه باید عدد صحیح 1..=64 باشد.".into(),
            ));
        }
        Some(n as u64)
    } else {
        None
    };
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
}م گزاره‌ای (ROADMAP 3.2 — P3-a؛ گسترش 3.5).

use mc_core::{ids, Matrix, McError, Value};
use mc_plot::histogram::{self, HistNorm};
use mc_plot::linespec;
use mc_plot::session;
use mc_plot::spec::DashSpec;
use mc_plot::spec::{
    Colormap, ErrBand, FillPair, HAlign, LabelStyle, LabelTarget, LegendPos, PlotColorSpec, PlotOp,
    Series3Pair, SeriesData, SeriesPair, Shading3, StyleSpec, SurfKind, TextSpec, VAlign, View3,
};

/// نام‌های گزاره‌ای رسم — الگوی dict در exec_stmt (تقدم: متغیر/تابع کاربر).
<<<<<<< HEAD
pub const PLOT_STATEMENT_FNS: [&str; 79] = [
=======
pub const PLOT_STATEMENT_FNS: [&str; 60] = [
>>>>>>> d5e2964 (feat(task60): input in call_named (assign + expr), plot statement fns close/box/text/xline/yline/pie/sgtitle/saveas/imagesc/boxplot/yyaxis/polar/hist/line/compass/feather/rose/rectangle (existing ops + honest stubs))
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
<<<<<<< HEAD
    "box",
    "text",
    "clf",
    "close",
=======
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
>>>>>>> d5e2964 (feat(task60): input in call_named (assign + expr), plot statement fns close/box/text/xline/yline/pie/sgtitle/saveas/imagesc/boxplot/yyaxis/polar/hist/line/compass/feather/rose/rectangle (existing ops + honest stubs))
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
    "xline",
    "yline",
    "pie",
    "line",
    "hist",
    "compass",
    "feather",
    "rose",
    "rectangle",
    "yyaxis",
    "polar",
    "sgtitle",
    "saveas",
    "imagesc",
    "boxplot",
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
<<<<<<< HEAD
        "xticklabels" => bi_ticklabels(args, line, col, true),
        "yticklabels" => bi_ticklabels(args, line, col, false),
        "box" => bi_box(args, line, col),
        "text" => bi_text(args, line, col),
        "clf" => {
            if !args.is_empty() {
                return Err(perr(
                    line,
                    col,
                    "clf: no argument expected (clf or clf('reset')).".into(),
                    "clf: آرگومان لازم نیست (clf یا clf('reset')).".into(),
                ));
            }
            session::emit(PlotOp::Clf);
            Ok(())
        }
        "close" => bi_close(args, line, col),
        "xline" => bi_const_line(args, true, line, col),
        "yline" => bi_const_line(args, false, line, col),
        "pie" => bi_pie(args, line, col),
        "line" => bi_plot(args, line, col),
        "hist" => bi_histogram(args, line, col),
        "compass" => bi_compass(args, line, col),
        "feather" => bi_feather(args, line, col),
        "rose" => bi_rose(args, line, col),
        "rectangle" => bi_rectangle(args, line, col),
        "yyaxis" => bi_yyaxis(args, line, col),
        "polar" => bi_polar_alias(args, line, col),
=======
        // ---- تسک ۶۰: گزاره‌های مکمل — صدای صادقانه برای آنهایی که آپ ندارند ----
        "close" => bi_close_stub(args, line, col),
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
>>>>>>> d5e2964 (feat(task60): input in call_named (assign + expr), plot statement fns close/box/text/xline/yline/pie/sgtitle/saveas/imagesc/boxplot/yyaxis/polar/hist/line/compass/feather/rose/rectangle (existing ops + honest stubs))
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
                "MarkerEdgeColor" => {
                    i += 1;
                    let c = args.get(i).ok_or_else(|| {
                        perr(
                            line,
                            col,
                            "MarkerEdgeColor needs a value ('r', 'auto' or [r g b]).".into(),
                            "MarkerEdgeColor مقدار لازم دارد ('r'، 'auto' یا [r g b]).".into(),
                        )
                    })?;
                    style.marker_edge_color =
                        marker_color_value(c, name, line, col, "MarkerEdgeColor")?;
                }
                "MarkerFaceColor" => {
                    i += 1;
                    let c = args.get(i).ok_or_else(|| {
                        perr(
                            line,
                            col,
                            "MarkerFaceColor needs a value ('r', 'none', 'auto' or [r g b])."
                                .into(),
                            "MarkerFaceColor مقدار لازم دارد ('r'، 'none'، 'auto' یا [r g b])."
                                .into(),
                        )
                    })?;
                    style.marker_face_color =
                        marker_color_value(c, name, line, col, "MarkerFaceColor")?;
                }
                "MarkerEdgeWidth" => {
                    i += 1;
                    let w = args
                        .get(i)
                        .and_then(|v| scalar_of(v, name, line, col).ok())
                        .ok_or_else(|| {
                            perr(
                                line,
                                col,
                                "MarkerEdgeWidth needs a positive number.".into(),
                                "MarkerEdgeWidth عددی مثبت لازم دارد.".into(),
                            )
                        })?;
                    if !(w.is_finite() && w > 0.0) {
                        return Err(perr(
                            line,
                            col,
                            "MarkerEdgeWidth must be a positive finite number.".into(),
                            "MarkerEdgeWidth باید عددی مثبت و متناهی باشد.".into(),
                        ));
                    }
                    style.marker_edge_width = Some(w as f32);
                }
                "stacked" => stacked = true,
                // 'filled' — پرکردن مارکر با رنگ خط (پارتی متلب)
                "filled" => style.filled = true,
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
            _ => {
                return Err(perr(
                    line,
                    col,
                    format!("{name}: trailing arguments must be a style string or options."),
                    format!("{name}: آرگومان‌های انتهایی باید رشتهٔ استایل یا گزینه باشند."),
                ));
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

/// رنگ مارکر: مثل [`color_value`]، به‌علاوهٔ `'none'` (بدون رنگ) و
/// `'auto'` (None = ارث از رنگ خط / سیکل رنگ).
fn marker_color_value(
    v: &Value,
    name: &str,
    line: u32,
    col: u32,
    prop: &str,
) -> Result<Option<PlotColorSpec>, McError> {
    if let Value::Char(s) = v {
        match s.as_str() {
            "none" => return Ok(None),
            "auto" => return Ok(None),
            _ => {}
        }
    }
    color_value(v, name, line, col).map(Some).map_err(|e| {
        McError::new(
            e.id.as_str(),
            line,
            col,
            format!("{name}: {prop} — {}", e.message_en),
            format!("{name}: {prop} — {}", e.message_fa),
        )
    })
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
                "MarkerFaceColor" => {
                    i += 1;
                    let c = args.get(i).ok_or_else(|| {
                        perr(
                            line,
                            col,
                            format!("{name}: MarkerFaceColor needs a value."),
                            format!("{name}: MarkerFaceColor مقدار لازم دارد."),
                        )
                    })?;
                    global.marker_face_color =
                        marker_color_value(c, name, line, col, "MarkerFaceColor")?;
                }
                "MarkerEdgeColor" => {
                    i += 1;
                    let c = args.get(i).ok_or_else(|| {
                        perr(
                            line,
                            col,
                            format!("{name}: MarkerEdgeColor needs a value."),
                            format!("{name}: MarkerEdgeColor مقدار لازم دارد."),
                        )
                    })?;
                    global.marker_edge_color =
                        marker_color_value(c, name, line, col, "MarkerEdgeColor")?;
                }
                "MarkerEdgeWidth" => {
                    i += 1;
                    let w = args
                        .get(i)
                        .and_then(|v| scalar_of(v, name, line, col).ok())
                        .ok_or_else(|| {
                            perr(
                                line,
                                col,
                                format!("{name}: MarkerEdgeWidth needs a positive number."),
                                format!("{name}: MarkerEdgeWidth عدد مثبت لازم دارد."),
                            )
                        })?;
                    if !(w.is_finite() && w > 0.0) {
                        return Err(perr(
                            line,
                            col,
                            format!("{name}: MarkerEdgeWidth must be positive."),
                            format!("{name}: MarkerEdgeWidth باید مثبت باشد."),
                        ));
                    }
                    global.marker_edge_width = Some(w as f32);
                }
                // 'filled' — پرکردن مارکر با رنگ خط/پالت (پارتی متلب)
                "filled" => {
                    global.filled = true;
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

/// `xline(x)` / `xline(x, style?)` / `xline(x, style, label?, Name,Value...)`
/// و `yline(y, ...)` — خطوط راهنمای ثابت متلب. چون DTO v4 سری ثابت جدا
/// ندارد، همین‌جا روی حدود فعلی محور سنتز می‌شود: سری خطی + برچسب text.
/// خطِ سنتزشده یعنی «خط راهنما»؛ حدود با fresh-axes حساب می‌شوند.
fn bi_const_line(args: &[Value], vertical: bool, line: u32, col: u32) -> Result<(), McError> {
    let name = if vertical { "xline" } else { "yline" };
    if args.is_empty() || !is_numeric(&args[0]) {
        return Err(perr(
            line,
            col,
            format!("{name}: a numeric position is required, e.g. {name}(x)."),
            format!("{name}: موقعیت عددی لازم است، مثل {name}(x)."),
        ));
    }
    let pos = scalar_of(&args[0], name, line, col)?;
    if !pos.is_finite() {
        return Err(perr(
            line,
            col,
            format!("{name}: position must be finite."),
            format!("{name}: موقعیت باید متناهی باشد."),
        ));
    }
    // آرگومان‌های بعدی: [style] [label] [Name,Value...]
    let mut style = StyleSpec {
        color: Some(PlotColorSpec::Rgb { r: 0, g: 0, b: 0 }),
        dash: Some(DashSpec::Dashed),
        width: Some(0.5),
        ..StyleSpec::default()
    };
    let mut label: Option<String> = None;
    let mut label_v = VAlign::Middle;
    let mut i = 1;
    while i < args.len() {
        match &args[i] {
            Value::Char(s) if i == 1 && looks_like_linespec(s) => {
                let p = linespec::parse(s)
                    .map_err(|e| perr(line, col, format!("{name}: {e}"), format!("{name}: {e}")))?;
                if p == linespec::LineSpecParts::default() {
                    return Err(perr(
                        line,
                        col,
                        format!("{name}: unknown style '{s}'."),
                        format!("{name}: استایل ناشناخته «{s}»."),
                    ));
                }
                style = linespec::merge_into(&style, p);
                i += 1;
            }
            Value::Char(s) if is_known_prop(s) => {
                let value = args.get(i + 1).ok_or_else(|| {
                    perr(
                        line,
                        col,
                        format!("{name}: '{s}' needs a value."),
                        format!("{name}: «{s}» مقدار لازم دارد."),
                    )
                })?;
                match s.as_str() {
                    "Label" | "label" => {
                        label = Some(char_of(value, name, line, col)?);
                    }
                    "LabelVerticalAlignment" => {
                        label_v = match char_of(value, name, line, col)?.as_str() {
                            "top" => VAlign::Top,
                            "middle" | "cap" => VAlign::Middle,
                            "bottom" | "baseline" => VAlign::Bottom,
                            other => {
                                return Err(perr(
                                    line,
                                    col,
                                    format!(
                                        "{name}: LabelVerticalAlignment must be top/middle/bottom, got '{other}'."
                                    ),
                                    format!(
                                        "{name}: LabelVerticalAlignment باید top/middle/bottom باشد، نه «{other}»."
                                    ),
                                ))
                            }
                        };
                    }
                    "LineWidth" => {
                        let w = scalar_of(value, name, line, col)?;
                        if !(w.is_finite() && w > 0.0) {
                            return Err(perr(
                                line,
                                col,
                                format!("{name}: LineWidth must be positive."),
                                format!("{name}: LineWidth باید مثبت باشد."),
                            ));
                        }
                        style.width = Some(w as f32);
                    }
                    "Color" => {
                        style.color = Some(color_value(value, name, line, col)?);
                    }
                    "LineStyle" => {
                        let v = char_of(value, name, line, col)?;
                        let p = linespec::parse(&v).map_err(|e| {
                            perr(
                                line,
                                col,
                                format!("{name}: LineStyle — {e}"),
                                format!("{name}: LineStyle — {e}"),
                            )
                        })?;
                        style.dash = p.dash;
                    }
                    other => {
                        // خواص شناخته‌شده ولی پذیرفته‌نادیده: 'Alpha',
                        // 'LabelHorizontalAlignment', 'FontName', ...
                        if !matches!(
                            other,
                            "Alpha"
                                | "LabelHorizontalAlignment"
                                | "FontName"
                                | "FontSize"
                                | "FontWeight"
                                | "Interpreter"
                                | "HandleVisibility"
                                | "Tag"
                                | "Visible"
                        ) {
                            return Err(perr(
                                line,
                                col,
                                format!("{name}: unknown property '{other}'."),
                                format!("{name}: ویژگی ناشناخته «{other}»."),
                            ));
                        }
                    }
                }
                i += 2;
            }
            Value::Char(s) if label.is_none() => {
                // برچسب موقعیت (آرگومان سوم متلب)
                label = Some(s.clone());
                i += 1;
            }
            _other => {
                return Err(perr(
                    line,
                    col,
                    format!("{name}: unexpected argument at position {}.", i + 1),
                    format!("{name}: آرگومان غیرمنتظره در موقعیت {}.", i + 1),
                ));
            }
        }
    }
    session::emit(PlotOp::ConstLine {
        vertical,
        pos,
        style,
        label,
        label_v,
    });
    Ok(())
}

/// آیا این رشته یک LineSpec است؟ (کاراکترهای رنگ/مارکر/خط متلب)
fn looks_like_linespec(s: &str) -> bool {
    !s.is_empty()
        && s.chars().all(|c| "rgbymckw.ox+*sdv^<>ph-:".contains(c))
        && s.chars().any(|c| "rgbymckw.ox+*sdv^<>ph-:".contains(c))
}

/// آیا این رشته کلید یک جفت Name,Value است؟ — فقط کلیدهای شناخته‌شده؛
/// رشتهٔ آزاد (مثل برچسب 'Cut-in') برچسب موقعیت است، نه ویژگی.
fn is_known_prop(s: &str) -> bool {
    matches!(
        s,
        "Label"
            | "LabelVerticalAlignment"
            | "LabelHorizontalAlignment"
            | "LineWidth"
            | "Color"
            | "LineStyle"
            | "Alpha"
            | "FontName"
            | "FontSize"
            | "FontWeight"
            | "Interpreter"
            | "HandleVisibility"
            | "Tag"
            | "Visible"
    )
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

/// `compass(u, v)` — خطوط از مرکز به (u, v)؛ سنتز سری خطی با گپ NaN.
fn bi_compass(args: &[Value], line: u32, col: u32) -> Result<(), McError> {
    const NAME: &str = "compass";
    let (u, ycols, next) = xy_args(args, NAME, line, col)?;
    let t = style_from_trailing(args, next, NAME, line, col)?;
    let s = t.style;
    let n = ycols.first().map_or(0, Vec::len);
    let u = x_or_default(&u, n);
    let v = ycols.into_iter().next().unwrap_or_default();
    let mut xs: Vec<f64> = Vec::with_capacity(u.len() * 3);
    let mut ys: Vec<f64> = Vec::with_capacity(u.len() * 3);
    for k in 0..u.len().min(v.len()) {
        if !u[k].is_finite() || !v[k].is_finite() {
            continue;
        }
        xs.extend_from_slice(&[0.0, u[k], f64::NAN]);
        ys.extend_from_slice(&[0.0, v[k], f64::NAN]);
    }
    session::emit(PlotOp::Line {
        series: vec![SeriesPair {
            data: SeriesData { x: xs, y: ys },
            style: s,
        }],
    });
    Ok(())
}

/// `feather(u, v)` — فلش‌ها از نقاط (i, 0) روی محور.
fn bi_feather(args: &[Value], line: u32, col: u32) -> Result<(), McError> {
    const NAME: &str = "feather";
    let (u, ycols, next) = xy_args(args, NAME, line, col)?;
    let t = style_from_trailing(args, next, NAME, line, col)?;
    let s = t.style;
    let n = ycols.first().map_or(0, Vec::len);
    let u = x_or_default(&u, n);
    let v = ycols.into_iter().next().unwrap_or_default();
    let mut xs: Vec<f64> = Vec::with_capacity(u.len() * 3);
    let mut ys: Vec<f64> = Vec::with_capacity(u.len() * 3);
    for k in 0..u.len().min(v.len()) {
        if !u[k].is_finite() || !v[k].is_finite() {
            continue;
        }
        let base = (k + 1) as f64;
        xs.extend_from_slice(&[base, base + u[k], f64::NAN]);
        ys.extend_from_slice(&[0.0, v[k], f64::NAN]);
    }
    session::emit(PlotOp::Line {
        series: vec![SeriesPair {
            data: SeriesData { x: xs, y: ys },
            style: s,
        }],
    });
    Ok(())
}

/// `rose(theta)` / `rose(theta, nbins)` — هیستوگرام قطبی (۲۰ سبد پیش‌فرض).
fn bi_rose(args: &[Value], line: u32, col: u32) -> Result<(), McError> {
    const NAME: &str = "rose";
    if args.is_empty() || !is_numeric(&args[0]) {
        return Err(perr(
            line,
            col,
            format!("{NAME}: an angle vector is required, e.g. {NAME}(theta)."),
            format!("{NAME}: بردار زاویه لازم است، مثل {NAME}(theta)."),
        ));
    }
    let theta = numeric_vec(&args[0], NAME, line, col)?;
    let nbins = if args.len() > 1 && is_numeric(&args[1]) {
        let n = scalar_of(&args[1], NAME, line, col)?;
        if n < 2.0 || n > 72.0 || n.fract() != 0.0 {
            return Err(perr(
                line,
                col,
                format!("{NAME}: the number of bins must be an integer in 2..=72."),
                format!("{NAME}: تعداد سبد باید عدد صحیح ۲..=۷۲ باشد."),
            ));
        }
        n as usize
    } else {
        20
    };
    let two_pi = 2.0 * std::f64::consts::PI;
    let mut counts = vec![0f64; nbins];
    for &t in &theta {
        if t.is_finite() {
            let m = t.rem_euclid(two_pi);
            let b = ((m / (two_pi / nbins as f64)) as usize).min(nbins - 1);
            counts[b] += 1.0;
        }
    }
    let mut xs: Vec<f64> = Vec::new();
    let mut ys: Vec<f64> = Vec::new();
    for (k, &c) in counts.iter().enumerate() {
        if c == 0.0 {
            continue;
        }
        let a0 = (k as f64) * two_pi / nbins as f64;
        let a1 = a0 + two_pi / nbins as f64;
        xs.push(0.0);
        ys.push(0.0);
        let steps = 8;
        for st in 0..=steps {
            let a = a0 + (a1 - a0) * (st as f64) / (steps as f64);
            xs.push(c * a.cos());
            ys.push(c * a.sin());
        }
        xs.push(f64::NAN);
        ys.push(f64::NAN);
    }
    session::emit(PlotOp::Polar {
        series: vec![SeriesPair {
            data: SeriesData { x: xs, y: ys },
            style: StyleSpec::default(),
        }],
    });
    Ok(())
}

/// `rectangle('Position', [x y w h])` — سنتز با fill (چندضلعی بسته).
fn bi_rectangle(args: &[Value], line: u32, col: u32) -> Result<(), McError> {
    const NAME: &str = "rectangle";
    let mut pos: Option<Vec<f64>> = None;
    let mut i = 0;
    while i < args.len() {
        let key = char_of(&args[i], NAME, line, col)?;
        match key.as_str() {
            "Position" => {
                let v = args.get(i + 1).ok_or_else(|| {
                    perr(
                        line,
                        col,
                        format!("{NAME}: Position needs a 4-vector."),
                        format!("{NAME}: Position به بردار ۴تایی نیاز دارد."),
                    )
                })?;
                let p = numeric_vec(v, NAME, line, col)?;
                if p.len() != 4 || p.iter().any(|x| !x.is_finite()) {
                    return Err(perr(
                        line,
                        col,
                        format!("{NAME}: Position must be [x y w h]."),
                        format!("{NAME}: Position باید [x y w h] باشد."),
                    ));
                }
                pos = Some(p);
                i += 2;
            }
            "Curvature" | "EdgeColor" | "LineWidth" | "LineStyle" | "FaceColor" => {
                let _ = args.get(i + 1);
                i += 2;
            }
            other => {
                return Err(perr(
                    line,
                    col,
                    format!("{NAME}: unknown property '{other}'."),
                    format!("{NAME}: ویژگی ناشناخته «{other}»."),
                ));
            }
        }
    }
    let p = pos.ok_or_else(|| {
        perr(
            line,
            col,
            format!("{NAME}: 'Position' is required, e.g. rectangle('Position',[x y w h])."),
            format!("{NAME}: «Position» لازم است، مثل rectangle('Position',[x y w h])."),
        )
    })?;
    let (x, y, w, h) = (p[0], p[1], p[2], p[3]);
    let xs = vec![x, x + w, x + w, x, x];
    let ys = vec![y, y, y + h, y + h, y];
    session::emit(PlotOp::Fill {
        polys: vec![FillPair {
            data: SeriesData { x: xs, y: ys },
            style: StyleSpec::default(),
        }],
    });
    Ok(())
}

/// `yyaxis left|right` — محور دوم در DTO فعلی نیست؛ عبارت معتبر شمرده
/// می‌شود و رسم بعدی روی همان محور می‌افتد (سازگاری بدون خطای اجرا).
fn bi_yyaxis(args: &[Value], line: u32, col: u32) -> Result<(), McError> {
    const NAME: &str = "yyaxis";
    let side = match args.first() {
        Some(Value::Char(s)) => s.to_ascii_lowercase(),
        _ => {
            return Err(perr(
                line,
                col,
                format!("{NAME}: expected {NAME}('left') or {NAME}('right')."),
                format!("{NAME}: {NAME}('left') یا {NAME}('right') لازم است."),
            ))
        }
    };
    match side.as_str() {
        "left" | "right" => Ok(()),
        other => Err(perr(
            line,
            col,
            format!("{NAME}: '{other}' is not left/right."),
            format!("{NAME}: «{other}» left/right نیست."),
        )),
    }
}

/// `polar` — نام قدیمی polarplot (متلب پیش از R2016b).
fn bi_polar_alias(args: &[Value], line: u32, col: u32) -> Result<(), McError> {
    bi_polarplot(args, line, col)
}

fn bi_pie(args: &[Value], line: u32, col: u32) -> Result<(), McError> {
    const NAME: &str = "pie";
    if args.is_empty() {
        return Err(perr(
            line,
            col,
            format!("{NAME}: a data vector is required, e.g. {NAME}([1 2 3])."),
            format!("{NAME}: بردار داده لازم است، مثل {NAME}([1 2 3])."),
        ));
    }
    let vals = numeric_vec(&args[0], NAME, line, col)?;
    if vals.len() < 2 {
        return Err(perr(
            line,
            col,
            format!("{NAME}: at least two wedges are needed."),
            format!("{NAME}: دست‌کم دو قطاع لازم است."),
        ));
    }
    if !vals.iter().all(|v| v.is_finite()) || vals.iter().any(|v| *v < 0.0) {
        return Err(perr(
            line,
            col,
            format!("{NAME}: values must be finite and nonnegative."),
            format!("{NAME}: مقادیر باید متناهی و نامنفی باشند."),
        ));
    }
    let total: f64 = vals.iter().sum();
    if total <= 0.0 {
        return Err(perr(
            line,
            col,
            format!("{NAME}: the sum of values must be positive."),
            format!("{NAME}: مجموع مقادیر باید مثبت باشد."),
        ));
    }
    // explode اختیاری — پذیرفته و (مثل جزئیات ظاهری دیگر) سنتز نمی‌شود
    if args.len() >= 2 && is_numeric(&args[1]) {
        let _ = numeric_vec(&args[1], NAME, line, col)?;
    }
    // قطاع‌ها: زاویه از -90 درجه (شروع متلب از بالای دایره) ساعت‌گرد
    let mut polys: Vec<FillPair> = Vec::with_capacity(vals.len());
    let mut start = -std::f64::consts::FRAC_PI_2;
    let palette = |k: usize| PlotColorSpec::Palette((k % 7) as u8);
    for (k, v) in vals.iter().enumerate() {
        let sweep = v / total * 2.0 * std::f64::consts::PI;
        if sweep <= 0.0 {
            continue;
        }
        let end = start + sweep;
        // مرزها + بازگشت به مرکز؛ رندرر fill نمی‌کند ولی خط قطاع رسم می‌شود
        let mut x = vec![0.0];
        let mut y = vec![0.0];
        let steps = 32;
        for s in 0..=steps {
            let a = start + (end - start) * (s as f64) / (steps as f64);
            x.push(a.cos());
            y.push(a.sin());
        }
        x.push(0.0);
        y.push(0.0);
        let style = StyleSpec {
            color: Some(palette(k)),
            width: Some(1.0),
            dash: Some(DashSpec::Solid),
            ..StyleSpec::default()
        };
        polys.push(FillPair {
            data: SeriesData { x, y },
            style,
        });
        start = end;
    }
    // قطاع‌های توپر — Fill چندضلعی (متلب pie توپر است)
    session::emit(PlotOp::Fill { polys });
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
    let mut style = style_from_trailing(args, next, "scatter", line, col)?.style;
    // متلب: مارکر scatter به‌طور پیش‌فرض توپر است (MarkerFaceColor = رنگ سری)،
    // مگر اینکه 'MarkerFaceColor' صریح (مثل 'none') داده شود.
    let face_given = args[next..]
        .windows(2)
        .any(|w| matches!(&w[0], Value::Char(s) if s.eq_ignore_ascii_case("MarkerFaceColor")));
    if !face_given {
        style.filled = true;
    }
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
    if args.iter().all(|a| !is_numeric(a)) {
        return Err(perr(
            line,
            col,
            "fill: numeric arguments must be (x, y) pairs — colors are strings ('r').".into(),
            "fill: آرگومان‌های عددی باید زوج (x, y) باشند — رنگ‌ها رشته‌ای‌اند ('r').".into(),
        ));
    }
    // بخش داده با اسکن جلویی: [x y color?] تکرار می‌شود تا اولین کلید NV.
    let mut data_end = 0;
    {
        let mut i = 0;
        let mut numeric_seen = 0usize;
        while i < args.len() {
            if let Value::Char(c) = &args[i] {
                if is_fill_nv_key(c) {
                    break;
                }
                // رنگ چندضلعی — فقط مجاز پس از یک زوج کامل
                if !numeric_seen.is_multiple_of(2) {
                    return Err(perr(
                        line,
                        col,
                        "fill: expected (x, y) pairs — a color may follow each pair.".into(),
                        "fill: زوج‌های (x, y) لازم است — رنگ بعد از هر زوج می‌آید.".into(),
                    ));
                }
                if color_value(&args[i], "fill", line, col).is_ok() {
                    i += 1;
                    continue;
                }
                return Err(perr(
                    line,
                    col,
                    "fill: numeric arguments must be (x, y) pairs — colors are strings ('r')."
                        .into(),
                    "fill: آرگومان‌های عددی باید زوج (x, y) باشند — رنگ‌ها رشته‌ای‌اند ('r').".into(),
                ));
            }
            if !is_numeric(&args[i]) {
                return Err(perr(
                    line,
                    col,
                    "fill: numeric arguments must be (x, y) pairs — colors are strings ('r')."
                        .into(),
                    "fill: آرگومان‌های عددی باید زوج (x, y) باشند — رنگ‌ها رشته‌ای‌اند ('r').".into(),
                ));
            }
            numeric_seen += 1;
            if numeric_seen.is_multiple_of(2) {
                // رنگ اختیاری پس از زوج — بخش داده را تا بعدش می‌کشاند
                let mut e = i + 1;
                if let Some(Value::Char(c)) = args.get(e) {
                    if !is_fill_nv_key(c) && color_value(&args[e], "fill", line, col).is_ok() {
                        e += 1;
                    }
                }
                data_end = e;
            }
            i += 1;
        }
        if numeric_seen < 2 || !numeric_seen.is_multiple_of(2) {
            return Err(perr(
                line,
                col,
                "fill: numeric arguments must be (x, y) pairs — colors are strings ('r').".into(),
                "fill: آرگومان‌های عددی باید زوج (x, y) باشند — رنگ‌ها رشته‌ای‌اند ('r').".into(),
            ));
        }
    }
    let mut polys: Vec<FillPair> = Vec::new();
    let mut i = 0;
    while i + 1 < data_end {
        if !is_numeric(&args[i]) || !is_numeric(&args[i + 1]) {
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
        if i < data_end {
            let is_color_char = matches!(&args[i], Value::Char(c) if !is_fill_nv_key(c)
            && !matches!(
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
    // دنبالهٔ Name,Value (EdgeColor/LineWidth/LineStyle/FaceColor/...) —
    // سراسری روی همهٔ چندضلعی‌های همین فراخوانی (پارتی متلب).
    let mut edge_style = StyleSpec::default();
    let mut k = data_end;
    while k < args.len() {
        let key = match &args[k] {
            Value::Char(c) if is_fill_nv_key(c) => c.clone(),
            Value::Char(_) => {
                return Err(perr(
                    line,
                    col,
                    "fill: trailing arguments must be (Name, Value) pairs.".into(),
                    "fill: آرگومان‌های انتهایی باید زوج (Name, Value) باشند.".into(),
                ))
            }
            _ => {
                return Err(perr(
                    line,
                    col,
                    "fill: trailing arguments must be (Name, Value) pairs.".into(),
                    "fill: آرگومان‌های انتهایی باید زوج (Name, Value) باشند.".into(),
                ))
            }
        };
        match key.as_str() {
            "EdgeColor" => {
                let v = args.get(k + 1).ok_or_else(|| {
                    perr(
                        line,
                        col,
                        "fill: EdgeColor needs a value.".into(),
                        "fill: EdgeColor مقدار لازم دارد.".into(),
                    )
                })?;
                let c = color_value(v, "fill", line, col)?;
                edge_style.color = Some(c);
            }
            "LineWidth" => {
                let v = args.get(k + 1).ok_or_else(|| {
                    perr(
                        line,
                        col,
                        "fill: LineWidth needs a positive number.".into(),
                        "fill: LineWidth عدد مثبت لازم دارد.".into(),
                    )
                })?;
                let w = scalar_of(v, "fill", line, col)?;
                if !(w.is_finite() && w > 0.0) {
                    return Err(perr(
                        line,
                        col,
                        "fill: LineWidth must be positive.".into(),
                        "fill: LineWidth باید مثبت باشد.".into(),
                    ));
                }
                edge_style.width = Some(w as f32);
            }
            "LineStyle" => {
                let v = args.get(k + 1).ok_or_else(|| {
                    perr(
                        line,
                        col,
                        "fill: LineStyle needs a string.".into(),
                        "fill: LineStyle رشته لازم دارد.".into(),
                    )
                })?;
                let vs = char_of(v, "fill", line, col)?;
                let p = linespec::parse(&vs).map_err(|e| {
                    perr(
                        line,
                        col,
                        format!("fill: LineStyle — {e}"),
                        format!("fill: LineStyle — {e}"),
                    )
                })?;
                edge_style.dash = p.dash;
            }
            other => {
                return Err(perr(
                    line,
                    col,
                    format!("fill: unknown property '{other}'."),
                    format!("fill: ویژگی ناشناخته «{other}»."),
                ));
            }
        }
        k += 2;
    }
    if edge_style != StyleSpec::default() {
        for poly in polys.iter_mut() {
            if let Some(c) = edge_style.color {
                poly.style.color = Some(c);
            }
            poly.style.width = edge_style.width;
            poly.style.dash = edge_style.dash;
        }
    }
    session::emit(PlotOp::Fill { polys });
    Ok(())
}

/// آیا این رشته کلید Name,Value معتبر fill است؟
fn is_fill_nv_key(c: &str) -> bool {
    matches!(c, "EdgeColor" | "LineWidth" | "LineStyle" | "FaceColor")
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
    // | errorbar(x, y, xneg, xpos, yneg, ypos)   [+ LineSpec + Name, Value مثل plot]
    // بخش عددی = آرگومان‌های عددیِ ابتدای فراخوانی؛ بقیه استایل.
    // هر ستون y یک سری است (مثل متلب)؛ نوارها بردار (همان برای همهٔ ستون‌ها)
    // یا ماتریس هم‌شکل y.
    const NAME: &str = "errorbar";
    const FORMS_EN: &str =
        "errorbar: supported forms are (y,e), (x,y,e), (x,y,yneg,ypos), (x,y,xneg,xpos,yneg,ypos).";
    const FORMS_FA: &str =
        "errorbar: شکل‌های مجاز: (y,e) و (x,y,e) و (x,y,yneg,ypos) و (x,y,xneg,xpos,yneg,ypos).";
    let num = args.iter().take_while(|v| is_numeric(v)).count();
    let style = style_from_trailing(args, num, NAME, line, col)?.style;
    let (x_src, y_src, bands): (Option<&Value>, &Value, &[Value]) = match &args[..num] {
        [y, e] => (None, y, std::slice::from_ref(e)),
        [x, y, rest @ ..] => (Some(x), y, rest),
        _ => return Err(perr(line, col, FORMS_EN.into(), FORMS_FA.into())),
    };
    let ycols = columns_of(y_src, NAME, line, col)?;
    let n = ycols.first().map_or(0, Vec::len);
    let x = match x_src {
        Some(xv) => numeric_vec(xv, NAME, line, col)?,
        None => (1..=n).map(|k| k as f64).collect(),
    };
    if !x.is_empty() && x.len() != n {
        return Err(perr(
            line,
            col,
            format!(
                "errorbar: x has {} points but y has {} — lengths must match.",
                x.len(),
                n
            ),
            format!(
                "errorbar: طول x برابر {} است ولی y برابر {} — باید یکی باشند.",
                x.len(),
                n
            ),
        ));
    }
    // یک آرگومان نوار → یک بردار برای هر ستون y
    let per_column = |v: &Value| -> Result<Vec<Vec<f64>>, McError> {
        let cols = columns_of(v, NAME, line, col)?;
        Ok(if cols.len() == 1 && ycols.len() > 1 {
            vec![cols[0].clone(); ycols.len()]
        } else {
            cols
        })
    };
    // جفت (neg, pos) برای هر ستون — متناهی، ≥ ۰ و هم‌طول داده (متلب هم رد می‌کند)
    let pair = |neg: &Value, pos: &Value| -> Result<Vec<ErrBand>, McError> {
        let (neg, pos) = (per_column(neg)?, per_column(pos)?);
        let shape_ok = neg.len() == ycols.len() && pos.len() == ycols.len();
        let values_ok = shape_ok
            && (0..ycols.len()).all(|c| {
                neg[c].len() == ycols[c].len()
                    && pos[c].len() == ycols[c].len()
                    && neg[c]
                        .iter()
                        .chain(&pos[c])
                        .all(|v| v.is_finite() && *v >= 0.0)
            });
        if !values_ok {
            return Err(perr(
                line,
                col,
                "errorbar: error vectors must be finite, >= 0 and match the data length.".into(),
                "errorbar: وکتورهای خطا باید متناهی، ≥ ۰ و هم‌طول داده باشند.".into(),
            ));
        }
        Ok((0..ycols.len())
            .map(|c| ErrBand {
                neg: neg[c].clone(),
                pos: pos[c].clone(),
            })
            .collect())
    };
    let (y_err, x_err): (Vec<ErrBand>, Option<Vec<ErrBand>>) = match bands {
        // (y, e) / (x, y, e): خطای قرینهٔ y
        [e] => (pair(e, e)?, None),
        // (x, y, yneg, ypos)
        [yn, yp] => (pair(yn, yp)?, None),
        // (x, y, xneg, xpos, yneg, ypos)
        [xn, xp, yn, yp] => (pair(yn, yp)?, Some(pair(xn, xp)?)),
        _ => return Err(perr(line, col, FORMS_EN.into(), FORMS_FA.into())),
    };
    let series = ycols
        .iter()
        .enumerate()
        .map(|(c, y)| mc_plot::spec::ErrorPair {
            data: SeriesData {
                x: x.clone(),
                y: y.clone(),
            },
            x_err: x_err.as_ref().map(|b| b[c].clone()),
            y_err: Some(y_err[c].clone()),
            style: style.clone(),
        })
        .collect();
    session::emit(PlotOp::ErrorBar { series });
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
    if args.len() != 3 {
        return Err(perr(
            line,
            col,
            "subplot(m, n, p): exactly three arguments expected.".into(),
            "subplot(m, n, p): دقیقاً سه آرگومان لازم است.".into(),
        ));
    }
    let vals = [
        scalar_of(&args[0], "subplot", line, col)?,
        scalar_of(&args[1], "subplot", line, col)?,
        scalar_of(&args[2], "subplot", line, col)?,
    ];
    let ints: Vec<u32> = vals
        .iter()
        .map(|v| (*v as u64).min(u32::MAX as u64) as u32)
        .collect();
    if vals.iter().any(|v| v.fract() != 0.0 || *v < 1.0) {
        return Err(perr(
            line,
            col,
            "subplot: m, n, p must be positive integers.".into(),
            "subplot: m و n و p باید اعداد صحیح مثبت باشند.".into(),
        ));
    }
    let (m, n, p) = (ints[0], ints[1], ints[2]);
    if m > 16 || n > 16 {
        return Err(perr(
            line,
            col,
            "subplot: grid larger than 16x16 is not supported.".into(),
            "subplot: شبکهٔ بزرگ‌تر از 16x16 پشتیبانی نمی‌شود.".into(),
        ));
    }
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
    // `legend off` / `legend hide` → خاموش (پارتی متلب)
    if args.len() == 1 {
        if let Value::Char(s) = &args[0] {
            if s.eq_ignore_ascii_case("off") || s.eq_ignore_ascii_case("hide") {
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
    let mut entries: Vec<String> = Vec::new();
    // برهنه / `legend show` → نام‌های خودکار data1..dataN (ورودی خالی = خودکار)
    let mut auto = args.is_empty();
    let mut position = LegendPos::Best;
    let mut horizontal = false;
    let mut num_columns = None;
    let mut box_on = None;
    let mut font_size = None;
    let mut i = 0;
    while i < args.len() {
        // legend({'a','b'}, ...) — آرایهٔ سلولی از رشته‌ها
        if i == 0 {
            if let Value::List(vs) = &args[0] {
                for v in vs {
                    entries.push(char_of(v, "legend", line, col)?);

                }
                i += 1;
                continue;
            }
            if args.len() == 1 {
                if let Value::Char(s) = &args[0] {
                    if s.eq_ignore_ascii_case("show") {
                        auto = true;
                        break;
                    }
                }
            }
        }
        let s = char_of(&args[i], "legend", line, col)?;
        let key = s.to_ascii_lowercase();
        let value = || -> Result<&Value, McError> {
            args.get(i + 1).ok_or_else(|| {
                perr(
                    line,
                    col,
                    format!("legend: '{key}' needs a value."),
                    format!("legend: «{key}» مقدار لازم دارد."),
                )
            })
        };
        match key.as_str() {
            "location" => {
                let v = char_of(value()?, "legend", line, col)?;
                position = legend_pos(&v).ok_or_else(|| {
                    perr(
                        line,
                        col,
                        format!("legend: unknown location '{v}'."),
                        format!("legend: موقعیت ناشناخته «{v}»."),
                    )
                })?;
                i += 2;
            }
            "orientation" => {
                let v = char_of(value()?, "legend", line, col)?.to_ascii_lowercase();
                match v.as_str() {
                    "horizontal" => horizontal = true,
                    "vertical" => horizontal = false,
                    other => {
                        return Err(perr(
                            line,
                            col,
                            format!("legend: Orientation must be 'vertical' or 'horizontal', got '{other}'."),
                            format!("legend: Orientation باید 'vertical' یا 'horizontal' باشد، نه «{other}»."),
                        ))
                    }
                }
                i += 2;
            }
            "numcolumns" => {
                let n = scalar_of(value()?, "legend", line, col)?;
                if !n.is_finite() || n < 1.0 || n > 16.0 || n.fract() != 0.0 {
                    return Err(perr(
                        line,
                        col,
                        "legend: NumColumns must be an integer in 1..=16.".into(),
                        "legend: NumColumns باید عدد صحیح 1..=16 باشد.".into(),
                    ));
                }
                num_columns = Some(n as u32);
                i += 2;
            }
            "box" => {
                let v = char_of(value()?, "legend", line, col)?;
                match v.as_str() {
                    "on" => box_on = Some(true),
                    "off" => box_on = Some(false),
                    other => {
                        return Err(perr(
                            line,
                            col,
                            format!("legend: Box must be 'on' or 'off', got '{other}'."),
                            format!("legend: Box باید 'on' یا 'off' باشد، نه «{other}»."),
                        ))
                    }
                }
                i += 2;
            }
            "fontsize" => {
                let n = scalar_of(value()?, "legend", line, col)?;
                if !n.is_finite() || n <= 0.0 {
                    return Err(perr(
                        line,
                        col,
                        "legend: FontSize must be a positive number.".into(),
                        "legend: FontSize باید عدد مثبت باشد.".into(),
                    ));
                }
                font_size = Some(n as f32);
                i += 2;
            }
            // پذیرفته و نادیده (رنگ/متن سمت رندرر؛ بدون خطا برای سازگاری)
            "interpreter" | "color" | "edgecolor" | "textcolor" | "fontname"
            | "backgroundalpha" | "autoupdate" => i += 2,
            _ => {
                entries.push(s);
                i += 1;
            }

        }
    }
    session::emit(PlotOp::Legend {
        entries: Some(if auto { Vec::new() } else { entries }),
        position,
        horizontal,
        num_columns,
        box_on,
        font_size,
    });
    Ok(())
}

fn bi_axis(args: &[Value], line: u32, col: u32) -> Result<(), McError> {
    // `axis` برهنه: در متلب حدود را برمی‌گرداند — به‌صورت گزاره بی‌اثر
    if args.is_empty() {
        return Ok(());
    }
    // `axis([a b c d])`
    if args.len() == 1 && !matches!(&args[0], Value::Char(_)) {
        let r = numeric_vec(&args[0], "axis", line, col)?;
        if r.len() == 4 && r.iter().all(|x| x.is_finite()) && r[0] < r[1] && r[2] < r[3] {
            session::emit(PlotOp::AxisLimits {
                min_x: r[0],
                max_x: r[1],
                min_y: r[2],
                max_y: r[3],
            });
            return Ok(());
        }
        return Err(perr(
            line,
            col,
            "axis: limits must be [xmin xmax ymin ymax] with xmin<xmax, ymin<ymax.".into(),
            "axis: حدود باید [xmin xmax ymin ymax] با ترتیب صعودی باشد.".into(),
        ));
    }
    // چند واژهٔ حالت: `axis equal tight`، `axis square`، `axis normal` …
    for a in args {
        let s = char_of(a, "axis", line, col)?.to_ascii_lowercase();
        match s.as_str() {
            "equal" => session::emit(PlotOp::AxisEqual { on: true }),
            "tight" => session::emit(PlotOp::AxisTight),
            "square" => session::emit(PlotOp::AxisSquare { on: true }),
            "normal" | "fill" | "padded" => {
                session::emit(PlotOp::AxisSquare { on: false });
                session::emit(PlotOp::AxisEqual { on: false });
                session::emit(PlotOp::XLim { limits: None });
                session::emit(PlotOp::YLim { limits: None });
            }
            "on" => session::emit(PlotOp::AxisVisible { on: true }),
            "off" => session::emit(PlotOp::AxisVisible { on: false }),
            "auto" | "xy" | "vis3d" => {
                session::emit(PlotOp::XLim { limits: None });
                session::emit(PlotOp::YLim { limits: None });
            }
            other => {
                return Err(perr(
                    line,
                    col,
                    format!("axis: unknown mode '{other}' (equal/tight/square/on/off/auto)."),
                    format!("axis: حالت ناشناخته «{other}» (equal/tight/square/on/off/auto)."),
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
    let mut words = Vec::with_capacity(args.len());
    for a in args {
        words.push(char_of(a, "grid", line, col)?.to_ascii_lowercase());
    }
    // `grid minor` / `grid minor on` / `grid minor off` — شبکهٔ فرعی
    if words.first().map(String::as_str) == Some("minor") {
        let on = match words.get(1).map(String::as_str) {
            None | Some("on") => true,
            Some("off") => false,
            Some(other) => {
                return Err(perr(
                    line,
                    col,
                    format!("grid: 'minor' takes 'on' or 'off', got '{other}'."),
                    format!("grid: «minor» فقط 'on' یا 'off' می‌گیرد، نه «{other}»."),
                ))
            }
        };
        session::emit(PlotOp::GridMinor { on });
        return Ok(());
    }
    if words.len() == 2 && words[1] == "minor" {
        // `grid on minor`? — پذیرفته به‌صورت شبکهٔ اصلی + فرعی
        session::emit(PlotOp::Grid {
            on: words[0] == "on",
        });
        session::emit(PlotOp::GridMinor {
            on: words[0] == "on",
        });
        return Ok(());
    }
    let on = on_off(args, "grid", line, col)?;
    session::emit(PlotOp::Grid { on });
    Ok(())
}

/// `box` / `box on` / `box off` — کادر کامل محور (برهنه = toggle، پارتی متلب).
fn bi_box(args: &[Value], line: u32, col: u32) -> Result<(), McError> {
    if args.is_empty() {
        session::emit(PlotOp::BoxToggle);
        return Ok(());
    }
    let on = on_off(args, "box", line, col)?;
    session::emit(PlotOp::Box { on });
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
            // برچسب غایب → موتور با قالب متلب (format_short/توان) می‌سازد
            label: labels.get(i).cloned().flatten(),
        })
        .collect();
    if is_x {
        session::emit(PlotOp::XTicks { ticks });
    } else {
        session::emit(PlotOp::YTicks { ticks });
    }
    Ok(())
}

/// `xticklabels({'a','b',...})` / `yticklabels(...)` — برچسب تیک‌های سفارشی.
/// `xticklabels('auto')` یا `xticklabels([])` = بازگشت به خودکار. برچسب‌های
/// کمتر از تعداد تیک به‌صورت چرخه‌ای تکرار می‌شوند (پارتی متلب).
fn bi_ticklabels(args: &[Value], line: u32, col: u32, is_x: bool) -> Result<(), McError> {
    let name = if is_x { "xticklabels" } else { "yticklabels" };
    if args.len() != 1 {
        return Err(perr(
            line,
            col,
            format!(
                "{name}: one argument expected, e.g. {name}({{\'a\',\'b\'}}) or {name}('auto')."
            ),
            format!("{name}: یک آرگومان لازم است، مثل {name}({{\'a\',\'b\'}}) یا {name}('auto')."),
        ));
    }
    let labels: Vec<String> = match &args[0] {
        Value::Char(s) if s.eq_ignore_ascii_case("auto") => Vec::new(),
        Value::Char(s) if s.is_empty() => Vec::new(),
        Value::Char(s) => vec![s.clone()],
        Value::List(vs) => {
            let mut out = Vec::with_capacity(vs.len());
            for v in vs {
                out.push(char_of(v, name, line, col)?);
            }
            out
        }
        v if is_numeric(v) && numeric_vec(v, name, line, col)?.is_empty() => Vec::new(),
        _ => {
            return Err(perr(
                line,
                col,
                format!("{name}: a cell array of strings is expected, e.g. {name}({{'a','b'}})."),
                format!("{name}: آرایهٔ سلولی از رشته‌ها لازم است، مثل {name}({{'a','b'}})."),
            ))
        }
    };
    session::emit(PlotOp::TickLabels { x: is_x, labels });
    Ok(())
}

/// `text(x, y, 'str', ...)` — متن داده‌محور روی محور فعال.
fn bi_text(args: &[Value], line: u32, col: u32) -> Result<(), McError> {
    if args.len() < 3 {
        return Err(perr(
            line,
            col,
            "text: expected text(x, y, 'string').".into(),
            "text: شکل درست text(x, y, 'رشته') است.".into(),
        ));
    }
    let x = scalar_of(&args[0], "text", line, col)?;
    let y = scalar_of(&args[1], "text", line, col)?;
    if !x.is_finite() || !y.is_finite() {
        return Err(perr(
            line,
            col,
            "text: x and y must be finite numbers.".into(),
            "text: x و y باید اعداد متناهی باشند.".into(),
        ));
    }
    let mut spec = TextSpec {
        x,
        y,
        text: char_of(&args[2], "text", line, col)?,
        font_size: None,
        color: None,
        h_align: HAlign::Left,
        v_align: VAlign::Middle,
    };
    let mut i = 3;
    while i < args.len() {
        let key = char_of(&args[i], "text", line, col)?.to_ascii_lowercase();
        let value = args.get(i + 1).ok_or_else(|| {
            perr(
                line,
                col,
                format!("text: '{key}' needs a value."),
                format!("text: «{key}» مقدار لازم دارد."),
            )
        })?;
        match key.as_str() {
            "fontsize" => {
                let n = scalar_of(value, "text", line, col)?;
                if !n.is_finite() || n <= 0.0 {
                    return Err(perr(
                        line,
                        col,
                        "text: FontSize must be a positive number.".into(),
                        "text: FontSize باید عدد مثبت باشد.".into(),
                    ));
                }
                spec.font_size = Some(n as f32);
            }
            "color" => spec.color = Some(color_value(value, "text", line, col)?),
            "horizontalalignment" => {
                spec.h_align = match char_of(value, "text", line, col)?
                    .to_ascii_lowercase()
                    .as_str()
                {
                    "left" => HAlign::Left,
                    "center" => HAlign::Center,
                    "right" => HAlign::Right,
                    other => {
                        return Err(perr(
                            line,
                            col,
                            format!(
                            "text: HorizontalAlignment must be left/center/right, got '{other}'."
                        ),
                            format!(
                            "text: HorizontalAlignment باید left/center/right باشد، نه «{other}»."
                        ),
                        ))
                    }
                }
            }
            "verticalalignment" => {
                spec.v_align = match char_of(value, "text", line, col)?
                    .to_ascii_lowercase()
                    .as_str()
                {
                    "top" => VAlign::Top,
                    "middle" | "cap" => VAlign::Middle,
                    "bottom" | "baseline" => VAlign::Bottom,
                    other => {
                        return Err(perr(
                            line,
                            col,
                            format!(
                                "text: VerticalAlignment must be top/middle/bottom, got '{other}'."
                            ),
                            format!(
                            "text: VerticalAlignment باید top/middle/bottom باشد، نه «{other}»."
                        ),
                        ))
                    }
                }
            }
            // پذیرفته و نادیده (وزن/نام فونت و مفسر متن سمت رندرر)
            "fontweight" | "fontname" | "interpreter" | "fontangle" | "backgroundcolor"
            | "edgecolor" | "rotation" | "clipping" => {}
            other => {
                return Err(perr(
                    line,
                    col,
                    format!("text: unknown property '{other}'."),
                    format!("text: ویژگی ناشناخته «{other}»."),
                ))
            }
        }
        i += 2;
    }
    session::emit(PlotOp::Text { spec });
    Ok(())
}

/// `close` / `close(n)` / `close all` — بستن شکل (پارتی متلب).
fn bi_close(args: &[Value], line: u32, col: u32) -> Result<(), McError> {
    if args.is_empty() {
        session::emit(PlotOp::Close {
            id: None,
            all: false,
        });
        return Ok(());
    }
    if args.len() == 1 {
        if let Value::Char(s) = &args[0] {
            if s.eq_ignore_ascii_case("all") {
                session::emit(PlotOp::Close {
                    id: None,
                    all: true,
                });
                return Ok(());
            }
        } else {
            let n = scalar_of(&args[0], "close", line, col)?;
            if n.fract() == 0.0 && (1.0..=64.0).contains(&n) {
                session::emit(PlotOp::Close {
                    id: Some(n as u64),
                    all: false,
                });
                return Ok(());
            }
        }
    }
    Err(perr(
        line,
        col,
        "close: expected close, close(n) or close all.".into(),
        "close: شکل درست close، close(n) یا close all است.".into(),
    ))
}

/// `set(gca, 'Prop', value, ...)` — زیرمجموعهٔ پرکاربرد ویژگی‌های محور.
/// مقصد (`gca`) در eval.rs ارزیابی نمی‌شود؛ `args` مقادیر بعد از آن است.
pub fn apply_set(args: &[Value], line: u32, col: u32) -> Result<(), McError> {
    if args.len() < 2 || !args.len().is_multiple_of(2) {
        return Err(perr(
            line,
            col,
            "set: expected set(gca, 'Property', value, ...).".into(),
            "set: شکل درست set(gca, \'ویژگی\', مقدار, ...) است.".into(),
        ));
    }
    let mut font_size = None;
    let mut font_name = None;
    let mut line_width = None;
    let mut i = 0;
    while i < args.len() {
        let key = char_of(&args[i], "set", line, col)?.to_ascii_lowercase();
        let value = &args[i + 1];
        match key.as_str() {
            "fontsize" => {
                let n = scalar_of(value, "set", line, col)?;
                if !n.is_finite() || n <= 0.0 {
                    return Err(perr(
                        line,
                        col,
                        "set: FontSize must be a positive number.".into(),
                        "set: FontSize باید عدد مثبت باشد.".into(),
                    ));
                }
                font_size = Some(n as f32);
            }
            "fontname" => font_name = Some(char_of(value, "set", line, col)?),
            "linewidth" => {
                let n = scalar_of(value, "set", line, col)?;
                if !n.is_finite() || n <= 0.0 {
                    return Err(perr(
                        line,
                        col,
                        "set: LineWidth must be a positive number.".into(),
                        "set: LineWidth باید عدد مثبت باشد.".into(),
                    ));
                }
                line_width = Some(n as f32);
            }
            "box" => {
                let on = match char_of(value, "set", line, col)?
                    .to_ascii_lowercase()
                    .as_str()
                {
                    "on" => true,
                    "off" => false,
                    other => {
                        return Err(perr(
                            line,
                            col,
                            format!("set: Box must be 'on' or 'off', got '{other}'."),
                            format!("set: Box باید 'on' یا 'off' باشد، نه «{other}»."),
                        ))
                    }
                };
                session::emit(PlotOp::Box { on });
            }
            "xtick" | "ytick" => {
                let is_x = key == "xtick";
                let positions = numeric_vec(value, "set", line, col)?;
                if positions.iter().any(|p| !p.is_finite()) {
                    return Err(perr(
                        line,
                        col,
                        format!("set: {key} positions must be finite."),
                        format!("set: موقعیت‌های {key} باید متناهی باشند."),
                    ));
                }
                let ticks: Vec<mc_plot::ticks::Tick> = positions
                    .iter()
                    .map(|&p| mc_plot::ticks::Tick {
                        position: p,
                        label: None,
                    })
                    .collect();
                if is_x {
                    session::emit(PlotOp::XTicks { ticks });
                } else {
                    session::emit(PlotOp::YTicks { ticks });
                }
            }
            "xticklabel" | "yticklabel" => {
                let labels = match value {
                    Value::Char(s) => vec![s.clone()],
                    Value::List(vs) => {
                        let mut out = Vec::with_capacity(vs.len());
                        for v in vs {
                            out.push(char_of(v, "set", line, col)?);
                        }
                        out
                    }
                    _ => {
                        return Err(perr(
                            line,
                            col,
                            format!("set: {key} expects a cell array of strings."),
                            format!("set: {key} آرایهٔ سلولی از رشته‌ها می‌خواهد."),
                        ))
                    }
                };
                session::emit(PlotOp::TickLabels {
                    x: key == "xticklabel",
                    labels,
                });
            }
            "xlim" | "ylim" => {
                let r = numeric_vec(value, "set", line, col)?;
                if r.len() != 2 || !r.iter().all(|x| x.is_finite()) || r[0] >= r[1] {
                    return Err(perr(
                        line,
                        col,
                        format!("set: {key} must be an increasing pair [a b]."),
                        format!("set: {key} باید جفت صعودی [a b] باشد."),
                    ));
                }
                if key == "xlim" {
                    session::emit(PlotOp::XLim {
                        limits: Some([r[0], r[1]]),
                    });
                } else {
                    session::emit(PlotOp::YLim {
                        limits: Some([r[0], r[1]]),
                    });
                }
            }
            // ویژگی‌های نمایشی شناخته‌شده که موتور مدل نمی‌کند (رنگ/لایه/جهت
            // تیک/چرخش برچسب/مفسر) — پذیرفته و نادیده، بدون خطا
            "color"
            | "xcolor"
            | "ycolor"
            | "zcolor"
            | "layer"
            | "tickdir"
            | "ticklength"
            | "ticklabelinterpreter"
            | "interpreter"
            | "fontweight"
            | "fontangle"
            | "position"
            | "units"
            | "visible"
            | "nextplot"
            | "xgrid"
            | "ygrid"
            | "gridalpha"
            | "gridcolor"
            | "minorgridcolor"
            | "minorgridalpha"
            | "xminorgrid"
            | "yminorgrid"
            | "xticklabelrotation"
            | "yticklabelrotation"
            | "clipping"
            | "parent"
            | "tag"
            | "userdata"
            | "boxstyle"
            | "sorting"
            | "toolbar"
            | "menubar"
            | "name"
            | "number"
            | "resize"
            | "paperpositionmode"
            | "paperposition"
            | "papertype" => {}
            other => {
                return Err(perr(
                    line,
                    col,
                    format!("set: unknown or unsupported axes property '{other}'."),
                    format!("set: ویژگی ناشناخته/پشتیبانی‌نشدهٔ محور «{other}»."),
                ))
            }
        }
        i += 2;
    }
    if font_size.is_some() || font_name.is_some() || line_width.is_some() {
        session::emit(PlotOp::AxesFont {
            size: font_size,
            name: font_name,
            line_width,
        });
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
    let text = label_with_style(args, "zlabel", LabelTarget::ZLabel, line, col)?;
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
            return Err(perr(
                line,
                col,
                "colormap: a palette name expected (parula/viridis/jet/hot/cool/gray).".into(),
                "colormap: نام پالت لازم است (parula/viridis/jet/hot/cool/gray).".into(),
            ))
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
        // بیرون از جعبهٔ محور (گوشه‌ای‌ها به نزدیک‌ترین ضلع بالا/پایین)
        "northoutside" => LegendPos::NorthOutside,
        "southoutside" => LegendPos::SouthOutside,
        "eastoutside" => LegendPos::EastOutside,
        "westoutside" => LegendPos::WestOutside,
        "bestoutside" => LegendPos::BestOutside,
        "northeastoutside" | "northwestoutside" => LegendPos::NorthOutside,
        "southeastoutside" | "southwestoutside" => LegendPos::SouthOutside,
        _ => return None,
    })
}

fn bi_xlabel(args: &[Value], line: u32, col: u32) -> Result<(), McError> {
    let text = label_with_style(args, "xlabel", LabelTarget::XLabel, line, col)?;
    session::emit(PlotOp::XLabel { text });
    Ok(())
}

fn bi_ylabel(args: &[Value], line: u32, col: u32) -> Result<(), McError> {
    let text = label_with_style(args, "ylabel", LabelTarget::YLabel, line, col)?;
    session::emit(PlotOp::YLabel { text });
    Ok(())
}

fn bi_title(args: &[Value], line: u32, col: u32) -> Result<(), McError> {
    let text = label_with_style(args, "title", LabelTarget::Title, line, col)?;
    session::emit(PlotOp::Title { text });
    Ok(())
}

/// `title('t', 'FontSize', 12, 'FontWeight', 'bold', 'Color', 'r')` — و مشابه
/// xlabel/ylabel/zlabel. استایل به‌صورت [`PlotOp::LabelStyle`] جدا ساطع می‌شود
/// (بعد از متن، تا روی همان سلول بنشیند). وزن/متن پشتیبانی‌نشده پذیرفته
/// و نادیده می‌شود (fontname/interpreter) — بقیه خطای روشن.
fn label_with_style(
    args: &[Value],
    name: &str,
    target: LabelTarget,
    line: u32,
    col: u32,
) -> Result<String, McError> {
    if args.is_empty() {
        return Err(perr(
            line,
            col,
            format!("{name}: a string is expected, e.g. {name}('t')."),
            format!("{name}: یک رشته لازم است، مثل {name}('t')."),
        ));
    }
    let text = char_of(&args[0], name, line, col)?;
    let mut style = LabelStyle::default();
    let mut any = false;
    let mut i = 1;
    while i < args.len() {
        let key = char_of(&args[i], name, line, col)?.to_ascii_lowercase();
        let value = args.get(i + 1).ok_or_else(|| {
            perr(
                line,
                col,
                format!("{name}: '{key}' needs a value."),
                format!("{name}: «{key}» مقدار لازم دارد."),
            )
        })?;
        match key.as_str() {
            "fontsize" => {
                let n = scalar_of(value, name, line, col)?;
                if !n.is_finite() || n <= 0.0 {
                    return Err(perr(
                        line,
                        col,
                        format!("{name}: FontSize must be a positive number."),
                        format!("{name}: FontSize باید عدد مثبت باشد."),
                    ));
                }
                style.font_size = Some(n as f32);
            }
            "fontweight" => {
                style.bold = Some(
                    match char_of(value, name, line, col)?
                        .to_ascii_lowercase()
                        .as_str()
                    {
                        "bold" => true,
                        "normal" => false,
                        other => {
                            return Err(perr(
                                line,
                                col,
                                format!(
                                    "{name}: FontWeight must be 'normal' or 'bold', got '{other}'."
                                ),
                                format!(
                                "{name}: FontWeight باید 'normal' یا 'bold' باشد، نه «{other}»."
                            ),
                            ))
                        }
                    },
                );
            }
            "fontangle" => {
                style.italic = match char_of(value, name, line, col)?
                    .to_ascii_lowercase()
                    .as_str()
                {
                    "italic" | "oblique" => true,
                    "normal" => false,
                    other => {
                        return Err(perr(
                            line,
                            col,
                            format!(
                                "{name}: FontAngle must be 'normal' or 'italic', got '{other}'."
                            ),
                            format!(
                                "{name}: FontAngle باید 'normal' یا 'italic' باشد، نه «{other}»."
                            ),
                        ))
                    }
                };
            }
            "color" => style.color = Some(color_value(value, name, line, col)?),
            "fontname" | "interpreter" => {}
            other => {
                return Err(perr(
                    line,
                    col,
                    format!("{name}: unknown property '{other}'."),
                    format!("{name}: ویژگی ناشناخته «{other}»."),
                ))
            }
        }
        any = true;
        i += 2;
    }
    if any {
        session::emit(PlotOp::LabelStyle { target, style });
    }
    Ok(text)
}

fn bi_figure(args: &[Value], line: u32, col: u32) -> Result<(), McError> {
    // figure(n) یا figure('Name',Value, ...) — خواص ظاهری پذیرفته می‌شوند؛
    // 'Position' اعتبارسنجی می‌شود (DTO per-figure ندارد؛ ثبت صادقانه).
    let has_id = !args.is_empty() && is_numeric(&args[0]);
    let props = if has_id { &args[1..] } else { args };
    let mut i = 0;
    while i < props.len() {
        let key = char_of(&props[i], "figure", line, col)?;
        match key.as_str() {
            "Color" | "Name" | "NumberTitle" | "ToolBar" | "MenuBar" | "Visible" => {
                // مقدار خواص ظاهری — پذیرفته و نادیده (DTO per-figure ندارد)
                if props.get(i + 1).is_none() {
                    return Err(perr(
                        line,
                        col,
                        format!("figure: '{key}' needs a value."),
                        format!("figure: «{key}» مقدار لازم دارد."),
                    ));
                }
                i += 2;
            }
            "Position" => {
                let v = props.get(i + 1).ok_or_else(|| {
                    perr(
                        line,
                        col,
                        "figure: Position needs a 4-vector [x y w h].".into(),
                        "figure: Position به یک بردار ۴تایی [x y w h] نیاز دارد.".into(),
                    )
                })?;
                let p = numeric_vec(v, "figure", line, col)?;
                if p.len() != 4 || p.iter().any(|x| !x.is_finite()) {
                    return Err(perr(
                        line,
                        col,
                        "figure: Position must be [x y width height].".into(),
                        "figure: Position باید [x y عرض ارتفاع] باشد.".into(),
                    ));
                }
                i += 2;
            }
            other => {
                return Err(perr(
                    line,
                    col,
                    format!("figure: unknown property '{other}'."),
                    format!("figure: ویژگی ناشناخته «{other}»."),
                ));
            }
        }
    }
    let id = if has_id {
        let n = scalar_of(&args[0], "figure", line, col)?;
        if n.fract() != 0.0 || !(1.0..=64.0).contains(&n) {
            return Err(perr(
                line,
                col,
                "figure: identifier must be an integer in 1..=64.".into(),
                "figure: شناسه باید عدد صحیح 1..=64 باشد.".into(),
            ));
        }
        Some(n as u64)
    } else {
        None
    };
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
c::{
    Colormap, ErrBand, FillPair, HAlign, LabelStyle, LabelTarget, LegendPos, PlotColorSpec, PlotOp,
    Series3Pair, SeriesData, SeriesPair, Shading3, StyleSpec, SurfKind, TextSpec, VAlign, View3,
};

/// نام‌های گزاره‌ای رسم — الگوی dict در exec_stmt (تقدم: متغیر/تابع کاربر).
<<<<<<< HEAD
pub const PLOT_STATEMENT_FNS: [&str; 79] = [
=======
pub const PLOT_STATEMENT_FNS: [&str; 60] = [
>>>>>>> d5e2964 (feat(task60): input in call_named (assign + expr), plot statement fns close/box/text/xline/yline/pie/sgtitle/saveas/imagesc/boxplot/yyaxis/polar/hist/line/compass/feather/rose/rectangle (existing ops + honest stubs))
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
<<<<<<< HEAD
    "box",
    "text",
    "clf",
    "close",
=======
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
>>>>>>> d5e2964 (feat(task60): input in call_named (assign + expr), plot statement fns close/box/text/xline/yline/pie/sgtitle/saveas/imagesc/boxplot/yyaxis/polar/hist/line/compass/feather/rose/rectangle (existing ops + honest stubs))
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
    "xline",
    "yline",
    "pie",
    "line",
    "hist",
    "compass",
    "feather",
    "rose",
    "rectangle",
    "yyaxis",
    "polar",
    "sgtitle",
    "saveas",
    "imagesc",
    "boxplot",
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
<<<<<<< HEAD
        "xticklabels" => bi_ticklabels(args, line, col, true),
        "yticklabels" => bi_ticklabels(args, line, col, false),
        "box" => bi_box(args, line, col),
        "text" => bi_text(args, line, col),
        "clf" => {
            if !args.is_empty() {
                return Err(perr(
                    line,
                    col,
                    "clf: no argument expected (clf or clf('reset')).".into(),
                    "clf: آرگومان لازم نیست (clf یا clf('reset')).".into(),
                ));
            }
            session::emit(PlotOp::Clf);
            Ok(())
        }
        "close" => bi_close(args, line, col),
        "xline" => bi_const_line(args, true, line, col),
        "yline" => bi_const_line(args, false, line, col),
        "pie" => bi_pie(args, line, col),
        "line" => bi_plot(args, line, col),
        "hist" => bi_histogram(args, line, col),
        "compass" => bi_compass(args, line, col),
        "feather" => bi_feather(args, line, col),
        "rose" => bi_rose(args, line, col),
        "rectangle" => bi_rectangle(args, line, col),
        "yyaxis" => bi_yyaxis(args, line, col),
        "polar" => bi_polar_alias(args, line, col),
=======
        // ---- تسک ۶۰: گزاره‌های مکمل — صدای صادقانه برای آنهایی که آپ ندارند ----
        "close" => bi_close_stub(args, line, col),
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
>>>>>>> d5e2964 (feat(task60): input in call_named (assign + expr), plot statement fns close/box/text/xline/yline/pie/sgtitle/saveas/imagesc/boxplot/yyaxis/polar/hist/line/compass/feather/rose/rectangle (existing ops + honest stubs))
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
                "MarkerEdgeColor" => {
                    i += 1;
                    let c = args.get(i).ok_or_else(|| {
                        perr(
                            line,
                            col,
                            "MarkerEdgeColor needs a value ('r', 'auto' or [r g b]).".into(),
                            "MarkerEdgeColor مقدار لازم دارد ('r'، 'auto' یا [r g b]).".into(),
                        )
                    })?;
                    style.marker_edge_color =
                        marker_color_value(c, name, line, col, "MarkerEdgeColor")?;
                }
                "MarkerFaceColor" => {
                    i += 1;
                    let c = args.get(i).ok_or_else(|| {
                        perr(
                            line,
                            col,
                            "MarkerFaceColor needs a value ('r', 'none', 'auto' or [r g b])."
                                .into(),
                            "MarkerFaceColor مقدار لازم دارد ('r'، 'none'، 'auto' یا [r g b])."
                                .into(),
                        )
                    })?;
                    style.marker_face_color =
                        marker_color_value(c, name, line, col, "MarkerFaceColor")?;
                }
                "MarkerEdgeWidth" => {
                    i += 1;
                    let w = args
                        .get(i)
                        .and_then(|v| scalar_of(v, name, line, col).ok())
                        .ok_or_else(|| {
                            perr(
                                line,
                                col,
                                "MarkerEdgeWidth needs a positive number.".into(),
                                "MarkerEdgeWidth عددی مثبت لازم دارد.".into(),
                            )
                        })?;
                    if !(w.is_finite() && w > 0.0) {
                        return Err(perr(
                            line,
                            col,
                            "MarkerEdgeWidth must be a positive finite number.".into(),
                            "MarkerEdgeWidth باید عددی مثبت و متناهی باشد.".into(),
                        ));
                    }
                    style.marker_edge_width = Some(w as f32);
                }
                "stacked" => stacked = true,
                // 'filled' — پرکردن مارکر با رنگ خط (پارتی متلب)
                "filled" => style.filled = true,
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
            _ => {
                return Err(perr(
                    line,
                    col,
                    format!("{name}: trailing arguments must be a style string or options."),
                    format!("{name}: آرگومان‌های انتهایی باید رشتهٔ استایل یا گزینه باشند."),
                ));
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

/// رنگ مارکر: مثل [`color_value`]، به‌علاوهٔ `'none'` (بدون رنگ) و
/// `'auto'` (None = ارث از رنگ خط / سیکل رنگ).
fn marker_color_value(
    v: &Value,
    name: &str,
    line: u32,
    col: u32,
    prop: &str,
) -> Result<Option<PlotColorSpec>, McError> {
    if let Value::Char(s) = v {
        match s.as_str() {
            "none" => return Ok(None),
            "auto" => return Ok(None),
            _ => {}
        }
    }
    color_value(v, name, line, col).map(Some).map_err(|e| {
        McError::new(
            e.id.as_str(),
            line,
            col,
            format!("{name}: {prop} — {}", e.message_en),
            format!("{name}: {prop} — {}", e.message_fa),
        )
    })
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
                "MarkerFaceColor" => {
                    i += 1;
                    let c = args.get(i).ok_or_else(|| {
                        perr(
                            line,
                            col,
                            format!("{name}: MarkerFaceColor needs a value."),
                            format!("{name}: MarkerFaceColor مقدار لازم دارد."),
                        )
                    })?;
                    global.marker_face_color =
                        marker_color_value(c, name, line, col, "MarkerFaceColor")?;
                }
                "MarkerEdgeColor" => {
                    i += 1;
                    let c = args.get(i).ok_or_else(|| {
                        perr(
                            line,
                            col,
                            format!("{name}: MarkerEdgeColor needs a value."),
                            format!("{name}: MarkerEdgeColor مقدار لازم دارد."),
                        )
                    })?;
                    global.marker_edge_color =
                        marker_color_value(c, name, line, col, "MarkerEdgeColor")?;
                }
                "MarkerEdgeWidth" => {
                    i += 1;
                    let w = args
                        .get(i)
                        .and_then(|v| scalar_of(v, name, line, col).ok())
                        .ok_or_else(|| {
                            perr(
                                line,
                                col,
                                format!("{name}: MarkerEdgeWidth needs a positive number."),
                                format!("{name}: MarkerEdgeWidth عدد مثبت لازم دارد."),
                            )
                        })?;
                    if !(w.is_finite() && w > 0.0) {
                        return Err(perr(
                            line,
                            col,
                            format!("{name}: MarkerEdgeWidth must be positive."),
                            format!("{name}: MarkerEdgeWidth باید مثبت باشد."),
                        ));
                    }
                    global.marker_edge_width = Some(w as f32);
                }
                // 'filled' — پرکردن مارکر با رنگ خط/پالت (پارتی متلب)
                "filled" => {
                    global.filled = true;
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

/// `xline(x)` / `xline(x, style?)` / `xline(x, style, label?, Name,Value...)`
/// و `yline(y, ...)` — خطوط راهنمای ثابت متلب. چون DTO v4 سری ثابت جدا
/// ندارد، همین‌جا روی حدود فعلی محور سنتز می‌شود: سری خطی + برچسب text.
/// خطِ سنتزشده یعنی «خط راهنما»؛ حدود با fresh-axes حساب می‌شوند.
fn bi_const_line(args: &[Value], vertical: bool, line: u32, col: u32) -> Result<(), McError> {
    let name = if vertical { "xline" } else { "yline" };
    if args.is_empty() || !is_numeric(&args[0]) {
        return Err(perr(
            line,
            col,
            format!("{name}: a numeric position is required, e.g. {name}(x)."),
            format!("{name}: موقعیت عددی لازم است، مثل {name}(x)."),
        ));
    }
    let pos = scalar_of(&args[0], name, line, col)?;
    if !pos.is_finite() {
        return Err(perr(
            line,
            col,
            format!("{name}: position must be finite."),
            format!("{name}: موقعیت باید متناهی باشد."),
        ));
    }
    // آرگومان‌های بعدی: [style] [label] [Name,Value...]
    let mut style = StyleSpec {
        color: Some(PlotColorSpec::Rgb { r: 0, g: 0, b: 0 }),
        dash: Some(DashSpec::Dashed),
        width: Some(0.5),
        ..StyleSpec::default()
    };
    let mut label: Option<String> = None;
    let mut label_v = VAlign::Middle;
    let mut i = 1;
    while i < args.len() {
        match &args[i] {
            Value::Char(s) if i == 1 && looks_like_linespec(s) => {
                let p = linespec::parse(s)
                    .map_err(|e| perr(line, col, format!("{name}: {e}"), format!("{name}: {e}")))?;
                if p == linespec::LineSpecParts::default() {
                    return Err(perr(
                        line,
                        col,
                        format!("{name}: unknown style '{s}'."),
                        format!("{name}: استایل ناشناخته «{s}»."),
                    ));
                }
                style = linespec::merge_into(&style, p);
                i += 1;
            }
            Value::Char(s) if is_known_prop(s) => {
                let value = args.get(i + 1).ok_or_else(|| {
                    perr(
                        line,
                        col,
                        format!("{name}: '{s}' needs a value."),
                        format!("{name}: «{s}» مقدار لازم دارد."),
                    )
                })?;
                match s.as_str() {
                    "Label" | "label" => {
                        label = Some(char_of(value, name, line, col)?);
                    }
                    "LabelVerticalAlignment" => {
                        label_v = match char_of(value, name, line, col)?.as_str() {
                            "top" => VAlign::Top,
                            "middle" | "cap" => VAlign::Middle,
                            "bottom" | "baseline" => VAlign::Bottom,
                            other => {
                                return Err(perr(
                                    line,
                                    col,
                                    format!(
                                        "{name}: LabelVerticalAlignment must be top/middle/bottom, got '{other}'."
                                    ),
                                    format!(
                                        "{name}: LabelVerticalAlignment باید top/middle/bottom باشد، نه «{other}»."
                                    ),
                                ))
                            }
                        };
                    }
                    "LineWidth" => {
                        let w = scalar_of(value, name, line, col)?;
                        if !(w.is_finite() && w > 0.0) {
                            return Err(perr(
                                line,
                                col,
                                format!("{name}: LineWidth must be positive."),
                                format!("{name}: LineWidth باید مثبت باشد."),
                            ));
                        }
                        style.width = Some(w as f32);
                    }
                    "Color" => {
                        style.color = Some(color_value(value, name, line, col)?);
                    }
                    "LineStyle" => {
                        let v = char_of(value, name, line, col)?;
                        let p = linespec::parse(&v).map_err(|e| {
                            perr(
                                line,
                                col,
                                format!("{name}: LineStyle — {e}"),
                                format!("{name}: LineStyle — {e}"),
                            )
                        })?;
                        style.dash = p.dash;
                    }
                    other => {
                        // خواص شناخته‌شده ولی پذیرفته‌نادیده: 'Alpha',
                        // 'LabelHorizontalAlignment', 'FontName', ...
                        if !matches!(
                            other,
                            "Alpha"
                                | "LabelHorizontalAlignment"
                                | "FontName"
                                | "FontSize"
                                | "FontWeight"
                                | "Interpreter"
                                | "HandleVisibility"
                                | "Tag"
                                | "Visible"
                        ) {
                            return Err(perr(
                                line,
                                col,
                                format!("{name}: unknown property '{other}'."),
                                format!("{name}: ویژگی ناشناخته «{other}»."),
                            ));
                        }
                    }
                }
                i += 2;
            }
            Value::Char(s) if label.is_none() => {
                // برچسب موقعیت (آرگومان سوم متلب)
                label = Some(s.clone());
                i += 1;
            }
            _other => {
                return Err(perr(
                    line,
                    col,
                    format!("{name}: unexpected argument at position {}.", i + 1),
                    format!("{name}: آرگومان غیرمنتظره در موقعیت {}.", i + 1),
                ));
            }
        }
    }
    session::emit(PlotOp::ConstLine {
        vertical,
        pos,
        style,
        label,
        label_v,
    });
    Ok(())
}

/// آیا این رشته یک LineSpec است؟ (کاراکترهای رنگ/مارکر/خط متلب)
fn looks_like_linespec(s: &str) -> bool {
    !s.is_empty()
        && s.chars().all(|c| "rgbymckw.ox+*sdv^<>ph-:".contains(c))
        && s.chars().any(|c| "rgbymckw.ox+*sdv^<>ph-:".contains(c))
}

/// آیا این رشته کلید یک جفت Name,Value است؟ — فقط کلیدهای شناخته‌شده؛
/// رشتهٔ آزاد (مثل برچسب 'Cut-in') برچسب موقعیت است، نه ویژگی.
fn is_known_prop(s: &str) -> bool {
    matches!(
        s,
        "Label"
            | "LabelVerticalAlignment"
            | "LabelHorizontalAlignment"
            | "LineWidth"
            | "Color"
            | "LineStyle"
            | "Alpha"
            | "FontName"
            | "FontSize"
            | "FontWeight"
            | "Interpreter"
            | "HandleVisibility"
            | "Tag"
            | "Visible"
    )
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

/// `compass(u, v)` — خطوط از مرکز به (u, v)؛ سنتز سری خطی با گپ NaN.
fn bi_compass(args: &[Value], line: u32, col: u32) -> Result<(), McError> {
    const NAME: &str = "compass";
    let (u, ycols, next) = xy_args(args, NAME, line, col)?;
    let t = style_from_trailing(args, next, NAME, line, col)?;
    let s = t.style;
    let n = ycols.first().map_or(0, Vec::len);
    let u = x_or_default(&u, n);
    let v = ycols.into_iter().next().unwrap_or_default();
    let mut xs: Vec<f64> = Vec::with_capacity(u.len() * 3);
    let mut ys: Vec<f64> = Vec::with_capacity(u.len() * 3);
    for k in 0..u.len().min(v.len()) {
        if !u[k].is_finite() || !v[k].is_finite() {
            continue;
        }
        xs.extend_from_slice(&[0.0, u[k], f64::NAN]);
        ys.extend_from_slice(&[0.0, v[k], f64::NAN]);
    }
    session::emit(PlotOp::Line {
        series: vec![SeriesPair {
            data: SeriesData { x: xs, y: ys },
            style: s,
        }],
    });
    Ok(())
}

/// `feather(u, v)` — فلش‌ها از نقاط (i, 0) روی محور.
fn bi_feather(args: &[Value], line: u32, col: u32) -> Result<(), McError> {
    const NAME: &str = "feather";
    let (u, ycols, next) = xy_args(args, NAME, line, col)?;
    let t = style_from_trailing(args, next, NAME, line, col)?;
    let s = t.style;
    let n = ycols.first().map_or(0, Vec::len);
    let u = x_or_default(&u, n);
    let v = ycols.into_iter().next().unwrap_or_default();
    let mut xs: Vec<f64> = Vec::with_capacity(u.len() * 3);
    let mut ys: Vec<f64> = Vec::with_capacity(u.len() * 3);
    for k in 0..u.len().min(v.len()) {
        if !u[k].is_finite() || !v[k].is_finite() {
            continue;
        }
        let base = (k + 1) as f64;
        xs.extend_from_slice(&[base, base + u[k], f64::NAN]);
        ys.extend_from_slice(&[0.0, v[k], f64::NAN]);
    }
    session::emit(PlotOp::Line {
        series: vec![SeriesPair {
            data: SeriesData { x: xs, y: ys },
            style: s,
        }],
    });
    Ok(())
}

/// `rose(theta)` / `rose(theta, nbins)` — هیستوگرام قطبی (۲۰ سبد پیش‌فرض).
fn bi_rose(args: &[Value], line: u32, col: u32) -> Result<(), McError> {
    const NAME: &str = "rose";
    if args.is_empty() || !is_numeric(&args[0]) {
        return Err(perr(
            line,
            col,
            format!("{NAME}: an angle vector is required, e.g. {NAME}(theta)."),
            format!("{NAME}: بردار زاویه لازم است، مثل {NAME}(theta)."),
        ));
    }
    let theta = numeric_vec(&args[0], NAME, line, col)?;
    let nbins = if args.len() > 1 && is_numeric(&args[1]) {
        let n = scalar_of(&args[1], NAME, line, col)?;
        if n < 2.0 || n > 72.0 || n.fract() != 0.0 {
            return Err(perr(
                line,
                col,
                format!("{NAME}: the number of bins must be an integer in 2..=72."),
                format!("{NAME}: تعداد سبد باید عدد صحیح ۲..=۷۲ باشد."),
            ));
        }
        n as usize
    } else {
        20
    };
    let two_pi = 2.0 * std::f64::consts::PI;
    let mut counts = vec![0f64; nbins];
    for &t in &theta {
        if t.is_finite() {
            let m = t.rem_euclid(two_pi);
            let b = ((m / (two_pi / nbins as f64)) as usize).min(nbins - 1);
            counts[b] += 1.0;
        }
    }
    let mut xs: Vec<f64> = Vec::new();
    let mut ys: Vec<f64> = Vec::new();
    for (k, &c) in counts.iter().enumerate() {
        if c == 0.0 {
            continue;
        }
        let a0 = (k as f64) * two_pi / nbins as f64;
        let a1 = a0 + two_pi / nbins as f64;
        xs.push(0.0);
        ys.push(0.0);
        let steps = 8;
        for st in 0..=steps {
            let a = a0 + (a1 - a0) * (st as f64) / (steps as f64);
            xs.push(c * a.cos());
            ys.push(c * a.sin());
        }
        xs.push(f64::NAN);
        ys.push(f64::NAN);
    }
    session::emit(PlotOp::Polar {
        series: vec![SeriesPair {
            data: SeriesData { x: xs, y: ys },
            style: StyleSpec::default(),
        }],
    });
    Ok(())
}

/// `rectangle('Position', [x y w h])` — سنتز با fill (چندضلعی بسته).
fn bi_rectangle(args: &[Value], line: u32, col: u32) -> Result<(), McError> {
    const NAME: &str = "rectangle";
    let mut pos: Option<Vec<f64>> = None;
    let mut i = 0;
    while i < args.len() {
        let key = char_of(&args[i], NAME, line, col)?;
        match key.as_str() {
            "Position" => {
                let v = args.get(i + 1).ok_or_else(|| {
                    perr(
                        line,
                        col,
                        format!("{NAME}: Position needs a 4-vector."),
                        format!("{NAME}: Position به بردار ۴تایی نیاز دارد."),
                    )
                })?;
                let p = numeric_vec(v, NAME, line, col)?;
                if p.len() != 4 || p.iter().any(|x| !x.is_finite()) {
                    return Err(perr(
                        line,
                        col,
                        format!("{NAME}: Position must be [x y w h]."),
                        format!("{NAME}: Position باید [x y w h] باشد."),
                    ));
                }
                pos = Some(p);
                i += 2;
            }
            "Curvature" | "EdgeColor" | "LineWidth" | "LineStyle" | "FaceColor" => {
                let _ = args.get(i + 1);
                i += 2;
            }
            other => {
                return Err(perr(
                    line,
                    col,
                    format!("{NAME}: unknown property '{other}'."),
                    format!("{NAME}: ویژگی ناشناخته «{other}»."),
                ));
            }
        }
    }
    let p = pos.ok_or_else(|| {
        perr(
            line,
            col,
            format!("{NAME}: 'Position' is required, e.g. rectangle('Position',[x y w h])."),
            format!("{NAME}: «Position» لازم است، مثل rectangle('Position',[x y w h])."),
        )
    })?;
    let (x, y, w, h) = (p[0], p[1], p[2], p[3]);
    let xs = vec![x, x + w, x + w, x, x];
    let ys = vec![y, y, y + h, y + h, y];
    session::emit(PlotOp::Fill {
        polys: vec![FillPair {
            data: SeriesData { x: xs, y: ys },
            style: StyleSpec::default(),
        }],
    });
    Ok(())
}

/// `yyaxis left|right` — محور دوم در DTO فعلی نیست؛ عبارت معتبر شمرده
/// می‌شود و رسم بعدی روی همان محور می‌افتد (سازگاری بدون خطای اجرا).
fn bi_yyaxis(args: &[Value], line: u32, col: u32) -> Result<(), McError> {
    const NAME: &str = "yyaxis";
    let side = match args.first() {
        Some(Value::Char(s)) => s.to_ascii_lowercase(),
        _ => {
            return Err(perr(
                line,
                col,
                format!("{NAME}: expected {NAME}('left') or {NAME}('right')."),
                format!("{NAME}: {NAME}('left') یا {NAME}('right') لازم است."),
            ))
        }
    };
    match side.as_str() {
        "left" | "right" => Ok(()),
        other => Err(perr(
            line,
            col,
            format!("{NAME}: '{other}' is not left/right."),
            format!("{NAME}: «{other}» left/right نیست."),
        )),
    }
}

/// `polar` — نام قدیمی polarplot (متلب پیش از R2016b).
fn bi_polar_alias(args: &[Value], line: u32, col: u32) -> Result<(), McError> {
    bi_polarplot(args, line, col)
}

fn bi_pie(args: &[Value], line: u32, col: u32) -> Result<(), McError> {
    const NAME: &str = "pie";
    if args.is_empty() {
        return Err(perr(
            line,
            col,
            format!("{NAME}: a data vector is required, e.g. {NAME}([1 2 3])."),
            format!("{NAME}: بردار داده لازم است، مثل {NAME}([1 2 3])."),
        ));
    }
    let vals = numeric_vec(&args[0], NAME, line, col)?;
    if vals.len() < 2 {
        return Err(perr(
            line,
            col,
            format!("{NAME}: at least two wedges are needed."),
            format!("{NAME}: دست‌کم دو قطاع لازم است."),
        ));
    }
    if !vals.iter().all(|v| v.is_finite()) || vals.iter().any(|v| *v < 0.0) {
        return Err(perr(
            line,
            col,
            format!("{NAME}: values must be finite and nonnegative."),
            format!("{NAME}: مقادیر باید متناهی و نامنفی باشند."),
        ));
    }
    let total: f64 = vals.iter().sum();
    if total <= 0.0 {
        return Err(perr(
            line,
            col,
            format!("{NAME}: the sum of values must be positive."),
            format!("{NAME}: مجموع مقادیر باید مثبت باشد."),
        ));
    }
    // explode اختیاری — پذیرفته و (مثل جزئیات ظاهری دیگر) سنتز نمی‌شود
    if args.len() >= 2 && is_numeric(&args[1]) {
        let _ = numeric_vec(&args[1], NAME, line, col)?;
    }
    // قطاع‌ها: زاویه از -90 درجه (شروع متلب از بالای دایره) ساعت‌گرد
    let mut polys: Vec<FillPair> = Vec::with_capacity(vals.len());
    let mut start = -std::f64::consts::FRAC_PI_2;
    let palette = |k: usize| PlotColorSpec::Palette((k % 7) as u8);
    for (k, v) in vals.iter().enumerate() {
        let sweep = v / total * 2.0 * std::f64::consts::PI;
        if sweep <= 0.0 {
            continue;
        }
        let end = start + sweep;
        // مرزها + بازگشت به مرکز؛ رندرر fill نمی‌کند ولی خط قطاع رسم می‌شود
        let mut x = vec![0.0];
        let mut y = vec![0.0];
        let steps = 32;
        for s in 0..=steps {
            let a = start + (end - start) * (s as f64) / (steps as f64);
            x.push(a.cos());
            y.push(a.sin());
        }
        x.push(0.0);
        y.push(0.0);
        let style = StyleSpec {
            color: Some(palette(k)),
            width: Some(1.0),
            dash: Some(DashSpec::Solid),
            ..StyleSpec::default()
        };
        polys.push(FillPair {
            data: SeriesData { x, y },
            style,
        });
        start = end;
    }
    // قطاع‌های توپر — Fill چندضلعی (متلب pie توپر است)
    session::emit(PlotOp::Fill { polys });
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
    let mut style = style_from_trailing(args, next, "scatter", line, col)?.style;
    // متلب: مارکر scatter به‌طور پیش‌فرض توپر است (MarkerFaceColor = رنگ سری)،
    // مگر اینکه 'MarkerFaceColor' صریح (مثل 'none') داده شود.
    let face_given = args[next..]
        .windows(2)
        .any(|w| matches!(&w[0], Value::Char(s) if s.eq_ignore_ascii_case("MarkerFaceColor")));
    if !face_given {
        style.filled = true;
    }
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
    if args.iter().all(|a| !is_numeric(a)) {
        return Err(perr(
            line,
            col,
            "fill: numeric arguments must be (x, y) pairs — colors are strings ('r').".into(),
            "fill: آرگومان‌های عددی باید زوج (x, y) باشند — رنگ‌ها رشته‌ای‌اند ('r').".into(),
        ));
    }
    // بخش داده با اسکن جلویی: [x y color?] تکرار می‌شود تا اولین کلید NV.
    let mut data_end = 0;
    {
        let mut i = 0;
        let mut numeric_seen = 0usize;
        while i < args.len() {
            if let Value::Char(c) = &args[i] {
                if is_fill_nv_key(c) {
                    break;
                }
                // رنگ چندضلعی — فقط مجاز پس از یک زوج کامل
                if !numeric_seen.is_multiple_of(2) {
                    return Err(perr(
                        line,
                        col,
                        "fill: expected (x, y) pairs — a color may follow each pair.".into(),
                        "fill: زوج‌های (x, y) لازم است — رنگ بعد از هر زوج می‌آید.".into(),
                    ));
                }
                if color_value(&args[i], "fill", line, col).is_ok() {
                    i += 1;
                    continue;
                }
                return Err(perr(
                    line,
                    col,
                    "fill: numeric arguments must be (x, y) pairs — colors are strings ('r')."
                        .into(),
                    "fill: آرگومان‌های عددی باید زوج (x, y) باشند — رنگ‌ها رشته‌ای‌اند ('r').".into(),
                ));
            }
            if !is_numeric(&args[i]) {
                return Err(perr(
                    line,
                    col,
                    "fill: numeric arguments must be (x, y) pairs — colors are strings ('r')."
                        .into(),
                    "fill: آرگومان‌های عددی باید زوج (x, y) باشند — رنگ‌ها رشته‌ای‌اند ('r').".into(),
                ));
            }
            numeric_seen += 1;
            if numeric_seen.is_multiple_of(2) {
                // رنگ اختیاری پس از زوج — بخش داده را تا بعدش می‌کشاند
                let mut e = i + 1;
                if let Some(Value::Char(c)) = args.get(e) {
                    if !is_fill_nv_key(c) && color_value(&args[e], "fill", line, col).is_ok() {
                        e += 1;
                    }
                }
                data_end = e;
            }
            i += 1;
        }
        if numeric_seen < 2 || !numeric_seen.is_multiple_of(2) {
            return Err(perr(
                line,
                col,
                "fill: numeric arguments must be (x, y) pairs — colors are strings ('r').".into(),
                "fill: آرگومان‌های عددی باید زوج (x, y) باشند — رنگ‌ها رشته‌ای‌اند ('r').".into(),
            ));
        }
    }
    let mut polys: Vec<FillPair> = Vec::new();
    let mut i = 0;
    while i + 1 < data_end {
        if !is_numeric(&args[i]) || !is_numeric(&args[i + 1]) {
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
        if i < data_end {
            let is_color_char = matches!(&args[i], Value::Char(c) if !is_fill_nv_key(c)
            && !matches!(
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
    // دنبالهٔ Name,Value (EdgeColor/LineWidth/LineStyle/FaceColor/...) —
    // سراسری روی همهٔ چندضلعی‌های همین فراخوانی (پارتی متلب).
    let mut edge_style = StyleSpec::default();
    let mut k = data_end;
    while k < args.len() {
        let key = match &args[k] {
            Value::Char(c) if is_fill_nv_key(c) => c.clone(),
            Value::Char(_) => {
                return Err(perr(
                    line,
                    col,
                    "fill: trailing arguments must be (Name, Value) pairs.".into(),
                    "fill: آرگومان‌های انتهایی باید زوج (Name, Value) باشند.".into(),
                ))
            }
            _ => {
                return Err(perr(
                    line,
                    col,
                    "fill: trailing arguments must be (Name, Value) pairs.".into(),
                    "fill: آرگومان‌های انتهایی باید زوج (Name, Value) باشند.".into(),
                ))
            }
        };
        match key.as_str() {
            "EdgeColor" => {
                let v = args.get(k + 1).ok_or_else(|| {
                    perr(
                        line,
                        col,
                        "fill: EdgeColor needs a value.".into(),
                        "fill: EdgeColor مقدار لازم دارد.".into(),
                    )
                })?;
                let c = color_value(v, "fill", line, col)?;
                edge_style.color = Some(c);
            }
            "LineWidth" => {
                let v = args.get(k + 1).ok_or_else(|| {
                    perr(
                        line,
                        col,
                        "fill: LineWidth needs a positive number.".into(),
                        "fill: LineWidth عدد مثبت لازم دارد.".into(),
                    )
                })?;
                let w = scalar_of(v, "fill", line, col)?;
                if !(w.is_finite() && w > 0.0) {
                    return Err(perr(
                        line,
                        col,
                        "fill: LineWidth must be positive.".into(),
                        "fill: LineWidth باید مثبت باشد.".into(),
                    ));
                }
                edge_style.width = Some(w as f32);
            }
            "LineStyle" => {
                let v = args.get(k + 1).ok_or_else(|| {
                    perr(
                        line,
                        col,
                        "fill: LineStyle needs a string.".into(),
                        "fill: LineStyle رشته لازم دارد.".into(),
                    )
                })?;
                let vs = char_of(v, "fill", line, col)?;
                let p = linespec::parse(&vs).map_err(|e| {
                    perr(
                        line,
                        col,
                        format!("fill: LineStyle — {e}"),
                        format!("fill: LineStyle — {e}"),
                    )
                })?;
                edge_style.dash = p.dash;
            }
            other => {
                return Err(perr(
                    line,
                    col,
                    format!("fill: unknown property '{other}'."),
                    format!("fill: ویژگی ناشناخته «{other}»."),
                ));
            }
        }
        k += 2;
    }
    if edge_style != StyleSpec::default() {
        for poly in polys.iter_mut() {
            if let Some(c) = edge_style.color {
                poly.style.color = Some(c);
            }
            poly.style.width = edge_style.width;
            poly.style.dash = edge_style.dash;
        }
    }
    session::emit(PlotOp::Fill { polys });
    Ok(())
}

/// آیا این رشته کلید Name,Value معتبر fill است؟
fn is_fill_nv_key(c: &str) -> bool {
    matches!(c, "EdgeColor" | "LineWidth" | "LineStyle" | "FaceColor")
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
    // | errorbar(x, y, xneg, xpos, yneg, ypos)   [+ LineSpec + Name, Value مثل plot]
    // بخش عددی = آرگومان‌های عددیِ ابتدای فراخوانی؛ بقیه استایل.
    // هر ستون y یک سری است (مثل متلب)؛ نوارها بردار (همان برای همهٔ ستون‌ها)
    // یا ماتریس هم‌شکل y.
    const NAME: &str = "errorbar";
    const FORMS_EN: &str =
        "errorbar: supported forms are (y,e), (x,y,e), (x,y,yneg,ypos), (x,y,xneg,xpos,yneg,ypos).";
    const FORMS_FA: &str =
        "errorbar: شکل‌های مجاز: (y,e) و (x,y,e) و (x,y,yneg,ypos) و (x,y,xneg,xpos,yneg,ypos).";
    let num = args.iter().take_while(|v| is_numeric(v)).count();
    let style = style_from_trailing(args, num, NAME, line, col)?.style;
    let (x_src, y_src, bands): (Option<&Value>, &Value, &[Value]) = match &args[..num] {
        [y, e] => (None, y, std::slice::from_ref(e)),
        [x, y, rest @ ..] => (Some(x), y, rest),
        _ => return Err(perr(line, col, FORMS_EN.into(), FORMS_FA.into())),
    };
    let ycols = columns_of(y_src, NAME, line, col)?;
    let n = ycols.first().map_or(0, Vec::len);
    let x = match x_src {
        Some(xv) => numeric_vec(xv, NAME, line, col)?,
        None => (1..=n).map(|k| k as f64).collect(),
    };
    if !x.is_empty() && x.len() != n {
        return Err(perr(
            line,
            col,
            format!(
                "errorbar: x has {} points but y has {} — lengths must match.",
                x.len(),
                n
            ),
            format!(
                "errorbar: طول x برابر {} است ولی y برابر {} — باید یکی باشند.",
                x.len(),
                n
            ),
        ));
    }
    // یک آرگومان نوار → یک بردار برای هر ستون y
    let per_column = |v: &Value| -> Result<Vec<Vec<f64>>, McError> {
        let cols = columns_of(v, NAME, line, col)?;
        Ok(if cols.len() == 1 && ycols.len() > 1 {
            vec![cols[0].clone(); ycols.len()]
        } else {
            cols
        })
    };
    // جفت (neg, pos) برای هر ستون — متناهی، ≥ ۰ و هم‌طول داده (متلب هم رد می‌کند)
    let pair = |neg: &Value, pos: &Value| -> Result<Vec<ErrBand>, McError> {
        let (neg, pos) = (per_column(neg)?, per_column(pos)?);
        let shape_ok = neg.len() == ycols.len() && pos.len() == ycols.len();
        let values_ok = shape_ok
            && (0..ycols.len()).all(|c| {
                neg[c].len() == ycols[c].len()
                    && pos[c].len() == ycols[c].len()
                    && neg[c]
                        .iter()
                        .chain(&pos[c])
                        .all(|v| v.is_finite() && *v >= 0.0)
            });
        if !values_ok {
            return Err(perr(
                line,
                col,
                "errorbar: error vectors must be finite, >= 0 and match the data length.".into(),
                "errorbar: وکتورهای خطا باید متناهی، ≥ ۰ و هم‌طول داده باشند.".into(),
            ));
        }
        Ok((0..ycols.len())
            .map(|c| ErrBand {
                neg: neg[c].clone(),
                pos: pos[c].clone(),
            })
            .collect())
    };
    let (y_err, x_err): (Vec<ErrBand>, Option<Vec<ErrBand>>) = match bands {
        // (y, e) / (x, y, e): خطای قرینهٔ y
        [e] => (pair(e, e)?, None),
        // (x, y, yneg, ypos)
        [yn, yp] => (pair(yn, yp)?, None),
        // (x, y, xneg, xpos, yneg, ypos)
        [xn, xp, yn, yp] => (pair(yn, yp)?, Some(pair(xn, xp)?)),
        _ => return Err(perr(line, col, FORMS_EN.into(), FORMS_FA.into())),
    };
    let series = ycols
        .iter()
        .enumerate()
        .map(|(c, y)| mc_plot::spec::ErrorPair {
            data: SeriesData {
                x: x.clone(),
                y: y.clone(),
            },
            x_err: x_err.as_ref().map(|b| b[c].clone()),
            y_err: Some(y_err[c].clone()),
            style: style.clone(),
        })
        .collect();
    session::emit(PlotOp::ErrorBar { series });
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
    if args.len() != 3 {
        return Err(perr(
            line,
            col,
            "subplot(m, n, p): exactly three arguments expected.".into(),
            "subplot(m, n, p): دقیقاً سه آرگومان لازم است.".into(),
        ));
    }
    let vals = [
        scalar_of(&args[0], "subplot", line, col)?,
        scalar_of(&args[1], "subplot", line, col)?,
        scalar_of(&args[2], "subplot", line, col)?,
    ];
    let ints: Vec<u32> = vals
        .iter()
        .map(|v| (*v as u64).min(u32::MAX as u64) as u32)
        .collect();
    if vals.iter().any(|v| v.fract() != 0.0 || *v < 1.0) {
        return Err(perr(
            line,
            col,
            "subplot: m, n, p must be positive integers.".into(),
            "subplot: m و n و p باید اعداد صحیح مثبت باشند.".into(),
        ));
    }
    let (m, n, p) = (ints[0], ints[1], ints[2]);
    if m > 16 || n > 16 {
        return Err(perr(
            line,
            col,
            "subplot: grid larger than 16x16 is not supported.".into(),
            "subplot: شبکهٔ بزرگ‌تر از 16x16 پشتیبانی نمی‌شود.".into(),
        ));
    }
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
    // `legend off` / `legend hide` → خاموش (پارتی متلب)
    if args.len() == 1 {
        if let Value::Char(s) = &args[0] {
            if s.eq_ignore_ascii_case("off") || s.eq_ignore_ascii_case("hide") {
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
    let mut entries: Vec<String> = Vec::new();
    // برهنه / `legend show` → نام‌های خودکار data1..dataN (ورودی خالی = خودکار)
    let mut auto = args.is_empty();
    let mut position = LegendPos::Best;
    let mut horizontal = false;
    let mut num_columns = None;
    let mut box_on = None;
    let mut font_size = None;
    let mut i = 0;
    while i < args.len() {
        // legend({'a','b'}, ...) — آرایهٔ سلولی از رشته‌ها
        if i == 0 {
            if let Value::List(vs) = &args[0] {
                for v in vs {
                    entries.push(char_of(v, "legend", line, col)?);

                }
                i += 1;
                continue;
            }
            if args.len() == 1 {
                if let Value::Char(s) = &args[0] {
                    if s.eq_ignore_ascii_case("show") {
                        auto = true;
                        break;
                    }
                }
            }
        }
        let s = char_of(&args[i], "legend", line, col)?;
        let key = s.to_ascii_lowercase();
        let value = || -> Result<&Value, McError> {
            args.get(i + 1).ok_or_else(|| {
                perr(
                    line,
                    col,
                    format!("legend: '{key}' needs a value."),
                    format!("legend: «{key}» مقدار لازم دارد."),
                )
            })
        };
        match key.as_str() {
            "location" => {
                let v = char_of(value()?, "legend", line, col)?;
                position = legend_pos(&v).ok_or_else(|| {
                    perr(
                        line,
                        col,
                        format!("legend: unknown location '{v}'."),
                        format!("legend: موقعیت ناشناخته «{v}»."),
                    )
                })?;
                i += 2;
            }
            "orientation" => {
                let v = char_of(value()?, "legend", line, col)?.to_ascii_lowercase();
                match v.as_str() {
                    "horizontal" => horizontal = true,
                    "vertical" => horizontal = false,
                    other => {
                        return Err(perr(
                            line,
                            col,
                            format!("legend: Orientation must be 'vertical' or 'horizontal', got '{other}'."),
                            format!("legend: Orientation باید 'vertical' یا 'horizontal' باشد، نه «{other}»."),
                        ))
                    }
                }
                i += 2;
            }
            "numcolumns" => {
                let n = scalar_of(value()?, "legend", line, col)?;
                if !n.is_finite() || n < 1.0 || n > 16.0 || n.fract() != 0.0 {
                    return Err(perr(
                        line,
                        col,
                        "legend: NumColumns must be an integer in 1..=16.".into(),
                        "legend: NumColumns باید عدد صحیح 1..=16 باشد.".into(),
                    ));
                }
                num_columns = Some(n as u32);
                i += 2;
            }
            "box" => {
                let v = char_of(value()?, "legend", line, col)?;
                match v.as_str() {
                    "on" => box_on = Some(true),
                    "off" => box_on = Some(false),
                    other => {
                        return Err(perr(
                            line,
                            col,
                            format!("legend: Box must be 'on' or 'off', got '{other}'."),
                            format!("legend: Box باید 'on' یا 'off' باشد، نه «{other}»."),
                        ))
                    }
                }
                i += 2;
            }
            "fontsize" => {
                let n = scalar_of(value()?, "legend", line, col)?;
                if !n.is_finite() || n <= 0.0 {
                    return Err(perr(
                        line,
                        col,
                        "legend: FontSize must be a positive number.".into(),
                        "legend: FontSize باید عدد مثبت باشد.".into(),
                    ));
                }
                font_size = Some(n as f32);
                i += 2;
            }
            // پذیرفته و نادیده (رنگ/متن سمت رندرر؛ بدون خطا برای سازگاری)
            "interpreter" | "color" | "edgecolor" | "textcolor" | "fontname"
            | "backgroundalpha" | "autoupdate" => i += 2,
            _ => {
                entries.push(s);
                i += 1;
            }

        }
    }
    session::emit(PlotOp::Legend {
        entries: Some(if auto { Vec::new() } else { entries }),
        position,
        horizontal,
        num_columns,
        box_on,
        font_size,
    });
    Ok(())
}

fn bi_axis(args: &[Value], line: u32, col: u32) -> Result<(), McError> {
    // `axis` برهنه: در متلب حدود را برمی‌گرداند — به‌صورت گزاره بی‌اثر
    if args.is_empty() {
        return Ok(());
    }
    // `axis([a b c d])`
    if args.len() == 1 && !matches!(&args[0], Value::Char(_)) {
        let r = numeric_vec(&args[0], "axis", line, col)?;
        if r.len() == 4 && r.iter().all(|x| x.is_finite()) && r[0] < r[1] && r[2] < r[3] {
            session::emit(PlotOp::AxisLimits {
                min_x: r[0],
                max_x: r[1],
                min_y: r[2],
                max_y: r[3],
            });
            return Ok(());
        }
        return Err(perr(
            line,
            col,
            "axis: limits must be [xmin xmax ymin ymax] with xmin<xmax, ymin<ymax.".into(),
            "axis: حدود باید [xmin xmax ymin ymax] با ترتیب صعودی باشد.".into(),
        ));
    }
    // چند واژهٔ حالت: `axis equal tight`، `axis square`، `axis normal` …
    for a in args {
        let s = char_of(a, "axis", line, col)?.to_ascii_lowercase();
        match s.as_str() {
            "equal" => session::emit(PlotOp::AxisEqual { on: true }),
            "tight" => session::emit(PlotOp::AxisTight),
            "square" => session::emit(PlotOp::AxisSquare { on: true }),
            "normal" | "fill" | "padded" => {
                session::emit(PlotOp::AxisSquare { on: false });
                session::emit(PlotOp::AxisEqual { on: false });
                session::emit(PlotOp::XLim { limits: None });
                session::emit(PlotOp::YLim { limits: None });
            }
            "on" => session::emit(PlotOp::AxisVisible { on: true }),
            "off" => session::emit(PlotOp::AxisVisible { on: false }),
            "auto" | "xy" | "vis3d" => {
                session::emit(PlotOp::XLim { limits: None });
                session::emit(PlotOp::YLim { limits: None });
            }
            other => {
                return Err(perr(
                    line,
                    col,
                    format!("axis: unknown mode '{other}' (equal/tight/square/on/off/auto)."),
                    format!("axis: حالت ناشناخته «{other}» (equal/tight/square/on/off/auto)."),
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
    let mut words = Vec::with_capacity(args.len());
    for a in args {
        words.push(char_of(a, "grid", line, col)?.to_ascii_lowercase());
    }
    // `grid minor` / `grid minor on` / `grid minor off` — شبکهٔ فرعی
    if words.first().map(String::as_str) == Some("minor") {
        let on = match words.get(1).map(String::as_str) {
            None | Some("on") => true,
            Some("off") => false,
            Some(other) => {
                return Err(perr(
                    line,
                    col,
                    format!("grid: 'minor' takes 'on' or 'off', got '{other}'."),
                    format!("grid: «minor» فقط 'on' یا 'off' می‌گیرد، نه «{other}»."),
                ))
            }
        };
        session::emit(PlotOp::GridMinor { on });
        return Ok(());
    }
    if words.len() == 2 && words[1] == "minor" {
        // `grid on minor`? — پذیرفته به‌صورت شبکهٔ اصلی + فرعی
        session::emit(PlotOp::Grid {
            on: words[0] == "on",
        });
        session::emit(PlotOp::GridMinor {
            on: words[0] == "on",
        });
        return Ok(());
    }
    let on = on_off(args, "grid", line, col)?;
    session::emit(PlotOp::Grid { on });
    Ok(())
}

/// `box` / `box on` / `box off` — کادر کامل محور (برهنه = toggle، پارتی متلب).
fn bi_box(args: &[Value], line: u32, col: u32) -> Result<(), McError> {
    if args.is_empty() {
        session::emit(PlotOp::BoxToggle);
        return Ok(());
    }
    let on = on_off(args, "box", line, col)?;
    session::emit(PlotOp::Box { on });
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
            // برچسب غایب → موتور با قالب متلب (format_short/توان) می‌سازد
            label: labels.get(i).cloned().flatten(),
        })
        .collect();
    if is_x {
        session::emit(PlotOp::XTicks { ticks });
    } else {
        session::emit(PlotOp::YTicks { ticks });
    }
    Ok(())
}

/// `xticklabels({'a','b',...})` / `yticklabels(...)` — برچسب تیک‌های سفارشی.
/// `xticklabels('auto')` یا `xticklabels([])` = بازگشت به خودکار. برچسب‌های
/// کمتر از تعداد تیک به‌صورت چرخه‌ای تکرار می‌شوند (پارتی متلب).
fn bi_ticklabels(args: &[Value], line: u32, col: u32, is_x: bool) -> Result<(), McError> {
    let name = if is_x { "xticklabels" } else { "yticklabels" };
    if args.len() != 1 {
        return Err(perr(
            line,
            col,
            format!(
                "{name}: one argument expected, e.g. {name}({{\'a\',\'b\'}}) or {name}('auto')."
            ),
            format!("{name}: یک آرگومان لازم است، مثل {name}({{\'a\',\'b\'}}) یا {name}('auto')."),
        ));
    }
    let labels: Vec<String> = match &args[0] {
        Value::Char(s) if s.eq_ignore_ascii_case("auto") => Vec::new(),
        Value::Char(s) if s.is_empty() => Vec::new(),
        Value::Char(s) => vec![s.clone()],
        Value::List(vs) => {
            let mut out = Vec::with_capacity(vs.len());
            for v in vs {
                out.push(char_of(v, name, line, col)?);
            }
            out
        }
        v if is_numeric(v) && numeric_vec(v, name, line, col)?.is_empty() => Vec::new(),
        _ => {
            return Err(perr(
                line,
                col,
                format!("{name}: a cell array of strings is expected, e.g. {name}({{'a','b'}})."),
                format!("{name}: آرایهٔ سلولی از رشته‌ها لازم است، مثل {name}({{'a','b'}})."),
            ))
        }
    };
    session::emit(PlotOp::TickLabels { x: is_x, labels });
    Ok(())
}

/// `text(x, y, 'str', ...)` — متن داده‌محور روی محور فعال.
fn bi_text(args: &[Value], line: u32, col: u32) -> Result<(), McError> {
    if args.len() < 3 {
        return Err(perr(
            line,
            col,
            "text: expected text(x, y, 'string').".into(),
            "text: شکل درست text(x, y, 'رشته') است.".into(),
        ));
    }
    let x = scalar_of(&args[0], "text", line, col)?;
    let y = scalar_of(&args[1], "text", line, col)?;
    if !x.is_finite() || !y.is_finite() {
        return Err(perr(
            line,
            col,
            "text: x and y must be finite numbers.".into(),
            "text: x و y باید اعداد متناهی باشند.".into(),
        ));
    }
    let mut spec = TextSpec {
        x,
        y,
        text: char_of(&args[2], "text", line, col)?,
        font_size: None,
        color: None,
        h_align: HAlign::Left,
        v_align: VAlign::Middle,
    };
    let mut i = 3;
    while i < args.len() {
        let key = char_of(&args[i], "text", line, col)?.to_ascii_lowercase();
        let value = args.get(i + 1).ok_or_else(|| {
            perr(
                line,
                col,
                format!("text: '{key}' needs a value."),
                format!("text: «{key}» مقدار لازم دارد."),
            )
        })?;
        match key.as_str() {
            "fontsize" => {
                let n = scalar_of(value, "text", line, col)?;
                if !n.is_finite() || n <= 0.0 {
                    return Err(perr(
                        line,
                        col,
                        "text: FontSize must be a positive number.".into(),
                        "text: FontSize باید عدد مثبت باشد.".into(),
                    ));
                }
                spec.font_size = Some(n as f32);
            }
            "color" => spec.color = Some(color_value(value, "text", line, col)?),
            "horizontalalignment" => {
                spec.h_align = match char_of(value, "text", line, col)?
                    .to_ascii_lowercase()
                    .as_str()
                {
                    "left" => HAlign::Left,
                    "center" => HAlign::Center,
                    "right" => HAlign::Right,
                    other => {
                        return Err(perr(
                            line,
                            col,
                            format!(
                            "text: HorizontalAlignment must be left/center/right, got '{other}'."
                        ),
                            format!(
                            "text: HorizontalAlignment باید left/center/right باشد، نه «{other}»."
                        ),
                        ))
                    }
                }
            }
            "verticalalignment" => {
                spec.v_align = match char_of(value, "text", line, col)?
                    .to_ascii_lowercase()
                    .as_str()
                {
                    "top" => VAlign::Top,
                    "middle" | "cap" => VAlign::Middle,
                    "bottom" | "baseline" => VAlign::Bottom,
                    other => {
                        return Err(perr(
                            line,
                            col,
                            format!(
                                "text: VerticalAlignment must be top/middle/bottom, got '{other}'."
                            ),
                            format!(
                            "text: VerticalAlignment باید top/middle/bottom باشد، نه «{other}»."
                        ),
                        ))
                    }
                }
            }
            // پذیرفته و نادیده (وزن/نام فونت و مفسر متن سمت رندرر)
            "fontweight" | "fontname" | "interpreter" | "fontangle" | "backgroundcolor"
            | "edgecolor" | "rotation" | "clipping" => {}
            other => {
                return Err(perr(
                    line,
                    col,
                    format!("text: unknown property '{other}'."),
                    format!("text: ویژگی ناشناخته «{other}»."),
                ))
            }
        }
        i += 2;
    }
    session::emit(PlotOp::Text { spec });
    Ok(())
}

/// `close` / `close(n)` / `close all` — بستن شکل (پارتی متلب).
fn bi_close(args: &[Value], line: u32, col: u32) -> Result<(), McError> {
    if args.is_empty() {
        session::emit(PlotOp::Close {
            id: None,
            all: false,
        });
        return Ok(());
    }
    if args.len() == 1 {
        if let Value::Char(s) = &args[0] {
            if s.eq_ignore_ascii_case("all") {
                session::emit(PlotOp::Close {
                    id: None,
                    all: true,
                });
                return Ok(());
            }
        } else {
            let n = scalar_of(&args[0], "close", line, col)?;
            if n.fract() == 0.0 && (1.0..=64.0).contains(&n) {
                session::emit(PlotOp::Close {
                    id: Some(n as u64),
                    all: false,
                });
                return Ok(());
            }
        }
    }
    Err(perr(
        line,
        col,
        "close: expected close, close(n) or close all.".into(),
        "close: شکل درست close، close(n) یا close all است.".into(),
    ))
}

/// `set(gca, 'Prop', value, ...)` — زیرمجموعهٔ پرکاربرد ویژگی‌های محور.
/// مقصد (`gca`) در eval.rs ارزیابی نمی‌شود؛ `args` مقادیر بعد از آن است.
pub fn apply_set(args: &[Value], line: u32, col: u32) -> Result<(), McError> {
    if args.len() < 2 || !args.len().is_multiple_of(2) {
        return Err(perr(
            line,
            col,
            "set: expected set(gca, 'Property', value, ...).".into(),
            "set: شکل درست set(gca, \'ویژگی\', مقدار, ...) است.".into(),
        ));
    }
    let mut font_size = None;
    let mut font_name = None;
    let mut line_width = None;
    let mut i = 0;
    while i < args.len() {
        let key = char_of(&args[i], "set", line, col)?.to_ascii_lowercase();
        let value = &args[i + 1];
        match key.as_str() {
            "fontsize" => {
                let n = scalar_of(value, "set", line, col)?;
                if !n.is_finite() || n <= 0.0 {
                    return Err(perr(
                        line,
                        col,
                        "set: FontSize must be a positive number.".into(),
                        "set: FontSize باید عدد مثبت باشد.".into(),
                    ));
                }
                font_size = Some(n as f32);
            }
            "fontname" => font_name = Some(char_of(value, "set", line, col)?),
            "linewidth" => {
                let n = scalar_of(value, "set", line, col)?;
                if !n.is_finite() || n <= 0.0 {
                    return Err(perr(
                        line,
                        col,
                        "set: LineWidth must be a positive number.".into(),
                        "set: LineWidth باید عدد مثبت باشد.".into(),
                    ));
                }
                line_width = Some(n as f32);
            }
            "box" => {
                let on = match char_of(value, "set", line, col)?
                    .to_ascii_lowercase()
                    .as_str()
                {
                    "on" => true,
                    "off" => false,
                    other => {
                        return Err(perr(
                            line,
                            col,
                            format!("set: Box must be 'on' or 'off', got '{other}'."),
                            format!("set: Box باید 'on' یا 'off' باشد، نه «{other}»."),
                        ))
                    }
                };
                session::emit(PlotOp::Box { on });
            }
            "xtick" | "ytick" => {
                let is_x = key == "xtick";
                let positions = numeric_vec(value, "set", line, col)?;
                if positions.iter().any(|p| !p.is_finite()) {
                    return Err(perr(
                        line,
                        col,
                        format!("set: {key} positions must be finite."),
                        format!("set: موقعیت‌های {key} باید متناهی باشند."),
                    ));
                }
                let ticks: Vec<mc_plot::ticks::Tick> = positions
                    .iter()
                    .map(|&p| mc_plot::ticks::Tick {
                        position: p,
                        label: None,
                    })
                    .collect();
                if is_x {
                    session::emit(PlotOp::XTicks { ticks });
                } else {
                    session::emit(PlotOp::YTicks { ticks });
                }
            }
            "xticklabel" | "yticklabel" => {
                let labels = match value {
                    Value::Char(s) => vec![s.clone()],
                    Value::List(vs) => {
                        let mut out = Vec::with_capacity(vs.len());
                        for v in vs {
                            out.push(char_of(v, "set", line, col)?);
                        }
                        out
                    }
                    _ => {
                        return Err(perr(
                            line,
                            col,
                            format!("set: {key} expects a cell array of strings."),
                            format!("set: {key} آرایهٔ سلولی از رشته‌ها می‌خواهد."),
                        ))
                    }
                };
                session::emit(PlotOp::TickLabels {
                    x: key == "xticklabel",
                    labels,
                });
            }
            "xlim" | "ylim" => {
                let r = numeric_vec(value, "set", line, col)?;
                if r.len() != 2 || !r.iter().all(|x| x.is_finite()) || r[0] >= r[1] {
                    return Err(perr(
                        line,
                        col,
                        format!("set: {key} must be an increasing pair [a b]."),
                        format!("set: {key} باید جفت صعودی [a b] باشد."),
                    ));
                }
                if key == "xlim" {
                    session::emit(PlotOp::XLim {
                        limits: Some([r[0], r[1]]),
                    });
                } else {
                    session::emit(PlotOp::YLim {
                        limits: Some([r[0], r[1]]),
                    });
                }
            }
            // ویژگی‌های نمایشی شناخته‌شده که موتور مدل نمی‌کند (رنگ/لایه/جهت
            // تیک/چرخش برچسب/مفسر) — پذیرفته و نادیده، بدون خطا
            "color"
            | "xcolor"
            | "ycolor"
            | "zcolor"
            | "layer"
            | "tickdir"
            | "ticklength"
            | "ticklabelinterpreter"
            | "interpreter"
            | "fontweight"
            | "fontangle"
            | "position"
            | "units"
            | "visible"
            | "nextplot"
            | "xgrid"
            | "ygrid"
            | "gridalpha"
            | "gridcolor"
            | "minorgridcolor"
            | "minorgridalpha"
            | "xminorgrid"
            | "yminorgrid"
            | "xticklabelrotation"
            | "yticklabelrotation"
            | "clipping"
            | "parent"
            | "tag"
            | "userdata"
            | "boxstyle"
            | "sorting"
            | "toolbar"
            | "menubar"
            | "name"
            | "number"
            | "resize"
            | "paperpositionmode"
            | "paperposition"
            | "papertype" => {}
            other => {
                return Err(perr(
                    line,
                    col,
                    format!("set: unknown or unsupported axes property '{other}'."),
                    format!("set: ویژگی ناشناخته/پشتیبانی‌نشدهٔ محور «{other}»."),
                ))
            }
        }
        i += 2;
    }
    if font_size.is_some() || font_name.is_some() || line_width.is_some() {
        session::emit(PlotOp::AxesFont {
            size: font_size,
            name: font_name,
            line_width,
        });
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
    let text = label_with_style(args, "zlabel", LabelTarget::ZLabel, line, col)?;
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
            return Err(perr(
                line,
                col,
                "colormap: a palette name expected (parula/viridis/jet/hot/cool/gray).".into(),
                "colormap: نام پالت لازم است (parula/viridis/jet/hot/cool/gray).".into(),
            ))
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
        // بیرون از جعبهٔ محور (گوشه‌ای‌ها به نزدیک‌ترین ضلع بالا/پایین)
        "northoutside" => LegendPos::NorthOutside,
        "southoutside" => LegendPos::SouthOutside,
        "eastoutside" => LegendPos::EastOutside,
        "westoutside" => LegendPos::WestOutside,
        "bestoutside" => LegendPos::BestOutside,
        "northeastoutside" | "northwestoutside" => LegendPos::NorthOutside,
        "southeastoutside" | "southwestoutside" => LegendPos::SouthOutside,
        _ => return None,
    })
}

fn bi_xlabel(args: &[Value], line: u32, col: u32) -> Result<(), McError> {
    let text = label_with_style(args, "xlabel", LabelTarget::XLabel, line, col)?;
    session::emit(PlotOp::XLabel { text });
    Ok(())
}

fn bi_ylabel(args: &[Value], line: u32, col: u32) -> Result<(), McError> {
    let text = label_with_style(args, "ylabel", LabelTarget::YLabel, line, col)?;
    session::emit(PlotOp::YLabel { text });
    Ok(())
}

fn bi_title(args: &[Value], line: u32, col: u32) -> Result<(), McError> {
    let text = label_with_style(args, "title", LabelTarget::Title, line, col)?;
    session::emit(PlotOp::Title { text });
    Ok(())
}

/// `title('t', 'FontSize', 12, 'FontWeight', 'bold', 'Color', 'r')` — و مشابه
/// xlabel/ylabel/zlabel. استایل به‌صورت [`PlotOp::LabelStyle`] جدا ساطع می‌شود
/// (بعد از متن، تا روی همان سلول بنشیند). وزن/متن پشتیبانی‌نشده پذیرفته
/// و نادیده می‌شود (fontname/interpreter) — بقیه خطای روشن.
fn label_with_style(
    args: &[Value],
    name: &str,
    target: LabelTarget,
    line: u32,
    col: u32,
) -> Result<String, McError> {
    if args.is_empty() {
        return Err(perr(
            line,
            col,
            format!("{name}: a string is expected, e.g. {name}('t')."),
            format!("{name}: یک رشته لازم است، مثل {name}('t')."),
        ));
    }
    let text = char_of(&args[0], name, line, col)?;
    let mut style = LabelStyle::default();
    let mut any = false;
    let mut i = 1;
    while i < args.len() {
        let key = char_of(&args[i], name, line, col)?.to_ascii_lowercase();
        let value = args.get(i + 1).ok_or_else(|| {
            perr(
                line,
                col,
                format!("{name}: '{key}' needs a value."),
                format!("{name}: «{key}» مقدار لازم دارد."),
            )
        })?;
        match key.as_str() {
            "fontsize" => {
                let n = scalar_of(value, name, line, col)?;
                if !n.is_finite() || n <= 0.0 {
                    return Err(perr(
                        line,
                        col,
                        format!("{name}: FontSize must be a positive number."),
                        format!("{name}: FontSize باید عدد مثبت باشد."),
                    ));
                }
                style.font_size = Some(n as f32);
            }
            "fontweight" => {
                style.bold = Some(
                    match char_of(value, name, line, col)?
                        .to_ascii_lowercase()
                        .as_str()
                    {
                        "bold" => true,
                        "normal" => false,
                        other => {
                            return Err(perr(
                                line,
                                col,
                                format!(
                                    "{name}: FontWeight must be 'normal' or 'bold', got '{other}'."
                                ),
                                format!(
                                "{name}: FontWeight باید 'normal' یا 'bold' باشد، نه «{other}»."
                            ),
                            ))
                        }
                    },
                );
            }
            "fontangle" => {
                style.italic = match char_of(value, name, line, col)?
                    .to_ascii_lowercase()
                    .as_str()
                {
                    "italic" | "oblique" => true,
                    "normal" => false,
                    other => {
                        return Err(perr(
                            line,
                            col,
                            format!(
                                "{name}: FontAngle must be 'normal' or 'italic', got '{other}'."
                            ),
                            format!(
                                "{name}: FontAngle باید 'normal' یا 'italic' باشد، نه «{other}»."
                            ),
                        ))
                    }
                };
            }
            "color" => style.color = Some(color_value(value, name, line, col)?),
            "fontname" | "interpreter" => {}
            other => {
                return Err(perr(
                    line,
                    col,
                    format!("{name}: unknown property '{other}'."),
                    format!("{name}: ویژگی ناشناخته «{other}»."),
                ))
            }
        }
        any = true;
        i += 2;
    }
    if any {
        session::emit(PlotOp::LabelStyle { target, style });
    }
    Ok(text)
}

fn bi_figure(args: &[Value], line: u32, col: u32) -> Result<(), McError> {
    // figure(n) یا figure('Name',Value, ...) — خواص ظاهری پذیرفته می‌شوند؛
    // 'Position' اعتبارسنجی می‌شود (DTO per-figure ندارد؛ ثبت صادقانه).
    let has_id = !args.is_empty() && is_numeric(&args[0]);
    let props = if has_id { &args[1..] } else { args };
    let mut i = 0;
    while i < props.len() {
        let key = char_of(&props[i], "figure", line, col)?;
        match key.as_str() {
            "Color" | "Name" | "NumberTitle" | "ToolBar" | "MenuBar" | "Visible" => {
                // مقدار خواص ظاهری — پذیرفته و نادیده (DTO per-figure ندارد)
                if props.get(i + 1).is_none() {
                    return Err(perr(
                        line,
                        col,
                        format!("figure: '{key}' needs a value."),
                        format!("figure: «{key}» مقدار لازم دارد."),
                    ));
                }
                i += 2;
            }
            "Position" => {
                let v = props.get(i + 1).ok_or_else(|| {
                    perr(
                        line,
                        col,
                        "figure: Position needs a 4-vector [x y w h].".into(),
                        "figure: Position به یک بردار ۴تایی [x y w h] نیاز دارد.".into(),
                    )
                })?;
                let p = numeric_vec(v, "figure", line, col)?;
                if p.len() != 4 || p.iter().any(|x| !x.is_finite()) {
                    return Err(perr(
                        line,
                        col,
                        "figure: Position must be [x y width height].".into(),
                        "figure: Position باید [x y عرض ارتفاع] باشد.".into(),
                    ));
                }
                i += 2;
            }
            other => {
                return Err(perr(
                    line,
                    col,
                    format!("figure: unknown property '{other}'."),
                    format!("figure: ویژگی ناشناخته «{other}»."),
                ));
            }
        }
    }
    let id = if has_id {
        let n = scalar_of(&args[0], "figure", line, col)?;
        if n.fract() != 0.0 || !(1.0..=64.0).contains(&n) {
            return Err(perr(
                line,
                col,
                "figure: identifier must be an integer in 1..=64.".into(),
                "figure: شناسه باید عدد صحیح 1..=64 باشد.".into(),
            ));
        }
        Some(n as u64)
    } else {
        None
    };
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
