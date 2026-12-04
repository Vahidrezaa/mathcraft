//! کاهش‌دهندهٔ حالت شکل‌ها — fold مرتب روی دنبالهٔ [`PlotOp`].
//!
//! سمانتیک MATLAB-lite (مستند در COMPATIBILITY):
//! - **یک شکل فعال** + سلول‌های subplot؛ `figure(n)` ایجاد/فعال‌سازی،
//!   `figure` = شناسهٔ تازه. مدیریت کامل شکل‌ها (پنجره‌ها) = نقطهٔ توسعه.
//! - **hold per-axes** (per-cell): خاموش → گزارهٔ داده‌ای بعدی محتوای سلول
//!   را جایگزین می‌کند و سیکل رنگ از صفر؛ روشن → سری اضافه می‌شود
//!   (plot+scatter زیر hold در یک سری‌لست Line متحد می‌شوند — هر سری
//!   استایل خودش را دارد؛ «فقط مارکر» = خط نامرئی).
//! - **fresh-axes روی جایگزینی** (گام 3.5.2): گزارهٔ داده‌ای بدون hold،
//!   حاشیه‌نویسی سلول (legend/title/label/حدود/تیک سفارشی/equal/tight/
//!   log) را هم پاک می‌کند — پارتی متلب؛ grid/visible/hold می‌مانند.
//! - **یک نوع نمودار در هر سلول**: mix نوع‌های غیرخطی زیر hold جایگزین
//!   می‌شود (واگرایی مستند از متلب؛ مسیر افزودنی آینده: `Overlay`).
//! - حدود خودکار به روش **tickaligned** متلب (داده به مضرب‌های تیک باز
//!   می‌شود — `ticks.rs`)؛ `axis tight` چسبیده به داده، `axis([a b c d])`
//!   حدود دستی؛ تیک‌های اصلی/فرعی و برچسب‌ها در لحظهٔ snapshot ساخته و
//!   همراه محور منتقل می‌شوند (قرارداد v4).
//! - دادهٔ خام هر سری در Rust می‌ماند ([`BuiltSeries::raw_x`]) و فقط
//!   نمایشِ LTTB-کاسته انتقال می‌یابد (سند ۰۲ §7).

use crate::histogram::HistNorm;
use crate::lttb;
use crate::palette;
use crate::spec::{
    Colormap, DashSpec, ErrBand, HAlign, LabelStyle, LegendPos, MarkerSpec, PlotColorSpec, PlotOp,
    SeriesData, SeriesPair, Shading3, StyleSpec, SurfKind, TextSpec, VAlign, View3,
};
use crate::ticks::{self, Tick};
use std::collections::BTreeMap;

/// عرض خط پیش‌فرض (متلب: ۰.۵pt).
pub const DEFAULT_WIDTH: f32 = 0.5;
/// اندازهٔ مارکر پیش‌فرض (متلب: ۶pt).
pub const DEFAULT_MARKER_SIZE: f32 = 6.0;
/// فونت محور پیش‌فرض (متلب: ۱۰pt).
pub const DEFAULT_FONT_SIZE: f32 = 10.0;
/// عرض خط محور پیش‌فرض (متلب: ۰.۵pt).
pub const DEFAULT_AXES_LINE_WIDTH: f32 = 0.5;

// ---------------------------------------------------------------------------
// Snapshot — قرینهٔ ۱:۱ از DTO انتقالی (نگاشت مکانیکی در mc-ffi)
// ---------------------------------------------------------------------------

/// یک شکل در لحظهٔ انتقال — شبکهٔ ۱×۱ مستقیم می‌آید، بزرگ‌تر داخل Subplot.
#[derive(Debug, Clone, PartialEq)]
pub struct FigureSnapshot {
    pub figure_id: u64,
    /// شمارهٔ آخرین لمس (صعودی) — بزرگ‌ترین = تازه‌ترین شکل.
    pub touch_seq: u64,
    pub spec: CellSnapshot,
}

/// محتوای یک سلول + محورهایش (نگاشت به `PlotSpec` در mc-ffi).
#[derive(Debug, Clone, PartialEq)]
pub enum CellSnapshot {
    Line {
        series: Vec<SeriesSnapshot>,
        axes: AxesSnapshot,
        legend: Option<LegendSnapshot>,
    },
    Scatter {
        series: Vec<SeriesSnapshot>,
        axes: AxesSnapshot,
        legend: Option<LegendSnapshot>,
    },
    Bar {
        series: Vec<SeriesSnapshot>,
        width: f32,
        horizontal: bool,
        stacked: bool,
        axes: AxesSnapshot,
        legend: Option<LegendSnapshot>,
    },
    Histogram {
        edges: Vec<f64>,
        counts: Vec<f64>,
        norm: HistNorm,
        style: StyleSnapshot,
        axes: AxesSnapshot,
        legend: Option<LegendSnapshot>,
    },
    Area {
        series: Vec<SeriesSnapshot>,
        baseline: f64,
        axes: AxesSnapshot,
        legend: Option<LegendSnapshot>,
    },
    Fill {
        series: Vec<SeriesSnapshot>,
        axes: AxesSnapshot,
    },
    Polar {
        series: Vec<SeriesSnapshot>,
        legend: Option<LegendSnapshot>,
    },
    ErrorBar {
        series: Vec<ErrSeriesSnapshot>,
        axes: AxesSnapshot,
        legend: Option<LegendSnapshot>,
    },
    /// منحنی فضایی plot3 (P3-b — گام 3.8).
    Plot3 {
        series: Vec<Series3Snapshot>,
        axes: Axes3DSnapshot,
        legend: Option<LegendSnapshot>,
    },
    /// سطح/سیم‌باف surf/mesh.
    Surface {
        x: Vec<f64>,
        y: Vec<f64>,
        z: Vec<Vec<f64>>,
        kind: SurfKind,
        shading: Shading3,
        colormap: Colormap,
        caxis: Option<[f64; 2]>,
        colorbar: bool,
        /// نرمال رأس‌ها — تخت، stride ۳، row-major (سند ۰۴ §8.3: نرمال در Rust).
        vertex_normals: Vec<f32>,
        axes: Axes3DSnapshot,
    },
    /// سطح هم‌ارزش contour/contourf (رندر دوبعدی؛ marching squares در Dart).
    Contour {
        x: Vec<f64>,
        y: Vec<f64>,
        z: Vec<Vec<f64>>,
        levels: Vec<f64>,
        filled: bool,
        colormap: Colormap,
        caxis: Option<[f64; 2]>,
        colorbar: bool,
        axes: AxesSnapshot,
        legend: Option<LegendSnapshot>,
    },
    Subplot {
        rows: u32,
        cols: u32,
        cells: Vec<SubplotCellSnapshot>,
    },
}

/// سلول شبکه — site (ردیف/ستون صفرمبنا) + محتوا.
#[derive(Debug, Clone, PartialEq)]
pub struct SubplotCellSnapshot {
    pub row: u32,
    pub col: u32,
    pub spec: CellSnapshot,
}

/// سری نمایش‌داده‌شده — LTTB-کاسته؛ `raw_len` = تعداد نقاط دادهٔ خام.
#[derive(Debug, Clone, PartialEq)]
pub struct SeriesSnapshot {
    pub id: u64,
    pub raw_len: u64,
    pub x: Vec<f64>,
    pub y: Vec<f64>,
    pub style: StyleSnapshot,
    /// DisplayName — سوخت auto-legend زیر hold (v3).
    pub display_name: Option<String>,
}

/// سری errorbar — نوارهای قرینه/ناقرینه.
#[derive(Debug, Clone, PartialEq)]
pub struct ErrSeriesSnapshot {
    pub id: u64,
    pub raw_len: u64,
    pub x: Vec<f64>,
    pub y: Vec<f64>,
    pub x_err: Option<ErrBand>,
    pub y_err: Option<ErrBand>,
    pub style: StyleSnapshot,
    pub display_name: Option<String>,
}

/// legend حل‌شدهٔ یک سلول — ورودی‌ها + موقعیت + چیدمان.
#[derive(Debug, Clone, PartialEq)]
pub struct LegendSnapshot {
    pub entries: Vec<String>,
    pub position: LegendPos,
    /// افقی (`Orientation horizontal`).
    pub horizontal: bool,
    /// تعداد ستون — None = تک‌ستون.
    pub num_columns: Option<u32>,
    /// کادر legend (پیش‌فرض روشن).
    pub box_on: bool,
    /// فونت (pt) — None = همان فونت محور.
    pub font_size: Option<f32>,
}

/// استایل حل‌شده — رنگ معنایی یا دقیق؛dash/marکر معین.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StyleSnapshot {
    pub color: ColorSnapshot,
    /// عرض خط (pt).
    pub width: f32,
    pub dash: DashSpec,
    pub marker: Option<MarkerSpec>,
    /// اندازهٔ مارکر (pt) — None = پیش‌فرض ۶.
    pub marker_size: Option<f32>,
    /// رنگ لبهٔ مارکر — None = ارث از رنگ خط.
    pub marker_edge_color: Option<ColorSnapshot>,
    /// رنگ رویهٔ مارکر — None = مارکر توخالی.
    pub marker_face_color: Option<ColorSnapshot>,
    /// عرض لبهٔ مارکر (pt) — None = همان عرض خط.
    pub marker_edge_width: Option<f32>,
}

/// استایل متن محور حل‌شده — None = پیش‌فرض/ارث‌بری.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct LabelStyleSnapshot {
    pub font_size: Option<f32>,
    pub bold: Option<bool>,
    pub italic: bool,
    pub color: Option<ColorSnapshot>,
}

/// حاشیه‌نویسی `text(x, y, str)` حل‌شده.
#[derive(Debug, Clone, PartialEq)]
pub struct TextSnapshot {
    pub x: f64,
    pub y: f64,
    pub text: String,
    pub font_size: Option<f32>,
    pub color: Option<ColorSnapshot>,
    pub h_align: HAlign,
    pub v_align: VAlign,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ColorSnapshot {
    Palette(u8),
    Rgb { r: u8, g: u8, b: u8 },
}

/// سری سه‌بعدی نمایش‌داده‌شده (plot3).
#[derive(Debug, Clone, PartialEq)]
pub struct Series3Snapshot {
    pub id: u64,
    pub raw_len: u64,
    pub x: Vec<f64>,
    pub y: Vec<f64>,
    pub z: Vec<f64>,
    pub style: StyleSnapshot,
    pub display_name: Option<String>,
}

/// محورهای سه‌بعدی حل‌شده + دوربین (view) + جعبه.
#[derive(Debug, Clone, PartialEq)]
pub struct Axes3DSnapshot {
    pub title: Option<String>,
    pub xlabel: Option<String>,
    pub ylabel: Option<String>,
    pub zlabel: Option<String>,
    pub grid: bool,
    pub box_on: bool,
    pub view: View3,
    pub x_limits: [f64; 2],
    pub y_limits: [f64; 2],
    pub z_limits: [f64; 2],
}

/// محورهای حل‌شده — حدود مؤثر + تیک‌های اصلی/فرعی متلب (یا سفارشی).
#[derive(Debug, Clone, PartialEq)]
pub struct AxesSnapshot {
    pub title: Option<String>,
    pub xlabel: Option<String>,
    pub ylabel: Option<String>,
    pub grid: bool,
    pub x_limits: [f64; 2],
    pub y_limits: [f64; 2],
    pub equal_aspect: bool,
    pub log_x: bool,
    pub log_y: bool,
    pub visible: bool,
    /// تیک‌های اصلی با برچسب (خودکار متلب یا سفارشی کاربر).
    pub x_ticks: Vec<Tick>,
    pub y_ticks: Vec<Tick>,
    /// تیک‌های فرعی (بدون برچسب).
    pub x_minor_ticks: Vec<f64>,
    pub y_minor_ticks: Vec<f64>,
    /// `grid minor`.
    pub grid_minor: bool,
    /// `box on` — کادر کامل چهارضلعی.
    pub box_on: bool,
    /// `axis square`.
    pub square: bool,
    /// توان دهِ بیرون‌کشیدهٔ برچسب‌ها (`×10^{k}`) — None = برچسب کامل.
    pub x_exponent: Option<i32>,
    pub y_exponent: Option<i32>,
    /// تیک خودکار است (رندرر هنگام زوم دوباره می‌سازد) — false = سفارشی.
    pub x_ticks_auto: bool,
    pub y_ticks_auto: bool,
    /// فونت محور (pt) — برچسب تیک‌ها؛ title/label = ۱.۱× مگر استایل جدا.
    pub font_size: f32,
    /// نام فونت درخواستی (`set(gca,'FontName',…)`) — None = پیش‌فرض.
    pub font_name: Option<String>,
    /// ضخامت خط محور (pt).
    pub axes_line_width: f32,
    pub title_style: LabelStyleSnapshot,
    pub xlabel_style: LabelStyleSnapshot,
    pub ylabel_style: LabelStyleSnapshot,
    /// حاشیه‌نویسی‌های `text`.
    pub texts: Vec<TextSnapshot>,
}

/// حالت داخلی legend سلول.
#[derive(Debug, Clone, PartialEq)]
pub struct LegendCfg {
    pub entries: Vec<String>,
    pub position: LegendPos,
    pub horizontal: bool,
    pub num_columns: Option<u32>,
    pub box_on: bool,
    pub font_size: Option<f32>,
}

#[derive(Debug, Clone, PartialEq)]
struct TextCfg {
    x: f64,
    y: f64,
    text: String,
    font_size: Option<f32>,
    color: Option<PlotColorSpec>,
    h_align: HAlign,
    v_align: VAlign,
}

fn resolve_label_style(s: &LabelStyle) -> LabelStyleSnapshot {
    LabelStyleSnapshot {
        font_size: s.font_size,
        bold: s.bold,
        italic: s.italic,
        color: s.color.map(ColorSnapshot::from),
    }
}

// ---------------------------------------------------------------------------
// حالت
// ---------------------------------------------------------------------------

/// حالت کامل نشست — fold روی PlotOpها؛ سالم برای بازپخش و تست واحد.
#[derive(Debug, Default)]
pub struct FigureState {
    figures: Vec<Figure>,
    active_id: Option<u64>,
    next_figure: u64,
    series_counter: u64,
    touched: Vec<u64>,
    /// ساعت لمس — هر touch یک شمارهٔ صعودی می‌دهد (انتخاب «آخرین شکل» در UI).
    touch_clock: u64,
    /// شکل‌های بسته‌شده از آخرین تخلیه — سیگنال حذف برای UI (`close`).
    closed: Vec<u64>,
}

#[derive(Debug)]
struct Figure {
    id: u64,
    touch_seq: u64,
    rows: u32,
    cols: u32,
    active_cell: u32,
    cells: BTreeMap<u32, Cell>,
}

#[derive(Debug, Clone)]
struct Cell {
    kind: CellKind,
    axes: AxesCfg,
    legend: Option<LegendCfg>,
    hold: bool,
    palette_cursor: u64,
}

impl Default for Cell {
    fn default() -> Self {
        Self {
            kind: CellKind::Empty,
            axes: AxesCfg::new(),
            legend: None,
            hold: false,
            palette_cursor: 0,
        }
    }
}

#[derive(Debug, Default, Clone)]
struct AxesCfg {
    title: Option<String>,
    xlabel: Option<String>,
    ylabel: Option<String>,
    grid: bool,
    limits_x: Option<[f64; 2]>,
    limits_y: Option<[f64; 2]>,
    equal: bool,
    visible: bool,
    tight: bool,
    log_x: bool,
    log_y: bool,
    /// تیک‌های سفارشی x (xticks) — None = خودکار (در snapshot ساخته می‌شود).
    x_ticks_custom: Option<Vec<Tick>>,
    /// تیک‌های سفارشی y (yticks).
    y_ticks_custom: Option<Vec<Tick>>,
    /// برچسب محور z (سه‌بعدی).
    zlabel: Option<String>,
    /// دوربین سه‌بعدی سلول — None = پیش‌فرض متلب.
    view3d: Option<View3>,
    /// جعبهٔ سه‌بعدی (box on/off).
    box3d: bool,
    // ---- v4 (تسک ۵۹) ----
    grid_minor: bool,
    /// `box on` دو‌بعدی — پیش‌فرض متلب خاموش.
    box2d: bool,
    square: bool,
    /// برچسب‌های سفارشی تیک (`xticklabels`) — None = خودکار.
    x_tick_labels: Option<Vec<String>>,
    y_tick_labels: Option<Vec<String>>,
    font_size: f32,
    font_name: Option<String>,
    axes_line_width: f32,
    title_style: LabelStyle,
    xlabel_style: LabelStyle,
    ylabel_style: LabelStyle,
    zlabel_style: LabelStyle,
    texts: Vec<TextCfg>,
}

impl AxesCfg {
    fn new() -> Self {
        Self {
            visible: true,
            font_size: DEFAULT_FONT_SIZE,
            axes_line_width: DEFAULT_AXES_LINE_WIDTH,
            ..Self::default()
        }
    }
}

#[derive(Debug, Default, Clone)]
enum CellKind {
    #[default]
    Empty,
    Lines {
        series: Vec<BuiltSeries>,
        any_line: bool,
        any_scatter: bool,
    },
    Bars {
        series: Vec<BuiltSeries>,
        width: f32,
        horizontal: bool,
        stacked: bool,
    },
    Hist {
        edges: Vec<f64>,
        counts: Vec<f64>,
        norm: HistNorm,
        style: StyleSnapshot,
    },
    Area {
        series: Vec<BuiltSeries>,
        baseline: f64,
    },
    Fills {
        series: Vec<BuiltSeries>,
    },
    Polar {
        series: Vec<BuiltSeries>,
    },
    Errors {
        series: Vec<BuiltErrSeries>,
    },
    Plot3 {
        series: Vec<Built3Series>,
    },
    Surf {
        x: Vec<f64>,
        y: Vec<f64>,
        z: Vec<Vec<f64>>,
        kind: SurfKind,
        shading: Shading3,
        colormap: Colormap,
        caxis: Option<[f64; 2]>,
        colorbar: bool,
    },
    ContourCell {
        x: Vec<f64>,
        y: Vec<f64>,
        z: Vec<Vec<f64>>,
        levels: Vec<f64>,
        filled: bool,
        colormap: Colormap,
        caxis: Option<[f64; 2]>,
        colorbar: bool,
    },
}

/// سری سه‌بعدی ساخته‌شده (plot3).
#[derive(Debug, Clone)]
struct Built3Series {
    id: u64,
    raw_len: u64,
    x: Vec<f64>,
    y: Vec<f64>,
    z: Vec<f64>,
    style: StyleSnapshot,
    display_name: Option<String>,
}

/// سری ساخته‌شده — نمایش LTTB-کاسته + دادهٔ خام (برای re-decimation زوم).
#[derive(Debug, Clone)]
struct BuiltSeries {
    id: u64,
    raw_len: u64,
    x: Vec<f64>,
    y: Vec<f64>,
    raw_x: Vec<f64>,
    raw_y: Vec<f64>,
    style: StyleSnapshot,
    display_name: Option<String>,
}

#[derive(Debug, Clone)]
struct BuiltErrSeries {
    id: u64,
    raw_len: u64,
    x: Vec<f64>,
    y: Vec<f64>,
    raw_x: Vec<f64>,
    raw_y: Vec<f64>,
    x_err: Option<ErrBand>,
    y_err: Option<ErrBand>,
    style: StyleSnapshot,
    display_name: Option<String>,
}

/// برچسب نوع سلول برای تصمیم الحاق/جایگزینی (داخلی).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum KindTag {
    Lines,
    Bars,
    Area,
    Fills,
    Polar,
    Errors,
    Plot3,
}

impl FigureState {
    pub fn new() -> Self {
        Self::default()
    }

    /// اعمال یک عملیات — مرتب؛ بدون خطا (اعتبارسنجی در لایهٔ builtin).
    pub fn apply(&mut self, op: PlotOp) {
        match op {
            PlotOp::ActivateFigure { id } => self.activate_figure(id),
            PlotOp::Hold { on } => self.active_cell_mut().hold = on,
            PlotOp::SubplotSelect { rows, cols, index } => {
                self.subplot_select(rows.max(1), cols.max(1), index);
            }
            PlotOp::Line { series } => {
                if !self.will_append(KindTag::Lines) {
                    self.fresh_axes();
                }
                let built = self.build_all(series, DashSpec::Solid, None);
                self.push_built(built, true);
            }
            PlotOp::Scatter { series } => {
                if !self.will_append(KindTag::Lines) {
                    self.fresh_axes();
                }
                let built = self.build_all(series, DashSpec::Invisible, Some(MarkerSpec::Circle));
                self.push_built(built, false);
            }
            PlotOp::Bar {
                series,
                width,
                horizontal,
                stacked,
            } => {
                if !self.will_append(KindTag::Bars) {
                    self.fresh_axes();
                }
                let built = self.build_all(series, DashSpec::Solid, None);
                self.push_bar(built, width, horizontal, stacked);
            }
            PlotOp::Histogram {
                edges,
                counts,
                norm,
                style,
            } => {
                // histogram همیشه جایگزین می‌کند (حتی زیر hold — پارتی متلب)
                self.fresh_axes();
                let resolved = self.default_style(&style, DashSpec::Invisible, None);
                let cell = self.active_cell_mut();
                cell.kind = CellKind::Hist {
                    edges,
                    counts,
                    norm,
                    style: resolved,
                };
            }
            PlotOp::Area { series, baseline } => {
                if !self.will_append(KindTag::Area) {
                    self.fresh_axes();
                }
                let built = self.build_all(series, DashSpec::Solid, None);
                self.push_area(built, baseline);
            }
            PlotOp::Fill { polys } => {
                if !self.will_append(KindTag::Fills) {
                    self.fresh_axes();
                }
                let mut built = Vec::with_capacity(polys.len());
                for p in polys {
                    // هر چندضلعی استایل خودش را resolve می‌کند (رنگ غایب =
                    // سیکل پالت — پارتی fill متلب)
                    let resolved = self.default_style(&p.style, DashSpec::Solid, None);
                    built.push(self.built_series(p.data, resolved));
                }
                self.push_fill(built);
            }
            PlotOp::Polar { series } => {
                if !self.will_append(KindTag::Polar) {
                    self.fresh_axes();
                }
                let built = self.build_all(series, DashSpec::Solid, None);
                self.push_polar(built);
            }
            PlotOp::ErrorBar { series } => {
                if !self.will_append(KindTag::Errors) {
                    self.fresh_axes();
                }
                let mut built = Vec::with_capacity(series.len());
                for p in series {
                    let resolved =
                        self.default_style(&p.style, DashSpec::Solid, Some(MarkerSpec::Circle));
                    built.push(self.built_err_series(p.data, p.x_err, p.y_err, resolved));
                }
                self.push_errors(built);
            }
            PlotOp::Legend {
                entries,
                position,
                horizontal,
                num_columns,
                box_on,
                font_size,
            } => {
                let cell = self.active_cell_mut();
                cell.legend = entries.map(|entries| LegendCfg {
                    entries,
                    position,
                    horizontal,
                    num_columns,
                    box_on: box_on.unwrap_or(true),
                    font_size,
                });
            }
            PlotOp::Title { text } => self.active_cell_mut().axes.title = Some(text),
            PlotOp::XLabel { text } => self.active_cell_mut().axes.xlabel = Some(text),
            PlotOp::YLabel { text } => self.active_cell_mut().axes.ylabel = Some(text),
            PlotOp::LabelStyle { target, style } => {
                let axes = &mut self.active_cell_mut().axes;
                match target {
                    crate::spec::LabelTarget::Title => axes.title_style = style,
                    crate::spec::LabelTarget::XLabel => axes.xlabel_style = style,
                    crate::spec::LabelTarget::YLabel => axes.ylabel_style = style,
                    crate::spec::LabelTarget::ZLabel => axes.zlabel_style = style,
                }
            }
            PlotOp::Grid { on } => self.active_cell_mut().axes.grid = on,
            PlotOp::GridMinor { on } => self.active_cell_mut().axes.grid_minor = on,
            PlotOp::GridToggle => {
                let axes = &mut self.active_cell_mut().axes;
                axes.grid = !axes.grid;
            }
            PlotOp::Box { on } => self.active_cell_mut().axes.box2d = on,
            PlotOp::BoxToggle => {
                let axes = &mut self.active_cell_mut().axes;
                axes.box2d = !axes.box2d;
            }
            PlotOp::AxisSquare { on } => self.active_cell_mut().axes.square = on,
            PlotOp::TickLabels { x, labels } => {
                let axes = &mut self.active_cell_mut().axes;
                let slot = if x {
                    &mut axes.x_tick_labels
                } else {
                    &mut axes.y_tick_labels
                };
                *slot = if labels.is_empty() {
                    None
                } else {
                    Some(labels)
                };
            }
            PlotOp::AxesFont {
                size,
                name,
                line_width,
            } => {
                let axes = &mut self.active_cell_mut().axes;
                if let Some(s) = size {
                    axes.font_size = s;
                }
                if name.is_some() {
                    axes.font_name = name;
                }
                if let Some(w) = line_width {
                    axes.axes_line_width = w;
                }
            }
            PlotOp::Text { spec } => {
                let color = spec.color;
                self.active_cell_mut().axes.texts.push(TextCfg {
                    x: spec.x,
                    y: spec.y,
                    text: spec.text,
                    font_size: spec.font_size,
                    color,
                    h_align: spec.h_align,
                    v_align: spec.v_align,
                });
            }

            PlotOp::ConstLine {
                vertical,
                pos,
                style,
                label,
                label_v,
            } => {
                // حدود دادهٔ فعلی سلول — خط راهنما روی همان بازه کشیده می‌شود.
                let cell_snapshot = self.active_cell_mut().clone();
                let (x_lo, x_hi, y_lo, y_hi) = self.data_bounds(&cell_snapshot);
                let (a, b) = if vertical {
                    (y_lo.min(0.0), y_hi.max(0.0))
                } else {
                    (x_lo.min(0.0), x_hi.max(0.0))
                };
                let line_data = if vertical {
                    SeriesData {
                        x: vec![pos, pos],
                        y: vec![a, b],
                    }
                } else {
                    SeriesData {
                        x: vec![a, b],
                        y: vec![pos, pos],
                    }
                };
                // مثل plot: زیر hold به خطوط موجود اضافه می‌شود
                if !self.will_append(KindTag::Lines) {
                    self.fresh_axes();
                }
                let built = self.build_all(
                    vec![SeriesPair {
                        data: line_data,
                        style: style.clone(),
                    }],
                    DashSpec::Dashed,
                    None,
                );
                self.push_built(built, true);
                if let Some(t) = label {
                    let spec = if vertical {
                        TextSpec {
                            x: pos,
                            y: b,
                            text: t.clone(),
                            font_size: None,
                            color: style.color,
                            h_align: HAlign::Left,
                            v_align: label_v,
                        }
                    } else {
                        // yline: برچسب وسط محور (پیش‌فرض متلب) — در لبهٔ
                        // راست بریده نمی‌شود.
                        TextSpec {
                            x: (a + b) / 2.0,
                            y: pos,
                            text: t.clone(),
                            font_size: None,
                            color: style.color,
                            h_align: HAlign::Center,
                            v_align: label_v,
                        }
                    };
                    self.active_cell_mut().axes.texts.push(TextCfg {
                        x: spec.x,
                        y: spec.y,
                        text: spec.text,
                        font_size: spec.font_size,
                        color: spec.color,
                        h_align: spec.h_align,
                        v_align: spec.v_align,
                    });
                }
            }
            PlotOp::Pie { series } => {
                // pie همیشه axes تازه (مثل histogram) + کادر مربع‌گونه؛
                // قطاع‌ها سری خطی‌اند و یک دایرهٔ واحد می‌سازند.
                self.fresh_axes();
                let built = self.build_all(series, DashSpec::Solid, None);
                self.push_built(built, true);
            }
            PlotOp::Clf => self.clf(),
            PlotOp::Close { id, all } => self.close(id, all),
            PlotOp::HoldToggle => {
                let cell = self.active_cell_mut();
                cell.hold = !cell.hold;
            }
            PlotOp::SetLog { x, y } => {
                let axes = &mut self.active_cell_mut().axes;
                axes.log_x = x;
                axes.log_y = y;
            }
            PlotOp::XLim { limits } => self.active_cell_mut().axes.limits_x = limits,
            PlotOp::YLim { limits } => self.active_cell_mut().axes.limits_y = limits,
            PlotOp::XTicks { ticks } => {
                // تیک خالی = بازگشت به خودکار (پارتی xticks([]) متلب)
                let axes = &mut self.active_cell_mut().axes;
                axes.x_ticks_custom = if ticks.is_empty() { None } else { Some(ticks) };
            }
            PlotOp::YTicks { ticks } => {
                let axes = &mut self.active_cell_mut().axes;
                axes.y_ticks_custom = if ticks.is_empty() { None } else { Some(ticks) };
            }
            PlotOp::AxisLimits {
                min_x,
                max_x,
                min_y,
                max_y,
            } => {
                let axes = &mut self.active_cell_mut().axes;
                axes.limits_x = Some([min_x, max_x.max(min_x)]);
                axes.limits_y = Some([min_y, max_y.max(min_y)]);
            }
            PlotOp::AxisEqual { on } => self.active_cell_mut().axes.equal = on,
            PlotOp::AxisVisible { on } => self.active_cell_mut().axes.visible = on,
            PlotOp::AxisTight => self.active_cell_mut().axes.tight = true,
            // ---- P3-b (گام 3.8) ----
            PlotOp::Plot3 { series } => {
                if !self.will_append(KindTag::Plot3) {
                    self.fresh_axes();
                }
                let mut built = Vec::with_capacity(series.len());
                for sp in series {
                    let resolved = self.default_style(&sp.style, DashSpec::Solid, None);
                    self.series_counter += 1;
                    let n = sp.data.x.len().min(sp.data.y.len()).min(sp.z.len());
                    built.push(Built3Series {
                        id: self.series_counter,
                        raw_len: n as u64,
                        x: sp.data.x[..n].to_vec(),
                        y: sp.data.y[..n].to_vec(),
                        z: sp.z[..n].to_vec(),
                        style: resolved,
                        display_name: sp.style.label.clone(),
                    });
                }
                let cell = self.active_cell_mut();
                let kind = std::mem::take(&mut cell.kind);
                cell.kind = match kind {
                    // الحاق زیر hold (پارتی plot)
                    CellKind::Plot3 { mut series } if cell.hold => {
                        series.extend(built);
                        CellKind::Plot3 { series }
                    }
                    _ => CellKind::Plot3 { series: built },
                };
            }
            PlotOp::Surface {
                x,
                y,
                z,
                kind,
                shading,
                colormap,
                caxis,
                colorbar,
            } => {
                // surf/mesh همیشه جایگزین می‌کند (پارتی histogram؛ واگرایی
                // از متلب ثبت‌شده در سند ۰۴ §8.4 — Overlay رزروشده)
                self.fresh_axes();
                let cell = self.active_cell_mut();
                cell.kind = CellKind::Surf {
                    x,
                    y,
                    z,
                    kind,
                    shading,
                    colormap,
                    caxis,
                    colorbar,
                };
            }
            PlotOp::Contour {
                x,
                y,
                z,
                levels,
                filled,
                colormap,
                caxis,
                colorbar,
            } => {
                // contour جایگزین می‌کند؛ سطح‌ها اینجا «حل» می‌شوند (خودکار
                // یا صریح) تا snapshot مقدار نهایی را حمل کند.
                self.fresh_axes();
                let levels = levels.unwrap_or_else(|| crate::surface::auto_levels(&z, 10));
                let cell = self.active_cell_mut();
                cell.kind = CellKind::ContourCell {
                    x,
                    y,
                    z,
                    levels,
                    filled,
                    colormap,
                    caxis,
                    colorbar,
                };
            }
            PlotOp::Colorbar { on } => {
                let cell = self.active_cell_mut();
                if let CellKind::Surf { colorbar: c, .. }
                | CellKind::ContourCell { colorbar: c, .. } = &mut cell.kind
                {
                    *c = on;
                }
            }
            PlotOp::Caxis { limits } => {
                let cell = self.active_cell_mut();
                if let CellKind::Surf { caxis, .. } | CellKind::ContourCell { caxis, .. } =
                    &mut cell.kind
                {
                    *caxis = limits;
                }
            }
            PlotOp::ColormapSet { cm } => {
                let cell = self.active_cell_mut();
                if let CellKind::Surf { colormap, .. } | CellKind::ContourCell { colormap, .. } =
                    &mut cell.kind
                {
                    *colormap = cm;
                }
            }
            PlotOp::View { v } => self.active_cell_mut().axes.view3d = Some(v),
            PlotOp::ZLabel { text } => self.active_cell_mut().axes.zlabel = Some(text),
            PlotOp::ShadingSet { s } => {
                let cell = self.active_cell_mut();
                if let CellKind::Surf { shading, .. } = &mut cell.kind {
                    *shading = s;
                }
            }
            PlotOp::ExportPdf { .. } => {
                // مصرف در لایهٔ موتور (mc-ffi وسط fold رندر می‌کند)؛
                // اینجا عمداً no-op تا fold خالص بماند.
            }
        }
    }

    /// snapshot شکلِ فعال (برای exportgraphics — رندر PDF همان شکل).
    pub fn active_snapshot(&self) -> Option<FigureSnapshot> {
        let id = self.active_id?;
        let f = self.figures.iter().find(|f| f.id == id)?;
        Some(FigureSnapshot {
            figure_id: f.id,
            touch_seq: f.touch_seq,
            spec: self.cell_grid(f),
        })
    }

    /// شکل‌های دست‌خورده از آخرین تخلیه — سیگنال push برای `EvalResult.plots`.
    pub fn take_touched(&mut self) -> Vec<u64> {
        std::mem::take(&mut self.touched)
    }

    /// شکل‌های بسته‌شده از آخرین تخلیه — UI آن‌ها را از فهرست حذف می‌کند.
    pub fn take_closed(&mut self) -> Vec<u64> {
        std::mem::take(&mut self.closed)
    }

    /// شناسهٔ شکل فعال (اگر وجود داشته باشد).
    pub fn active_figure_id(&self) -> Option<u64> {
        self.active_id
    }

    /// `clf` — محتوای شکل فعال پاک می‌شود (شکل و شناسه می‌مانند؛ hold
    /// هم مثل متلب ریست می‌شود).
    fn clf(&mut self) {
        let fig = self.active_figure_mut();
        fig.cells.clear();
        self.touch_active();
    }

    /// `close` / `close(n)` / `close all` — بستن شکل؛ شکل فعال بعدی =
    /// آخرین شکل باقی‌مانده (یا هیچ).
    fn close(&mut self, id: Option<u64>, all: bool) {
        let before = self.figures.len();
        if all {
            let ids: Vec<u64> = self.figures.iter().map(|f| f.id).collect();
            self.figures.clear();
            self.closed.extend(ids);
        } else {
            let target = id.or(self.active_id);
            if let Some(t) = target {
                if let Some(pos) = self.figures.iter().position(|f| f.id == t) {
                    self.closed.push(t);
                    self.figures.remove(pos);
                }
            }
        }
        if self.figures.len() != before {
            self.active_id = self.figures.last().map(|f| f.id);
        }
    }

    /// snapshot کامل همهٔ شکل‌ها (به‌ترتیب ساخت).
    pub fn snapshots(&self) -> Vec<FigureSnapshot> {
        self.figures
            .iter()
            .map(|f| FigureSnapshot {
                figure_id: f.id,
                touch_seq: f.touch_seq,
                spec: self.cell_grid(f),
            })
            .collect()
    }

    // ----- مسیریابی شکل/سلول -----

    fn touch(&mut self, id: u64) {
        if !self.touched.contains(&id) {
            self.touched.push(id);
        }
        self.touch_clock = self.touch_clock.saturating_add(1);
        let seq = self.touch_clock;
        if let Some(f) = self.figures.iter_mut().find(|f| f.id == id) {
            f.touch_seq = seq;
        }
    }

    fn activate_figure(&mut self, id: Option<u64>) {
        let id = match id {
            Some(id) => {
                if self.next_figure <= id {
                    self.next_figure = id + 1;
                }
                id
            }
            None => {
                let id = self.next_figure.max(1);
                self.next_figure = id + 1;
                id
            }
        };
        if !self.figures.iter().any(|f| f.id == id) {
            self.figures.push(Figure {
                id,
                touch_seq: 0,
                rows: 1,
                cols: 1,
                active_cell: 1,
                cells: BTreeMap::new(),
            });
        }
        self.active_id = Some(id);
        self.touch(id);
    }

    fn subplot_select(&mut self, rows: u32, cols: u32, index: u32) {
        let fig = self.active_figure_mut();
        fig.rows = rows;
        fig.cols = cols;
        // ایندکس خارج از شبکه دفاعاً به سلول ۱ برمی‌گردد (builtin خطا داده)
        fig.active_cell = if index >= 1 && index <= rows * cols {
            index
        } else {
            1
        };
        self.touch_active();
    }

    /// شکل فعال — در صورت نبود، شکل ۱ ضمنی ساخته/فعال می‌شود.
    fn active_figure_mut(&mut self) -> &mut Figure {
        let want = self.active_id.filter(|&id| id > 0).unwrap_or(0);
        if want == 0 || !self.figures.iter().any(|f| f.id == want) {
            let id = if want == 0 {
                self.next_figure.max(1)
            } else {
                want
            };
            if self.next_figure <= id {
                self.next_figure = id + 1;
            }
            self.figures.push(Figure {
                id,
                touch_seq: 0,
                rows: 1,
                cols: 1,
                active_cell: 1,
                cells: BTreeMap::new(),
            });
            self.active_id = Some(id);
        }
        let id = self.active_id.unwrap_or(1);
        let idx = match self.figures.iter().position(|f| f.id == id) {
            Some(i) => i,
            // نابه (تأمین‌شده در بالا) — دفاعی: شکل تازه
            None => {
                self.figures.push(Figure {
                    id,
                    touch_seq: 0,
                    rows: 1,
                    cols: 1,
                    active_cell: 1,
                    cells: BTreeMap::new(),
                });
                self.figures.len() - 1
            }
        };
        &mut self.figures[idx]
    }

    fn active_cell_mut(&mut self) -> &mut Cell {
        self.touch_active();
        let fig = self.active_figure_mut();
        let idx = fig.active_cell;
        fig.cells.entry(idx).or_default()
    }

    fn touch_active(&mut self) {
        if self.active_id.is_none() {
            self.activate_figure(None);
        }
        if let Some(id) = self.active_id {
            self.touch(id);
        }
    }

    // ----- گزاره‌های داده‌ای (سری پیش از قرض سلول ساخته می‌شود) -----

    /// آیا گزارهٔ داده‌ای بعدی به سلول فعال «الحاق» می‌شود؟ فقط وقتی hold
    /// روشن است و نوع سلول هم‌خانوادهٔ همان برچسب باشد؛ وگرنه جایگزینی
    /// است (و سیکل پالت باید پیش از resolve رنگ ریست شود — پارتی متلب).
    fn will_append(&self, tag: KindTag) -> bool {
        let Some(id) = self.active_id else {
            return false;
        };
        let Some(f) = self.figures.iter().find(|f| f.id == id) else {
            return false;
        };
        let Some(c) = f.cells.get(&f.active_cell) else {
            return false;
        };
        if !c.hold {
            return false;
        }
        matches!(
            (&c.kind, tag),
            (CellKind::Lines { .. }, KindTag::Lines)
                | (CellKind::Bars { .. }, KindTag::Bars)
                | (CellKind::Area { .. }, KindTag::Area)
                | (CellKind::Fills { .. }, KindTag::Fills)
                | (CellKind::Polar { .. }, KindTag::Polar)
                | (CellKind::Errors { .. }, KindTag::Errors)
        )
    }

    /// پرچم hold سلول فعال (برای تست‌ها).
    pub fn active_cell_hold(&self) -> bool {
        let Some(id) = self.active_id else {
            return false;
        };
        self.figures
            .iter()
            .find(|f| f.id == id)
            .and_then(|f| f.cells.get(&f.active_cell))
            .map(|c| c.hold)
            .unwrap_or(false)
    }

    /// محورهای تازه برای گزارهٔ جایگزین‌کننده (گام 3.5.2 — باگ کاربر):
    /// وقتی محتوای سلول بدون hold (یا با تغییر نوع زیر hold) جایگزین
    /// می‌شود، حاشیه‌نویسی‌ها هم مثل متلب پاک می‌شوند — legend (فرزندِ
    /// محورهای قبلی)، title/xlabel/ylabel، حدود دستی، تیک‌های سفارشی،
    /// equal/tight/square و پرچم‌های لگاریتمی و متن‌های `text`. grid،
    /// box، فونت، visible و hold می‌مانند (خودِ متلب هم اینها را بعد از
    /// plot جدید حفظ می‌کند) + سیکل پالت از صفر شروع می‌شود.
    fn fresh_axes(&mut self) {
        let cell = self.active_cell_mut();
        cell.palette_cursor = 0;
        cell.legend = None;
        let axes = &mut cell.axes;
        axes.title = None;
        axes.xlabel = None;
        axes.ylabel = None;
        axes.limits_x = None;
        axes.limits_y = None;
        axes.x_ticks_custom = None;
        axes.y_ticks_custom = None;
        axes.x_tick_labels = None;
        axes.y_tick_labels = None;
        axes.equal = false;
        axes.tight = false;
        axes.square = false;
        axes.log_x = false;
        axes.log_y = false;
        axes.zlabel = None;
        axes.view3d = None;
        axes.box3d = false;
        axes.title_style = LabelStyle::default();
        axes.xlabel_style = LabelStyle::default();
        axes.ylabel_style = LabelStyle::default();
        axes.zlabel_style = LabelStyle::default();
        axes.texts.clear();
    }

    /// استایل حل‌شده: اجزای غایب از پیش‌فرض‌های موتور؛ رنگ خودکار از
    /// سیکل پالت سلول (نشانگر فقط برای رنگ خودکار جلو می‌رود).
    fn default_style(
        &mut self,
        s: &StyleSpec,
        dash: DashSpec,
        marker: Option<MarkerSpec>,
    ) -> StyleSnapshot {
        let cursor = {
            let fig = self.active_figure_mut();
            let idx = fig.active_cell;
            let cell = fig.cells.entry(idx).or_default();
            if s.color.is_none() {
                let c = cell.palette_cursor;
                cell.palette_cursor += 1;
                c
            } else {
                cell.palette_cursor
            }
        };
        let color: ColorSnapshot = s
            .color
            .unwrap_or(PlotColorSpec::Palette(palette::cycle(cursor)))
            .into();
        // `'filled'` بدون رنگ رویه = پر با رنگ خط (پارتی متلب MarkerFaceColor auto)
        let marker_face_color = match (s.marker_face_color, s.filled) {
            (Some(c), _) => Some(c.into()),
            (None, true) => Some(color),
            (None, false) => None,
        };
        StyleSnapshot {
            color,
            width: s.width.unwrap_or(DEFAULT_WIDTH),
            dash: s.dash.unwrap_or(dash),
            marker: s.marker.or(marker),
            marker_size: s.marker_size,
            marker_edge_color: s.marker_edge_color.map(ColorSnapshot::from),
            marker_face_color,
            marker_edge_width: s.marker_edge_width,
        }
    }

    /// ساخت همهٔ سری‌های یک فراخوانی — هر سری استایل خودش را resolve می‌کند
    /// (رنگ خودکار = سیکل پالت، پشت‌سرهم).
    fn build_all(
        &mut self,
        series: Vec<SeriesPair>,
        dash: DashSpec,
        marker: Option<MarkerSpec>,
    ) -> Vec<BuiltSeries> {
        let mut out = Vec::with_capacity(series.len());
        for sp in series {
            let resolved = self.default_style(&sp.style, dash, marker);
            let name = sp.style.label.clone();
            let mut b = self.built_series(sp.data, resolved);
            b.display_name = name;
            out.push(b);
        }
        out
    }

    /// plot/scatter زیر یک سقف مشترک: hold → الحاق (تا نوع Line)، وگرنه
    /// جایگزینی. mix با scatter = هر سری استایل خودش («فقط مارکر» = نامرئی).
    fn push_built(&mut self, built: Vec<BuiltSeries>, is_line: bool) {
        let cell = self.active_cell_mut();
        let kind = std::mem::take(&mut cell.kind);
        cell.kind = match kind {
            CellKind::Lines {
                mut series,
                mut any_line,
                mut any_scatter,
            } if cell.hold => {
                series.extend(built);
                if is_line {
                    any_line = true;
                } else {
                    any_scatter = true;
                }
                CellKind::Lines {
                    series,
                    any_line,
                    any_scatter,
                }
            }
            _ => CellKind::Lines {
                series: built,
                any_line: is_line,
                any_scatter: !is_line,
            },
        };
    }

    fn push_bar(
        &mut self,
        built: Vec<BuiltSeries>,
        width: Option<f32>,
        horizontal: bool,
        stacked: bool,
    ) {
        let cell = self.active_cell_mut();
        let kind = std::mem::take(&mut cell.kind);
        cell.kind = match kind {
            CellKind::Bars {
                mut series,
                width: w,
                ..
            } if cell.hold => {
                series.extend(built);
                CellKind::Bars {
                    series,
                    width: width.unwrap_or(w),
                    horizontal,
                    stacked,
                }
            }
            _ => CellKind::Bars {
                series: built,
                width: width.unwrap_or(0.8),
                horizontal,
                stacked,
            },
        };
    }

    fn push_area(&mut self, built: Vec<BuiltSeries>, baseline: f64) {
        let cell = self.active_cell_mut();
        let kind = std::mem::take(&mut cell.kind);
        cell.kind = match kind {
            CellKind::Area { mut series, .. } if cell.hold => {
                series.extend(built);
                CellKind::Area { series, baseline }
            }
            _ => CellKind::Area {
                series: built,
                baseline,
            },
        };
    }

    fn push_fill(&mut self, built: Vec<BuiltSeries>) {
        let cell = self.active_cell_mut();
        let kind = std::mem::take(&mut cell.kind);
        cell.kind = match kind {
            CellKind::Fills { mut series } if cell.hold => {
                series.extend(built);
                CellKind::Fills { series }
            }
            _ => CellKind::Fills { series: built },
        };
    }

    fn push_polar(&mut self, built: Vec<BuiltSeries>) {
        let cell = self.active_cell_mut();
        let kind = std::mem::take(&mut cell.kind);
        cell.kind = match kind {
            CellKind::Polar { mut series } if cell.hold => {
                series.extend(built);
                CellKind::Polar { series }
            }
            _ => CellKind::Polar { series: built },
        };
    }

    fn push_errors(&mut self, built: Vec<BuiltErrSeries>) {
        let cell = self.active_cell_mut();
        let kind = std::mem::take(&mut cell.kind);
        cell.kind = match kind {
            CellKind::Errors { mut series } if cell.hold => {
                series.extend(built);
                CellKind::Errors { series }
            }
            _ => CellKind::Errors { series: built },
        };
    }

    /// سری نمایشی — LTTB برای انتقال؛ دادهٔ خام برای re-decimation زوم.
    fn built_series(&mut self, data: crate::spec::SeriesData, style: StyleSnapshot) -> BuiltSeries {
        let raw_len = data.x.len() as u64;
        let (x, y) = lttb::decimate(&data.x, &data.y, lttb::THRESHOLD);
        self.series_counter += 1;
        BuiltSeries {
            id: self.series_counter,
            raw_len,
            x,
            y,
            raw_x: data.x,
            raw_y: data.y,
            style,
            display_name: None,
        }
    }

    fn built_err_series(
        &mut self,
        data: crate::spec::SeriesData,
        x_err: Option<ErrBand>,
        y_err: Option<ErrBand>,
        style: StyleSnapshot,
    ) -> BuiltErrSeries {
        let raw_len = data.x.len() as u64;
        let (x, y) = lttb::decimate(&data.x, &data.y, lttb::THRESHOLD);
        self.series_counter += 1;
        BuiltErrSeries {
            id: self.series_counter,
            raw_len,
            x,
            y,
            raw_x: data.x,
            raw_y: data.y,
            x_err,
            y_err,
            style,
            display_name: None,
        }
    }

    // ----- snapshot -----

    fn cell_grid(&self, f: &Figure) -> CellSnapshot {
        if f.rows == 1 && f.cols == 1 {
            return self.cell_snapshot(f, f.active_cell.max(1));
        }
        let mut cells = Vec::new();
        for (&idx, _) in f.cells.range(1..=f.rows * f.cols) {
            cells.push(SubplotCellSnapshot {
                row: (idx - 1) / f.cols,
                col: (idx - 1) % f.cols,
                spec: self.cell_snapshot(f, idx),
            });
        }
        CellSnapshot::Subplot {
            rows: f.rows,
            cols: f.cols,
            cells,
        }
    }

    /// نام خودکار یک ورودی legend: DisplayName یا `dataN` (متلب).
    fn legend_name(display: &Option<String>, i: u32) -> String {
        display.clone().unwrap_or_else(|| format!("data{i}"))
    }

    /// نام‌های خودکار legend برای همهٔ سری‌های قابل‌نام‌گذاری سلول.
    fn auto_legend_names(cell: &Cell) -> Vec<String> {
        let mut names = Vec::new();
        match &cell.kind {
            CellKind::Lines { series, .. }
            | CellKind::Bars { series, .. }
            | CellKind::Area { series, .. }
            | CellKind::Fills { series, .. }
            | CellKind::Polar { series, .. } => {
                for (i, b) in series.iter().enumerate() {
                    names.push(Self::legend_name(&b.display_name, i as u32 + 1));
                }
            }
            CellKind::Errors { series } => {
                for (i, b) in series.iter().enumerate() {
                    names.push(Self::legend_name(&b.display_name, i as u32 + 1));
                }
            }
            CellKind::Plot3 { series } => {
                for (i, b) in series.iter().enumerate() {
                    names.push(Self::legend_name(&b.display_name, i as u32 + 1));
                }
            }

            CellKind::Hist { .. } => names.push("data1".into()),
            CellKind::Empty | CellKind::Surf { .. } | CellKind::ContourCell { .. } => {}
        }
        names
    }

    fn cell_snapshot(&self, f: &Figure, idx: u32) -> CellSnapshot {
        let empty = Cell::default();
        let cell = f.cells.get(&idx).unwrap_or(&empty);
        let mut legend = cell.legend.clone().map(|l| LegendSnapshot {
            entries: l.entries,
            position: l.position,
            horizontal: l.horizontal,
            num_columns: l.num_columns,
            box_on: l.box_on,
            font_size: l.font_size,
        });
        // `legend` برهنه / `legend show`: ورودی خالی → نام‌های خودکار data1..dataN
        // (پارتی متلب؛ DisplayName سری مقدم است)
        if let Some(l) = legend.as_mut().filter(|l| l.entries.is_empty()) {
            l.entries = Self::auto_legend_names(cell);
        }
        // auto-legend (v3 — حفرهٔ #4 سند ۱۳): legend صریح مقدم است؛
        // وگرنه اگر هر سری DisplayName داشته باشد، از همان‌ها ساخته می‌شود.
        if legend.is_none() {
            let names: Vec<String> = match &cell.kind {
                CellKind::Lines { series, .. }
                | CellKind::Bars { series, .. }
                | CellKind::Area { series, .. }
                | CellKind::Fills { series, .. }
                | CellKind::Polar { series, .. } => series
                    .iter()
                    .filter_map(|b| b.display_name.clone())
                    .collect(),
                CellKind::Errors { series } => series
                    .iter()
                    .filter_map(|b| b.display_name.clone())
                    .collect(),
                CellKind::Plot3 { series } => series
                    .iter()
                    .filter_map(|b| b.display_name.clone())
                    .collect(),
                CellKind::Hist { .. }
                | CellKind::Empty
                | CellKind::Surf { .. }
                | CellKind::ContourCell { .. } => Vec::new(),
            };
            if !names.is_empty() {
                legend = Some(LegendSnapshot {
                    entries: names,
                    position: LegendPos::Best,
                    horizontal: false,
                    num_columns: None,
                    box_on: true,
                    font_size: None,
                });
            }
        }
        let axes = self.axes_snapshot(cell);
        match &cell.kind {
            CellKind::Empty => CellSnapshot::Line {
                series: Vec::new(),
                axes,
                legend,
            },
            CellKind::Lines {
                series, any_line, ..
            } => {
                let s: Vec<SeriesSnapshot> = series.iter().map(|b| b.snap()).collect();
                if *any_line {
                    CellSnapshot::Line {
                        series: s,
                        axes,
                        legend,
                    }
                } else {
                    CellSnapshot::Scatter {
                        series: s,
                        axes,
                        legend,
                    }
                }
            }
            CellKind::Bars {
                series,
                width,
                horizontal,
                stacked,
            } => CellSnapshot::Bar {
                series: series.iter().map(|b| b.snap()).collect(),
                width: *width,
                horizontal: *horizontal,
                stacked: *stacked,
                axes,
                legend,
            },
            CellKind::Hist {
                edges,
                counts,
                norm,
                style,
            } => CellSnapshot::Histogram {
                edges: edges.clone(),
                counts: counts.clone(),
                norm: *norm,
                style: *style,
                axes,
                legend,
            },
            CellKind::Area { series, baseline } => CellSnapshot::Area {
                series: series.iter().map(|b| b.snap()).collect(),
                baseline: *baseline,
                axes,
                legend,
            },
            CellKind::Fills { series } => CellSnapshot::Fill {
                series: series.iter().map(|b| b.snap()).collect(),
                axes,
            },
            CellKind::Polar { series } => CellSnapshot::Polar {
                series: series.iter().map(|b| b.snap()).collect(),
                legend,
            },
            CellKind::Errors { series } => CellSnapshot::ErrorBar {
                series: series.iter().map(|b| b.snap()).collect(),
                axes,
                legend,
            },
            CellKind::Plot3 { series } => CellSnapshot::Plot3 {
                series: series
                    .iter()
                    .map(|b| Series3Snapshot {
                        id: b.id,
                        raw_len: b.raw_len,
                        x: b.x.clone(),
                        y: b.y.clone(),
                        z: b.z.clone(),
                        style: b.style,
                        display_name: b.display_name.clone(),
                    })
                    .collect(),
                axes: self.axes3d_snapshot(cell),
                legend,
            },
            CellKind::Surf {
                x,
                y,
                z,
                kind,
                shading,
                colormap,
                caxis,
                colorbar,
            } => CellSnapshot::Surface {
                x: x.clone(),
                y: y.clone(),
                z: z.clone(),
                kind: *kind,
                shading: *shading,
                colormap: *colormap,
                caxis: caxis.or(crate::surface::z_range(z)),
                colorbar: *colorbar,
                vertex_normals: crate::surface::vertex_normals(x, y, z),
                axes: self.axes3d_snapshot(cell),
            },
            CellKind::ContourCell {
                x,
                y,
                z,
                levels,
                filled,
                colormap,
                caxis,
                colorbar,
            } => CellSnapshot::Contour {
                x: x.clone(),
                y: y.clone(),
                z: z.clone(),
                levels: levels.clone(),
                filled: *filled,
                colormap: *colormap,
                caxis: caxis.or(crate::surface::z_range(z)),
                colorbar: *colorbar,
                axes,
                legend,
            },
        }
    }

    /// محورهای سه‌بعدی حل‌شده + دوربین؛ حدود z از خود شبکه.
    fn axes3d_snapshot(&self, cell: &Cell) -> Axes3DSnapshot {
        let zlim = match &cell.kind {
            CellKind::Surf { z, .. } | CellKind::ContourCell { z, .. } => {
                crate::surface::z_range(z).unwrap_or([0.0, 1.0])
            }
            CellKind::Plot3 { series } => {
                let mut it = series
                    .iter()
                    .flat_map(|s| s.z.iter().copied())
                    .filter(|v| v.is_finite());
                match (it.next(),) {
                    (Some(mut lo),) => {
                        let mut hi = lo;
                        for v in it {
                            if v < lo {
                                lo = v;
                            }
                            if v > hi {
                                hi = v;
                            }
                        }
                        [lo, hi]
                    }
                    _ => [0.0, 1.0],
                }
            }
            _ => [0.0, 1.0],
        };
        let (mn_x, mx_x, mn_y, mx_y) = self.data_bounds(cell);
        Axes3DSnapshot {
            title: cell.axes.title.clone(),
            xlabel: cell.axes.xlabel.clone(),
            ylabel: cell.axes.ylabel.clone(),
            zlabel: cell.axes.zlabel.clone(),
            grid: cell.axes.grid,
            box_on: cell.axes.box3d,
            view: cell.axes.view3d.unwrap_or(View3::DEFAULT),
            x_limits: [mn_x, mx_x],
            y_limits: [mn_y, mx_y],
            z_limits: zlim,
        }
    }

    /// محورهای حل‌شده: حدود مؤثر (دستی > tight > خودکار tickaligned متلب)
    /// + تیک‌های اصلی/فرعی و برچسب‌ها (سفارشی کاربر مقدم بر خودکار).
    fn axes_snapshot(&self, cell: &Cell) -> AxesSnapshot {
        let a = &cell.axes;
        let (mn_x, mx_x, mn_y, mx_y) = self.data_bounds(cell);
        let has = self.has_data(cell);
        let (x_limits, x_ticks, x_minor, x_exp, x_auto) = axis_scale(
            a.limits_x,
            mn_x,
            mx_x,
            a.log_x,
            a.tight,
            a.x_ticks_custom.as_deref(),
            a.x_tick_labels.as_deref(),
            has,
        );
        let (y_limits, y_ticks, y_minor, y_exp, y_auto) = axis_scale(
            a.limits_y,
            mn_y,
            mx_y,
            a.log_y,
            a.tight,
            a.y_ticks_custom.as_deref(),
            a.y_tick_labels.as_deref(),
            has,
        );
        AxesSnapshot {
            title: a.title.clone(),
            xlabel: a.xlabel.clone(),
            ylabel: a.ylabel.clone(),
            grid: a.grid,
            x_limits,
            y_limits,
            equal_aspect: a.equal,
            log_x: a.log_x,
            log_y: a.log_y,
            visible: a.visible,
            x_ticks,
            y_ticks,
            x_minor_ticks: x_minor,
            y_minor_ticks: y_minor,
            grid_minor: a.grid_minor,
            box_on: a.box2d,
            square: a.square,
            x_exponent: x_exp,
            y_exponent: y_exp,
            x_ticks_auto: x_auto,
            y_ticks_auto: y_auto,
            font_size: a.font_size,
            font_name: a.font_name.clone(),
            axes_line_width: a.axes_line_width,
            title_style: resolve_label_style(&a.title_style),
            xlabel_style: resolve_label_style(&a.xlabel_style),
            ylabel_style: resolve_label_style(&a.ylabel_style),
            texts: a
                .texts
                .iter()
                .map(|t| TextSnapshot {
                    x: t.x,
                    y: t.y,
                    text: t.text.clone(),
                    font_size: t.font_size,
                    color: t.color.map(ColorSnapshot::from),
                    h_align: t.h_align,
                    v_align: t.v_align,
                })
                .collect(),
        }
    }

    /// آیا سلول داده‌ای برای کادربندی خودکار دارد؟
    fn has_data(&self, cell: &Cell) -> bool {
        match &cell.kind {
            CellKind::Empty => false,
            CellKind::Lines { series, .. }
            | CellKind::Bars { series, .. }
            | CellKind::Area { series, .. }
            | CellKind::Fills { series, .. }
            | CellKind::Polar { series, .. } => !series.is_empty(),
            CellKind::Errors { series } => !series.is_empty(),
            CellKind::Hist { edges, .. } => !edges.is_empty(),
            CellKind::Plot3 { series } => !series.is_empty(),
            CellKind::Surf { x, .. } | CellKind::ContourCell { x, .. } => !x.is_empty(),
        }
    }

    /// دادهٔ خام یک سری — پایهٔ re-decimation زوم (سند ۰۲ §7): دادهٔ کامل
    /// در Rust می‌ماند و هر viewport جدید از همین بازسازی می‌شود.
    pub fn series_raw(
        &self,
        figure_id: u64,
        cell_index: u32,
        series_id: u64,
    ) -> Option<(&[f64], &[f64])> {
        let fig = self.figures.iter().find(|f| f.id == figure_id)?;
        let cell = fig.cells.get(&cell_index)?;
        match &cell.kind {
            CellKind::Lines { series, .. }
            | CellKind::Bars { series, .. }
            | CellKind::Area { series, .. }
            | CellKind::Fills { series, .. }
            | CellKind::Polar { series, .. } => series
                .iter()
                .find(|s| s.id == series_id)
                .map(|s| (s.raw_x.as_slice(), s.raw_y.as_slice())),
            CellKind::Errors { series } => series
                .iter()
                .find(|s| s.id == series_id)
                .map(|s| (s.raw_x.as_slice(), s.raw_y.as_slice())),
            CellKind::Plot3 { .. } => {
                // منحنی فضایی: نمایش = خام (بدون LTTB)؛ z با اندیس‌ها
                // جابه‌جا نمی‌شود پس re-decimation معنا ندارد.
                None
            }
            CellKind::Hist { .. }
            | CellKind::Empty
            | CellKind::Surf { .. }
            | CellKind::ContourCell { .. } => None,
        }
    }

    /// کادر دادهٔ خام سلول — برای حدود خودکار (شامل نوار خطا/خط مبنا/صفر میله).
    fn data_bounds(&self, cell: &Cell) -> (f64, f64, f64, f64) {
        let mut xs: Vec<f64> = Vec::new();
        let mut ys: Vec<f64> = Vec::new();
        match &cell.kind {
            CellKind::Empty => {}
            CellKind::Plot3 { series } => {
                for s in series {
                    xs.extend(s.x.iter().copied());
                    ys.extend(s.y.iter().copied());
                }
            }
            CellKind::Surf { x, y, .. } | CellKind::ContourCell { x, y, .. } => {
                xs.extend(x.iter().copied());
                ys.extend(y.iter().copied());
            }
            CellKind::Lines { series, .. }
            | CellKind::Fills { series }
            | CellKind::Polar { series } => {
                for s in series {
                    xs.extend(s.x.iter().copied());
                    ys.extend(s.y.iter().copied());
                }
            }
            CellKind::Bars { series, .. } => {
                for s in series {
                    xs.extend(s.x.iter().copied());
                    ys.extend(s.y.iter().copied());
                }
                ys.push(0.0);
            }
            CellKind::Area { series, baseline } => {
                for s in series {
                    xs.extend(s.x.iter().copied());
                    ys.extend(s.y.iter().copied());
                }
                ys.push(*baseline);
            }
            CellKind::Hist { edges, counts, .. } => {
                if let (Some(&first), Some(&last)) = (edges.first(), edges.last()) {
                    xs.push(first);
                    xs.push(last);
                }
                ys.push(0.0);
                ys.extend(counts.iter().copied());
            }
            CellKind::Errors { series } => {
                for s in series {
                    xs.extend(s.x.iter().copied());
                    for i in 0..s.y.len() {
                        ys.push(s.y[i]);
                        if let Some(e) = &s.y_err {
                            if i < e.neg.len() {
                                ys.push(s.y[i] - e.neg[i]);
                            }
                            if i < e.pos.len() {
                                ys.push(s.y[i] + e.pos[i]);
                            }
                        }
                        if let Some(e) = &s.x_err {
                            if i < e.neg.len() {
                                xs.push(s.x[i] - e.neg[i]);
                            }
                            if i < e.pos.len() {
                                xs.push(s.x[i] + e.pos[i]);
                            }
                        }
                    }
                }
            }
        }
        let fold = |v: &[f64]| -> (f64, f64) {
            let fin: Vec<f64> = v.iter().copied().filter(|p| p.is_finite()).collect();
            if fin.is_empty() {
                (0.0, 1.0)
            } else {
                (
                    fin.iter().copied().fold(f64::INFINITY, f64::min),
                    fin.iter().copied().fold(f64::NEG_INFINITY, f64::max),
                )
            }
        };
        let (a, b) = fold(&xs);
        let (c, d) = fold(&ys);
        (a, b, c, d)
    }
}

impl BuiltSeries {
    fn snap(&self) -> SeriesSnapshot {
        SeriesSnapshot {
            id: self.id,
            raw_len: self.raw_len,
            x: self.x.clone(),
            y: self.y.clone(),
            style: self.style,
            display_name: self.display_name.clone(),
        }
    }
}

impl BuiltErrSeries {
    fn snap(&self) -> ErrSeriesSnapshot {
        ErrSeriesSnapshot {
            id: self.id,
            raw_len: self.raw_len,
            x: self.x.clone(),
            y: self.y.clone(),
            x_err: self.x_err.clone(),
            y_err: self.y_err.clone(),
            style: self.style,
            display_name: self.display_name.clone(),
        }
    }
}

impl From<PlotColorSpec> for ColorSnapshot {
    fn from(c: PlotColorSpec) -> Self {
        match c {
            PlotColorSpec::Palette(i) => ColorSnapshot::Palette(i),
            PlotColorSpec::Rgb { r, g, b } => ColorSnapshot::Rgb { r, g, b },
        }
    }
}

/// یک محور: حدود نهایی + تیک‌های اصلی (با برچسب) + فرعی + توان برچسب +
/// «خودکار بودن تیک». ترتیب اولویت حدود: دستی معتبر > tight > خودکار
/// (tickaligned). محور لگاریتمی فقط دادهٔ مثبت را می‌بیند (پارتی متلب).
#[allow(clippy::type_complexity, clippy::too_many_arguments)]
fn axis_scale(
    manual: Option<[f64; 2]>,
    dmin: f64,
    dmax: f64,
    log: bool,
    tight: bool,
    custom: Option<&[Tick]>,
    labels: Option<&[String]>,
    has_data: bool,
) -> ([f64; 2], Vec<Tick>, Vec<f64>, Option<i32>, bool) {
    let manual = manual.filter(|[lo, hi]| lo.is_finite() && hi.is_finite() && lo < hi);
    // دادهٔ مثبت برای لگاریتمی
    let (pmin, pmax) = if log {
        if dmin > 0.0 {
            (dmin, dmax.max(dmin))
        } else if dmax > 0.0 {
            (1e-3_f64.min(dmax), dmax)
        } else {
            (0.1, 10.0)
        }
    } else {
        (dmin, dmax)
    };
    let base = if log {
        match manual {
            Some(l) if l[0] > 0.0 => ticks::scale_for_limits(l, true),
            Some(l) => ticks::scale_for_limits([pmin.min(l[1]), l[1]], true),
            None if tight && has_data => ticks::scale_for_limits([pmin, pmax], true),
            None if has_data => ticks::auto_scale(pmin, pmax, true),
            None => ticks::auto_scale(0.1, 10.0, true),
        }
    } else {
        match manual {
            Some(l) => ticks::scale_for_limits(l, false),
            None if tight && has_data => ticks::scale_for_limits([dmin, dmax], false),
            None if has_data => ticks::auto_scale(dmin, dmax, false),
            None => ticks::auto_scale(0.0, 1.0, false),
        }
    };
    let (mut major, mut minor, mut exponent, auto) = (base.major, base.minor, base.exponent, true);
    if let Some(custom) = custom {
        // تیک‌های سفارشی: برچسب کاربر، وگرنه قالب خودکار متلب
        let positions: Vec<f64> = custom.iter().map(|t| t.position).collect();
        let user_labels: Vec<String> = custom.iter().filter_map(|t| t.label.clone()).collect();
        let mut ticks: Vec<Tick> = if user_labels.len() == custom.len() {
            custom.to_vec()
        } else {
            ticks::label_ticks(&positions, log)
        };
        if let Some(ls) = labels {
            for (i, t) in ticks.iter_mut().enumerate() {
                t.label = Some(ls[i % ls.len()].clone());
            }
            exponent = None;
        } else {
            exponent = if log {
                None
            } else {
                ticks::tick_exponent(&positions)
            };
        }
        major = ticks;
        minor = Vec::new();
        return (base.limits, major, minor, exponent, false);
    }
    if let Some(ls) = labels {
        // `xticklabels` روی تیک‌های خودکار: چرخشی (پارتی متلب)
        for (i, t) in major.iter_mut().enumerate() {
            t.label = Some(ls[i % ls.len()].clone());
        }
        exponent = None;
    }
    (base.limits, major, minor, exponent, auto)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::spec::{ErrorPair, FillPair, LegendPos, PlotOp, SeriesData, SeriesPair, StyleSpec};

    /// سری پیش‌فرض برای تست‌ها.
    fn sop(d: SeriesData) -> SeriesPair {
        SeriesPair {
            data: d,
            style: StyleSpec::default(),
        }
    }

    fn data(n: usize) -> SeriesData {
        SeriesData {
            x: (0..n).map(|i| i as f64).collect(),
            y: (0..n).map(|i| (i as f64 * 0.1).sin()).collect(),
        }
    }

    fn apply_all(ops: Vec<PlotOp>) -> FigureState {
        let mut st = FigureState::new();
        for op in ops {
            st.apply(op);
        }
        st
    }

    #[test]
    fn bare_plot_creates_figure_one_line_series() {
        let st = apply_all(vec![PlotOp::Line {
            series: vec![sop(data(10))],
        }]);
        let snaps = st.snapshots();
        assert_eq!(snaps.len(), 1);
        assert_eq!(snaps[0].figure_id, 1);
        let CellSnapshot::Line { series, axes, .. } = &snaps[0].spec else {
            panic!("expected Line");
        };
        assert_eq!(series.len(), 1);
        assert_eq!(series[0].raw_len, 10);
        assert_eq!(series[0].style.color, ColorSnapshot::Palette(0));
        assert_eq!(series[0].style.dash, DashSpec::Solid);
        // v4: تیک‌های خودکار متلب در موتور ساخته می‌شوند
        assert!(axes.x_ticks_auto && axes.y_ticks_auto);
        assert!(!axes.x_ticks.is_empty());
        assert!(!axes.y_ticks.is_empty());
        // x داده 0..9 → tickaligned [0 10] با تیک‌های 0..10 گام ۲
        assert_eq!(axes.x_limits, [0.0, 10.0]);
        let xt: Vec<f64> = axes.x_ticks.iter().map(|t| t.position).collect();
        assert_eq!(xt, vec![0.0, 2.0, 4.0, 6.0, 8.0, 10.0]);
    }

    /// گام 3.5.2 — باگ کاربر: semilogx بعد از نشست قبلی با legend،
    /// زیر نمودار تازه «sin/cos» مانده بود. جایگزینی بدون hold باید
    /// حاشیه‌نویسی‌ها را پاک کند ولی grid را نگه دارد (پارتی متلب).
    #[test]
    fn replace_clears_stale_annotations_keeps_grid() {
        let st = apply_all(vec![
            PlotOp::Line {
                series: vec![sop(data(3))],
            },
            PlotOp::Legend {
                entries: Some(vec!["sin".into(), "cos".into()]),
                position: LegendPos::SouthWest,
                horizontal: false,
                num_columns: None,
                box_on: None,
                font_size: None,
            },
            PlotOp::Title { text: "old".into() },
            PlotOp::XLabel { text: "t".into() },
            PlotOp::SetLog { x: true, y: false },
            PlotOp::Grid { on: true },
            PlotOp::XTicks {
                ticks: vec![Tick {
                    position: 1.0,
                    label: Some("یک".into()),
                }],
            },
            // جایگزینی بدون hold → fresh axes
            PlotOp::Line {
                series: vec![sop(data(5))],
            },
        ]);
        let CellSnapshot::Line {
            series,
            axes,
            legend,
        } = &st.snapshots()[0].spec
        else {
            panic!("expected Line");
        };
        assert_eq!(series.len(), 1, "old series replaced");
        assert_eq!(series[0].raw_len, 5);
        assert!(legend.is_none(), "stale legend must be cleared");
        assert!(axes.title.is_none());
        assert!(axes.xlabel.is_none());
        assert!(!axes.log_x, "stale log flag must be cleared");
        assert!(axes.x_ticks_auto, "custom ticks back to auto");
        assert!(axes.grid, "grid persists across replace (MATLAB parity)");
    }

    /// زیر hold هیچ ریستی نیست: legend و سری‌ها می‌مانند.
    #[test]
    fn hold_appends_keep_legend() {
        let st = apply_all(vec![
            PlotOp::Line {
                series: vec![sop(data(3))],
            },
            PlotOp::Legend {
                entries: Some(vec!["a".into()]),
                position: LegendPos::Best,
                horizontal: false,
                num_columns: None,
                box_on: None,
                font_size: None,
            },
            PlotOp::Hold { on: true },
            PlotOp::Line {
                series: vec![sop(data(3))],
            },
        ]);
        let CellSnapshot::Line { series, legend, .. } = &st.snapshots()[0].spec else {
            panic!("expected Line");
        };
        assert_eq!(series.len(), 2);
        assert!(legend.is_some(), "legend under hold must stay");
    }

    #[test]
    fn palette_cycles_and_hold_appends() {
        let st = apply_all(vec![
            PlotOp::Line {
                series: vec![sop(data(3))],
            },
            PlotOp::Hold { on: true },
            PlotOp::Line {
                series: vec![sop(data(3))],
            },
            PlotOp::Line {
                series: vec![sop(data(3))],
            },
        ]);
        let CellSnapshot::Line { series, .. } = &st.snapshots()[0].spec else {
            panic!()
        };
        assert_eq!(series.len(), 3);
        assert_eq!(series[0].style.color, ColorSnapshot::Palette(0));
        assert_eq!(series[1].style.color, ColorSnapshot::Palette(1));
        assert_eq!(series[2].style.color, ColorSnapshot::Palette(2));
    }

    #[test]
    fn no_hold_replaces_and_resets_palette() {
        let st = apply_all(vec![
            PlotOp::Line {
                series: vec![sop(data(3))],
            },
            PlotOp::Line {
                series: vec![sop(data(3))],
            },
        ]);
        let CellSnapshot::Line { series, .. } = &st.snapshots()[0].spec else {
            panic!()
        };
        assert_eq!(series.len(), 1);
        assert_eq!(series[0].style.color, ColorSnapshot::Palette(0));
    }

    #[test]
    fn scatter_defaults_to_marker_only_and_scatter_variant() {
        let st = apply_all(vec![PlotOp::Scatter {
            series: vec![sop(data(4))],
        }]);
        let CellSnapshot::Scatter { series, .. } = &st.snapshots()[0].spec else {
            panic!("expected Scatter");
        };
        assert_eq!(series[0].style.dash, DashSpec::Invisible);
        assert_eq!(series[0].style.marker, Some(MarkerSpec::Circle));
        // خط‌اسپک صریح مارکر را بازنویسی می‌کند
        let st = apply_all(vec![PlotOp::Scatter {
            series: vec![SeriesPair {
                data: data(4),
                style: StyleSpec {
                    marker: Some(MarkerSpec::Star),
                    ..StyleSpec::default()
                },
            }],
        }]);
        let CellSnapshot::Scatter { series, .. } = &st.snapshots()[0].spec else {
            panic!()
        };
        assert_eq!(series[0].style.marker, Some(MarkerSpec::Star));
    }

    #[test]
    fn mixed_line_scatter_under_hold_unifies_as_line() {
        let st = apply_all(vec![
            PlotOp::Line {
                series: vec![sop(data(3))],
            },
            PlotOp::Hold { on: true },
            PlotOp::Scatter {
                series: vec![sop(data(3))],
            },
        ]);
        let CellSnapshot::Line { series, .. } = &st.snapshots()[0].spec else {
            panic!("mixed → Line");
        };
        assert_eq!(series.len(), 2);
        assert_eq!(series[1].style.dash, DashSpec::Invisible);
    }

    #[test]
    fn different_kind_under_hold_replaces_documented() {
        let st = apply_all(vec![
            PlotOp::Line {
                series: vec![sop(data(3))],
            },
            PlotOp::Hold { on: true },
            PlotOp::Bar {
                series: vec![sop(data(3))],
                width: None,
                horizontal: false,
                stacked: false,
            },
        ]);
        assert!(matches!(&st.snapshots()[0].spec, CellSnapshot::Bar { .. }));
    }

    #[test]
    fn bar_defaults_and_last_call_wins() {
        let st = apply_all(vec![PlotOp::Bar {
            series: vec![sop(data(3))],
            width: Some(0.5),
            horizontal: true,
            stacked: false,
        }]);
        let CellSnapshot::Bar {
            width,
            horizontal,
            stacked,
            ..
        } = &st.snapshots()[0].spec
        else {
            panic!()
        };
        assert!((width - 0.5).abs() < 1e-6);
        assert!(*horizontal);
        assert!(!*stacked);
        // محور y خودکار صفر را دربر می‌گیرد
        let CellSnapshot::Bar { axes, .. } = &st.snapshots()[0].spec else {
            panic!()
        };
        assert!(axes.y_limits[0] <= 0.0 && axes.y_limits[1] >= 0.0);
    }

    #[test]
    fn axis_grid_labels_and_limits_flow_into_axes() {
        // پس از گام 3.5.2: گزارهٔ داده‌ای جایگزین‌کننده حاشیه‌نویسیِ
        // «قبل از خودش» را پاک می‌کند (fresh axes) — مثل متلب. پس ترتیب
        // واقعی کاربر: اول Line، بعد حاشیه‌نویسی. grid می‌ماند.
        let st = apply_all(vec![
            PlotOp::Line {
                series: vec![sop(data(3))],
            },
            PlotOp::Grid { on: true },
            PlotOp::Title { text: "T".into() },
            PlotOp::XLabel { text: "t".into() },
            PlotOp::YLabel { text: "s".into() },
            PlotOp::AxisLimits {
                min_x: -1.0,
                max_x: 1.0,
                min_y: 0.0,
                max_y: 2.0,
            },
            PlotOp::AxisEqual { on: true },
        ]);
        let CellSnapshot::Line { axes, .. } = &st.snapshots()[0].spec else {
            panic!()
        };
        assert!(axes.grid);
        assert_eq!(axes.title.as_deref(), Some("T"));
        assert_eq!(axes.xlabel.as_deref(), Some("t"));
        assert_eq!(axes.ylabel.as_deref(), Some("s"));
        assert_eq!(axes.x_limits, [-1.0, 1.0]);
        assert_eq!(axes.y_limits, [0.0, 2.0]);
        assert!(axes.equal_aspect);
    }

    // ---- P3-b (گام 3.8): سه‌بعدی ----

    fn grid3() -> (Vec<f64>, Vec<f64>, Vec<Vec<f64>>) {
        let x = vec![0.0, 1.0, 2.0];
        let y = vec![0.0, 1.0];
        let z = vec![vec![1.0, 2.0, 3.0], vec![4.0, 5.0, 6.0]];
        (x, y, z)
    }

    #[test]
    fn surf_builds_surface_snapshot_with_normals_and_view() {
        let (x, y, z) = grid3();
        let st = apply_all(vec![
            PlotOp::Surface {
                x,
                y,
                z,
                kind: SurfKind::Surf,
                shading: Shading3::Flat,
                colormap: Colormap::Parula,
                caxis: None,
                colorbar: false,
            },
            PlotOp::View {
                v: View3 { az: 45.0, el: 25.0 },
            },
            PlotOp::ZLabel {
                text: "ارتفاع".into(),
            },
        ]);
        let CellSnapshot::Surface {
            x,
            z,
            axes,
            caxis,
            vertex_normals,
            ..
        } = &st.snapshots()[0].spec
        else {
            panic!()
        };
        assert_eq!(x.len(), 3);
        assert_eq!(z.len(), 2);
        assert_eq!(vertex_normals.len(), 2 * 3 * 3, "stride ۳ برای هر رأس");
        assert_eq!(caxis, &Some([1.0, 6.0]), "caxis خودکار از z");
        assert_eq!(axes.zlabel.as_deref(), Some("ارتفاع"));
        assert_eq!(axes.view, View3 { az: 45.0, el: 25.0 });
        assert_eq!(axes.z_limits, [1.0, 6.0]);
    }

    #[test]
    fn mesh_and_colormap_and_colorbar_and_caxis_ops() {
        let (x, y, z) = grid3();
        let st = apply_all(vec![
            PlotOp::Surface {
                x,
                y,
                z,
                kind: SurfKind::Mesh,
                shading: Shading3::Faceted,
                colormap: Colormap::Parula,
                caxis: None,
                colorbar: false,
            },
            PlotOp::ColormapSet { cm: Colormap::Jet },
            PlotOp::Colorbar { on: true },
            PlotOp::Caxis {
                limits: Some([0.0, 10.0]),
            },
        ]);
        let CellSnapshot::Surface {
            kind,
            colormap,
            colorbar,
            caxis,
            ..
        } = &st.snapshots()[0].spec
        else {
            panic!()
        };
        assert_eq!(*kind, SurfKind::Mesh);
        assert_eq!(*colormap, Colormap::Jet);
        assert!(*colorbar);
        assert_eq!(*caxis, Some([0.0, 10.0]));
    }

    #[test]
    fn surf_always_replaces_even_under_hold() {
        let (x, y, z) = grid3();
        let (x2, y2, z2) = grid3();
        let st = apply_all(vec![
            PlotOp::Hold { on: true },
            PlotOp::Surface {
                x,
                y,
                z,
                kind: SurfKind::Surf,
                shading: Shading3::Flat,
                colormap: Colormap::Parula,
                caxis: None,
                colorbar: false,
            },
            PlotOp::Surface {
                x: x2,
                y: y2,
                z: z2,
                kind: SurfKind::Surf,
                shading: Shading3::Flat,
                colormap: Colormap::Parula,
                caxis: None,
                colorbar: false,
            },
        ]);
        // یک سطح در سلول — جایگزینی (پارتی histogram؛ واگرایی ثبت‌شده)
        let CellSnapshot::Surface { x, .. } = &st.snapshots()[0].spec else {
            panic!()
        };
        assert_eq!(x.len(), 3);
    }

    #[test]
    fn plot3_appends_under_hold_and_autolegends() {
        let mk = |seed: f64| crate::spec::Series3Pair {
            data: SeriesData {
                x: vec![0.0, 1.0, 2.0],
                y: vec![seed, seed + 1.0, seed + 2.0],
            },
            z: vec![0.0, 0.5, 1.0],
            style: StyleSpec {
                label: if seed == 0.0 {
                    Some("منحنی الف".into())
                } else {
                    None
                },
                ..StyleSpec::default()
            },
        };
        let st = apply_all(vec![
            PlotOp::Hold { on: true },
            PlotOp::Plot3 {
                series: vec![mk(0.0)],
            },
            PlotOp::Plot3 {
                series: vec![mk(10.0)],
            },
        ]);
        let CellSnapshot::Plot3 { series, legend, .. } = &st.snapshots()[0].spec else {
            panic!()
        };
        assert_eq!(series.len(), 2, "الحاق زیر hold (پارتی plot)");
        assert_eq!(series[0].display_name.as_deref(), Some("منحنی الف"));
        // auto-legend: از DisplayName ساخته شد (حفرهٔ #4 سند ۱۳ — v3)
        assert_eq!(
            legend.as_ref().map(|l| l.entries.clone()),
            Some(vec!["منحنی الف".to_owned()])
        );
    }

    #[test]
    fn explicit_legend_beats_autolegend() {
        let p = crate::spec::Series3Pair {
            data: SeriesData {
                x: vec![0.0, 1.0],
                y: vec![0.0, 1.0],
            },
            z: vec![0.0, 1.0],
            style: StyleSpec {
                label: Some("خودکار".into()),
                ..StyleSpec::default()
            },
        };
        let st = apply_all(vec![
            PlotOp::Plot3 { series: vec![p] },
            PlotOp::Legend {
                entries: Some(vec!["صریح".into()]),
                position: LegendPos::North,
                horizontal: false,
                num_columns: None,
                box_on: None,
                font_size: None,
            },
        ]);
        let CellSnapshot::Plot3 { legend, .. } = &st.snapshots()[0].spec else {
            panic!()
        };
        assert_eq!(
            legend.as_ref().map(|l| l.entries[0].clone()),
            Some("صریح".into())
        );
    }

    #[test]
    fn contour_resolves_auto_levels_and_keeps_2d_axes() {
        let (x, y, z) = grid3();
        let st = apply_all(vec![PlotOp::Contour {
            x,
            y,
            z,
            levels: None,
            filled: true,
            colormap: Colormap::Parula,
            caxis: None,
            colorbar: true,
        }]);
        let CellSnapshot::Contour {
            levels,
            filled,
            colorbar,
            axes,
            ..
        } = &st.snapshots()[0].spec
        else {
            panic!()
        };
        assert!(*filled);
        assert!(*colorbar);
        assert!(
            !levels.is_empty() && levels.iter().all(|l| (1.0..6.0).contains(l)),
            "سطح‌های خودکار داخل دامنه: {levels:?}"
        );
        assert!(axes.x_limits[1] > axes.x_limits[0], "محور دوبعدی معتبر");
    }

    #[test]
    fn display_name_autolegend_on_2d_hold_too() {
        let mut sp = sop(data(5));
        sp.style.label = Some("sin".into());
        let mut sp2 = sop(data(5));
        sp2.style.label = Some("cos".into());
        let st = apply_all(vec![
            PlotOp::Hold { on: true },
            PlotOp::Line { series: vec![sp] },
            PlotOp::Line { series: vec![sp2] },
        ]);
        let CellSnapshot::Line { legend, .. } = &st.snapshots()[0].spec else {
            panic!()
        };
        assert_eq!(
            legend.as_ref().map(|l| l.entries.clone()),
            Some(vec!["sin".to_owned(), "cos".to_owned()])
        );
    }

    #[test]
    fn legend_op_sets_entries_and_position_on_active_cell() {
        let st = apply_all(vec![
            PlotOp::Line {
                series: vec![sop(data(3))],
            },
            PlotOp::Legend {
                entries: Some(vec!["sin".into(), "cos".into()]),
                position: LegendPos::SouthWest,
                horizontal: false,
                num_columns: None,
                box_on: None,
                font_size: None,
            },
        ]);
        let CellSnapshot::Line { legend, .. } = &st.snapshots()[0].spec else {
            panic!()
        };
        let l = legend.as_ref().expect("legend set");
        assert_eq!(l.entries, vec!["sin".to_owned(), "cos".to_owned()]);
        assert_eq!(l.position, LegendPos::SouthWest);
        // پیش‌فرض موقعیت = Best
        let st = apply_all(vec![PlotOp::Legend {
            entries: Some(vec!["a".into()]),
            position: LegendPos::Best,
            horizontal: false,
            num_columns: None,
            box_on: None,
            font_size: None,
        }]);
        let CellSnapshot::Line { legend, .. } = &st.snapshots()[0].spec else {
            panic!()
        };
        assert_eq!(legend.as_ref().unwrap().position, LegendPos::Best);
    }

    #[test]
    fn figures_are_independent_and_fig_selects() {
        let st = apply_all(vec![
            PlotOp::Line {
                series: vec![sop(data(3))],
            },
            PlotOp::ActivateFigure { id: Some(3) },
            PlotOp::Line {
                series: vec![sop(data(4))],
            },
            PlotOp::ActivateFigure { id: None }, // بعدی = 4
        ]);
        // {1, 3, 4} — شکل ۴ با figure جدید ایجاد شد (فعال)
        let snaps = st.snapshots();
        assert_eq!(snaps.len(), 3);
        assert_eq!(snaps[0].figure_id, 1);
        assert_eq!(snaps[1].figure_id, 3);
        assert_eq!(snaps[2].figure_id, 4);
        // سری بعدی به شکل فعال (۴) می‌رود؛ بقیه دست‌نخورده
        let mut st2 = st;
        st2.apply(PlotOp::Line {
            series: vec![sop(data(2))],
        });
        assert_eq!(st2.snapshots().len(), 3);
        let CellSnapshot::Line { series, .. } = &st2.snapshots()[2].spec else {
            panic!()
        };
        assert_eq!(series.len(), 1);
    }

    #[test]
    fn subplot_grid_builds_nested_snapshot() {
        let st = apply_all(vec![
            PlotOp::SubplotSelect {
                rows: 2,
                cols: 2,
                index: 1,
            },
            PlotOp::Line {
                series: vec![sop(data(3))],
            },
            PlotOp::SubplotSelect {
                rows: 2,
                cols: 2,
                index: 4,
            },
            PlotOp::Bar {
                series: vec![sop(data(3))],
                width: None,
                horizontal: false,
                stacked: false,
            },
        ]);
        let CellSnapshot::Subplot { rows, cols, cells } = &st.snapshots()[0].spec else {
            panic!("expected Subplot");
        };
        assert_eq!((*rows, *cols), (2, 2));
        assert_eq!(cells.len(), 2);
        assert_eq!((cells[0].row, cells[0].col), (0, 0));
        assert!(matches!(cells[0].spec, CellSnapshot::Line { .. }));
        assert_eq!((cells[1].row, cells[1].col), (1, 1));
        assert!(matches!(cells[1].spec, CellSnapshot::Bar { .. }));
    }

    #[test]
    fn subplot_invalid_index_defensively_clamps_to_one() {
        // ایندکس خارج ۱..=rows*cols دفاعاً به سلول ۱ می‌رود (خطای واقعی در builtin)
        let mut st = FigureState::new();
        st.apply(PlotOp::SubplotSelect {
            rows: 2,
            cols: 2,
            index: 5,
        });
        st.apply(PlotOp::Line {
            series: vec![sop(data(2))],
        });
        let CellSnapshot::Subplot { cells, .. } = &st.snapshots()[0].spec else {
            panic!()
        };
        assert_eq!((cells[0].row, cells[0].col), (0, 0));
    }

    #[test]
    fn axis_off_hides_axes_decoration_in_snapshot() {
        let st = apply_all(vec![
            PlotOp::AxisVisible { on: false },
            PlotOp::Line {
                series: vec![sop(data(3))],
            },
        ]);
        let CellSnapshot::Line { axes, .. } = &st.snapshots()[0].spec else {
            panic!()
        };
        assert!(!axes.visible);
        // پیش‌فرض: نمایان
        let st = apply_all(vec![PlotOp::Line {
            series: vec![sop(data(3))],
        }]);
        let CellSnapshot::Line { axes, .. } = &st.snapshots()[0].spec else {
            panic!()
        };
        assert!(axes.visible);
    }

    #[test]
    fn histogram_replaces_even_under_hold() {
        let st = apply_all(vec![
            PlotOp::Line {
                series: vec![sop(data(3))],
            },
            PlotOp::Hold { on: true },
            PlotOp::Histogram {
                edges: vec![0.0, 1.0, 2.0],
                counts: vec![3.0, 7.0],
                norm: HistNorm::Count,
                style: StyleSpec::default(),
            },
        ]);
        let CellSnapshot::Histogram {
            edges,
            counts,
            axes,
            ..
        } = &st.snapshots()[0].spec
        else {
            panic!("expected Histogram");
        };
        assert_eq!(edges, &[0.0, 1.0, 2.0]);
        assert_eq!(counts, &[3.0, 7.0]);
        assert!(axes.y_limits[0] <= 0.0 && axes.y_limits[1] >= 7.0);
    }

    #[test]
    fn fill_and_polar_and_area_shapes() {
        let st = apply_all(vec![PlotOp::Fill {
            polys: vec![
                FillPair {
                    data: data(4),
                    style: StyleSpec::default(),
                },
                FillPair {
                    data: data(4),
                    style: StyleSpec::default(),
                },
            ],
        }]);
        // هر چندضلعی رنگ خودش را از سیکل می‌گیرد (پارتی fill متلب)
        let CellSnapshot::Fill { series, .. } = &st.snapshots()[0].spec else {
            panic!()
        };
        assert_eq!(series.len(), 2);
        assert_eq!(series[0].style.color, ColorSnapshot::Palette(0));
        assert_eq!(series[1].style.color, ColorSnapshot::Palette(1));
        let st = apply_all(vec![PlotOp::Polar {
            series: vec![sop(data(4))],
        }]);
        assert!(matches!(st.snapshots()[0].spec, CellSnapshot::Polar { .. }));
        let st = apply_all(vec![PlotOp::Area {
            series: vec![sop(data(4))],
            baseline: 0.0,
        }]);
        let CellSnapshot::Area { baseline, axes, .. } = &st.snapshots()[0].spec else {
            panic!()
        };
        assert!((baseline - 0.0).abs() < 1e-12);
        assert!(axes.y_limits[0] <= 0.0); // خط مبنا در کادر
    }

    #[test]
    fn errorbar_series_keeps_bands() {
        let st = apply_all(vec![PlotOp::ErrorBar {
            series: vec![ErrorPair {
                data: SeriesData {
                    x: vec![1.0, 2.0, 3.0],
                    y: vec![1.0, 2.0, 3.0],
                },
                x_err: None,
                y_err: Some(ErrBand {
                    neg: vec![0.1; 3],
                    pos: vec![0.2; 3],
                }),
                style: StyleSpec::default(),
            }],
        }]);
        let CellSnapshot::ErrorBar { series, axes, .. } = &st.snapshots()[0].spec else {
            panic!()
        };
        assert_eq!(series.len(), 1);
        assert!(series[0].y_err.is_some());
        assert!(series[0].x_err.is_none());
        // کادر خودکار نوارها را دربر می‌گیرد
        assert!(axes.y_limits[0] < 1.0 && axes.y_limits[1] > 3.0);
    }

    #[test]
    fn lttb_threshold_applies_to_display_only() {
        let n = 10_000;
        let st = apply_all(vec![PlotOp::Line {
            series: vec![sop(data(n))],
        }]);
        let CellSnapshot::Line { series, .. } = &st.snapshots()[0].spec else {
            panic!()
        };
        assert_eq!(series[0].raw_len, n as u64);
        assert!(series[0].x.len() <= lttb::THRESHOLD);
        assert!(series[0].x.len() >= lttb::THRESHOLD - 2);
    }

    #[test]
    fn multi_series_call_lands_together_without_hold() {
        // plot(X, [Y1 Y2 Y3]) = سه سری در «یک» فراخوانی — همه با هم
        let st = apply_all(vec![PlotOp::Line {
            series: vec![sop(data(3)), sop(data(3)), sop(data(3))],
        }]);
        let CellSnapshot::Line { series, .. } = &st.snapshots()[0].spec else {
            panic!()
        };
        assert_eq!(series.len(), 3);
        assert_eq!(series[0].style.color, ColorSnapshot::Palette(0));
        assert_eq!(series[1].style.color, ColorSnapshot::Palette(1));
        assert_eq!(series[2].style.color, ColorSnapshot::Palette(2));
    }

    #[test]
    fn series_raw_exposes_full_data_for_redecimation() {
        let n = 10_000;
        let mut st = FigureState::new();
        st.apply(PlotOp::Line {
            series: vec![sop(data(n))],
        });
        let CellSnapshot::Line { series, .. } = &st.snapshots()[0].spec else {
            panic!()
        };
        let sid = series[0].id;
        let (rx, ry) = st.series_raw(1, 1, sid).expect("raw series");
        assert_eq!(rx.len(), n);
        assert_eq!(ry.len(), n);
        // نمایش کاسته، خام نه
        assert!(series[0].x.len() < rx.len());
        assert!(st.series_raw(99, 1, sid).is_none());
        assert!(st.series_raw(1, 1, 999).is_none());
    }

    #[test]
    fn touched_drains_once_per_figure() {
        let mut st = FigureState::new();
        st.apply(PlotOp::Line {
            series: vec![sop(data(2))],
        });
        st.apply(PlotOp::Grid { on: true });
        assert_eq!(st.take_touched(), vec![1]);
        assert!(st.take_touched().is_empty());
        st.apply(PlotOp::ActivateFigure { id: Some(2) });
        assert_eq!(st.take_touched(), vec![2]);
    }

    #[test]
    fn empty_cell_transports_as_empty_line_axes() {
        let st = apply_all(vec![PlotOp::Title {
            text: "فقط عنوان".into(),
        }]);
        let CellSnapshot::Line { series, axes, .. } = &st.snapshots()[0].spec else {
            panic!()
        };
        assert!(series.is_empty());
        assert_eq!(axes.title.as_deref(), Some("فقط عنوان"));
        assert_eq!(axes.x_limits, [0.0, 1.0]); // کادر پیش‌فرض
    }

    #[test]
    fn log_axes_get_log_ticks_and_positive_limits() {
        let st = apply_all(vec![
            PlotOp::Line {
                series: vec![sop(SeriesData {
                    x: vec![1.0, 10.0, 100.0],
                    y: vec![1.0, 10.0, 100.0],
                })],
            },
            PlotOp::AxisTight,
        ]);
        let CellSnapshot::Line { axes, .. } = &st.snapshots()[0].spec else {
            panic!()
        };
        assert!(!axes.log_x);
        // tight: بدون حاشیه
        assert!((axes.x_limits[0] - 1.0).abs() < 1e-9);
        assert!((axes.x_limits[1] - 100.0).abs() < 1e-9);
    }

    #[test]
    fn set_log_flags_flow_and_clamp_positive() {
        // semilogx: y خطی می‌ماند؛ x لگاریتمی و حدود نامثبت کف می‌خورد
        let st = apply_all(vec![
            PlotOp::Line {
                series: vec![sop(SeriesData {
                    x: vec![-5.0, 1.0, 50.0],
                    y: vec![1.0, 2.0, 3.0],
                })],
            },
            // پس از 3.5.2: SetLog بعد از Line می‌آید (fresh-axes در Line)
            PlotOp::SetLog { x: true, y: false },
        ]);
        let CellSnapshot::Line { axes, .. } = &st.snapshots()[0].spec else {
            panic!()
        };
        assert!(axes.log_x);
        assert!(!axes.log_y);
        assert!(axes.x_limits[0] > 0.0, "log x must be positive: {:?}", axes);
        // loglog: هر دو
        let st = apply_all(vec![
            PlotOp::Line {
                series: vec![sop(SeriesData {
                    x: vec![1.0, 10.0],
                    y: vec![1.0, 10.0],
                })],
            },
            PlotOp::SetLog { x: true, y: true },
        ]);
        let CellSnapshot::Line { axes, .. } = &st.snapshots()[0].spec else {
            panic!()
        };
        assert!(axes.log_x && axes.log_y);
    }

    #[test]
    fn xlim_sets_only_x_and_auto_clears() {
        // xlim دستی: y خودکار می‌ماند (داده + حاشیه)
        let st = apply_all(vec![
            PlotOp::Line {
                series: vec![sop(data(10))],
            },
            PlotOp::XLim {
                limits: Some([0.0, 1.0]),
            },
        ]);
        let CellSnapshot::Line { axes, .. } = &st.snapshots()[0].spec else {
            panic!()
        };
        assert_eq!(axes.x_limits, [0.0, 1.0]);
        // y خودکار (tickaligned متلب): بیشینهٔ sin(0.9) ≈ 0.783 → [0 0.8]
        assert_eq!(axes.y_limits, [0.0, 0.8], "y خودکار");
        assert!(axes.y_ticks_auto);
        // xlim('auto'): بازگشت به خودکار
        let st = apply_all(vec![
            PlotOp::Line {
                series: vec![sop(data(10))],
            },
            PlotOp::XLim {
                limits: Some([0.0, 1.0]),
            },
            PlotOp::XLim { limits: None },
        ]);
        let CellSnapshot::Line { axes, .. } = &st.snapshots()[0].spec else {
            panic!()
        };
        // xlim('auto'): داده 0..9 → tickaligned [0 10] (پارتی متلب)
        assert_eq!(axes.x_limits, [0.0, 10.0], "auto: {:?}", axes.x_limits);
        assert!(axes.x_ticks_auto);
    }

    #[test]
    fn hold_toggle_flips_the_flag() {
        let mut st = FigureState::new();
        st.apply(PlotOp::HoldToggle);
        assert!(st.active_cell_hold());
        st.apply(PlotOp::HoldToggle);
        assert!(!st.active_cell_hold());
        // toggle بعد از جایگزینی: سری دوم باید الحاق شود
        let st = apply_all(vec![
            PlotOp::Line {
                series: vec![sop(data(3))],
            },
            PlotOp::HoldToggle,
            PlotOp::Line {
                series: vec![sop(data(3))],
            },
        ]);
        let CellSnapshot::Line { series, .. } = &st.snapshots()[0].spec else {
            panic!()
        };
        assert_eq!(series.len(), 2);
    }

    #[test]
    fn custom_ticks_flow_and_empty_clears_to_auto() {
        let ticks = vec![
            Tick {
                position: 0.0,
                label: Some("a".into()),
            },
            Tick {
                position: 2.0,
                label: Some("b".into()),
            },
        ];
        let st = apply_all(vec![
            PlotOp::Line {
                series: vec![sop(data(4))],
            },
            PlotOp::XTicks {
                ticks: ticks.clone(),
            },
        ]);
        let CellSnapshot::Line { axes, .. } = &st.snapshots()[0].spec else {
            panic!()
        };
        assert_eq!(axes.x_ticks, ticks);
        assert!(!axes.x_ticks_auto);
        assert!(axes.y_ticks_auto && !axes.y_ticks.is_empty());
        // xticks([]) = پاک‌کردن به خودکار
        let st = apply_all(vec![
            PlotOp::XTicks { ticks },
            PlotOp::XTicks { ticks: Vec::new() },
        ]);
        let CellSnapshot::Line { axes, .. } = &st.snapshots()[0].spec else {
            panic!()
        };
        assert!(axes.x_ticks_auto && !axes.x_ticks.is_empty());
    }
}
