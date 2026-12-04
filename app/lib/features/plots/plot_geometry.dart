import 'dart:math' as math;
import 'dart:typed_data';

import 'package:flutter/material.dart';

import '../../src/rust/api.dart' as api;
import 'plot_layout.dart';
import 'plot_palette.dart';
import 'plot_text.dart';

export 'plot_layout.dart';

/// مدل میانی خنثی از قرارداد (freezed generated) — نقاش فقط با این کار
/// می‌کند تا هندسه بدون canvas و بدون union-walking تست شود (سند ۰۸).
///
/// گونه‌های ۳بعدی (Surface/Mesh/Contour/Plot3) رندر می‌شوند؛ فقط Quiver
/// هنوز بی‌رندر است و `null` برمی‌گردد.
///
/// تسک ۵۹ (ظاهر متلب): تیک/برچسب/توان/فرعی‌ها در نمای خانه از موتور
/// می‌آیند (اوراکل Octave — دقیقاً متلب)؛ در دید زوم‌شده پورت Dart
/// (`plot_ticks.dart`) همان الگوریتم را برای بازهٔ جاری اجرا می‌کند.

/// یک سری خطی‌گونه برای رسم و crosshair.
class SeriesGeom {
  SeriesGeom({
    required this.id,
    required this.x,
    required this.y,
    required this.color,
    required this.width,
    required this.dash,
    this.marker,
    this.markerSize,
    this.markerEdgeColor,
    this.markerFaceColor,
    this.markerEdgeWidth,
  });

  final int id;
  final List<double> x;
  final List<double> y;
  final Color color;

  /// ضخامت خط بر حسب pt (پیش‌فرض موتور ۰٫۵ — پیش‌فرض متلب).
  final double width;

  /// null = صاف؛ خالی = بدون خط (فقط مارکر).
  final List<double>? dash;
  final api.Marker? marker;

  /// اندازهٔ مارکر (pt) — null = پیش‌فرض ۶ (متلب).
  final double? markerSize;

  /// رنگ لبهٔ مارکر — null = همان رنگ خط.
  final Color? markerEdgeColor;

  /// رنگ رویهٔ مارکر — null = توخالی (پیش‌فرض `plot`، مثل متلب).
  final Color? markerFaceColor;

  /// عرض لبهٔ مارکر (pt) — null = همان عرض خط.
  final double? markerEdgeWidth;

  /// قطر مارکر برحسب پیکسل منطقی (MarkerSize متلب برحسب pt).
  double get markerPx {
    final s = markerSize;
    return (s == null || s <= 0 ? 6.0 : s) * kPtToPx;
  }

  /// ضخامت خط برحسب پیکسل منطقی.
  double get widthPx => math.max(width * kPtToPx, 0.5);

  Color get edgeColor => markerEdgeColor ?? color;
}

/// سبک متن عنوان/برچسب محور — هر فیلد null = پیش‌فرض جایگاه.
class GeomLabelStyle {
  const GeomLabelStyle({
    this.fontSize,
    this.bold,
    this.italic = false,
    this.color,
  });

  /// pt.
  final double? fontSize;
  final bool? bold;
  final bool italic;
  final Color? color;
}

/// تراز افقی/عمودی `text` — همان ترتیب قرارداد (HAlign/VAlign).
enum GeomHAlign { left, center, right }
enum GeomVAlign { top, middle, bottom }

/// حاشیه‌نویسی `text(x, y, str)` با مختصات داده.
class GeomText {
  const GeomText({
    required this.x,
    required this.y,
    required this.text,
    this.fontSize,
    this.color,
    this.hAlign = GeomHAlign.left,
    this.vAlign = GeomVAlign.middle,
  });

  final double x;
  final double y;
  final String text;

  /// pt — null = همان فونت محور.
  final double? fontSize;
  final Color? color;
  final GeomHAlign hAlign;
  final GeomVAlign vAlign;
}

/// محورهای حل‌شدهٔ یک سلول — حدود «خانه» (نمای اولیه از موتور).
class AxesData {
  AxesData({
    required this.title,
    required this.xlabel,
    required this.ylabel,
    required this.grid,
    required this.xLimits,
    required this.yLimits,
    required this.equalAspect,
    required this.logX,
    required this.logY,
    required this.visible,
    required this.xTicks,
    required this.yTicks,
    this.gridMinor = false,
    this.boxOn = false,
    this.square = false,
    this.xMinorTicks = const [],
    this.yMinorTicks = const [],
    this.xExponent,
    this.yExponent,
    this.xTicksAuto = true,
    this.yTicksAuto = true,
    this.fontSize = 10,
    this.fontName,
    this.axesLineWidth = 0.5,
    this.titleStyle = const GeomLabelStyle(),
    this.xlabelStyle = const GeomLabelStyle(),
    this.ylabelStyle = const GeomLabelStyle(),
    this.texts = const [],
  });

  final String? title;
  final String? xlabel;
  final String? ylabel;
  final bool grid;
  final (double, double) xLimits;
  final (double, double) yLimits;
  final bool equalAspect;
  final bool logX;
  final bool logY;
  final bool visible;

  /// تیک‌های موتور — در نمای خانه همان‌ها رسم می‌شوند (دقیقاً متلب)؛
  /// تیک دستی (`xTicksAuto == false`) در هر دید از همین فهرست می‌آید.
  final List<api.Tick> xTicks;
  final List<api.Tick> yTicks;

  /// شبکهٔ فرعی (`grid minor`).
  final bool gridMinor;

  /// کادر کامل محور (`box on`).
  final bool boxOn;

  /// `axis square`.
  final bool square;

  /// تیک‌های فرعی (بی‌برچسب) از موتور.
  final List<double> xMinorTicks;
  final List<double> yMinorTicks;

  /// توانِ برچسب‌های خودکار (`×10^k`) — برچسب‌ها مانتیس‌اند.
  final int? xExponent;
  final int? yExponent;

  /// تیک‌ها خودکارند (زوم بازتولید می‌کند) یا دستی.
  final bool xTicksAuto;
  final bool yTicksAuto;

  /// فونت محور (pt)، نام فونت، ضخامت خط محور (pt).
  final double fontSize;
  final String? fontName;
  final double axesLineWidth;

  final GeomLabelStyle titleStyle;
  final GeomLabelStyle xlabelStyle;
  final GeomLabelStyle ylabelStyle;

  final List<GeomText> texts;

  /// فونت برچسب تیک (px) — ۱۰۰٪ اندازهٔ فونت محور.
  TextStyle tickStyle() =>
      MatlabFont.style(fontSize * kPtToPx, family: fontName);

  /// اندازهٔ عنوان/برچسب محور: ۱۱۰٪ فونت محور (پیش‌فرض متلب) مگر آنکه
  /// `FontSize` آن لایه تنظیم شده باشد.
  double titlePt() => titleStyle.fontSize ?? fontSize * 1.1;
  double xlabelPt() => xlabelStyle.fontSize ?? fontSize * 1.1;
  double ylabelPt() => ylabelStyle.fontSize ?? fontSize * 1.1;

  TextStyle titleTextStyle() => MatlabFont.style(
        titlePt() * kPtToPx,
        color: titleStyle.color ?? MatlabColors.title,
        bold: titleStyle.bold ?? true,
        italic: titleStyle.italic,
        family: fontName,
      );

  /// [x] = true → xlabel، false → ylabel.
  TextStyle labelTextStyle({required bool x}) {
    final s = x ? xlabelStyle : ylabelStyle;
    return MatlabFont.style(
      (x ? xlabelPt() : ylabelPt()) * kPtToPx,
      color: s.color ?? MatlabColors.axes,
      bold: s.bold ?? false,
      italic: s.italic,
      family: fontName,
    );
  }
}

/// ورودی legend — entries با سری‌ها به‌ترتیب zip می‌شود.
class LegendData {
  LegendData(
    this.entries,
    this.position, {
    this.horizontal = false,
    this.numColumns,
    this.boxOn = true,
    this.fontSize,
  });

  final List<String> entries;
  final api.LegendPosition position;

  /// `Orientation horizontal` (چیدمان ردیفی).
  final bool horizontal;

  /// `NumColumns` — null = تک‌ستون.
  final int? numColumns;

  /// کادر legend (`box off` → بدون کادر).
  final bool boxOn;

  /// فونت legend (pt) — null = ۹ (پیش‌فرض متلب).
  final double? fontSize;

  /// بیرون از جعبهٔ محور؟ (northoutside/southoutside/eastoutside/westoutside)
  bool get outside => switch (position) {
        api.LegendPosition.northOutside ||
        api.LegendPosition.southOutside ||
        api.LegendPosition.eastOutside ||
        api.LegendPosition.westOutside =>
          true,
        _ => false,
      };

  /// فونت legend (px) — پیش‌فرض ۹pt = ۱۲px.
  double get fontPx => (fontSize ?? 9) * kPtToPx;
}

sealed class PlotCellData {
  AxesData? get axes => null;
  LegendData? get legend => null;

  /// سری‌های خطی‌گونه (هدف crosshair/data-tip).
  List<SeriesGeom> get crosshairSeries => const [];
}

class LineCellData extends PlotCellData {
  LineCellData({
    required this.series,
    required this.axes,
    this.legend,
  });

  @override
  final AxesData axes;
  @override
  final LegendData? legend;
  final List<SeriesGeom> series;

  @override
  List<SeriesGeom> get crosshairSeries => series;
}

class BarCellData extends PlotCellData {
  BarCellData({
    required this.series,
    required this.width,
    required this.horizontal,
    required this.stacked,
    required this.axes,
    this.legend,
  });

  final List<SeriesGeom> series;
  final double width;
  final bool horizontal;
  final bool stacked;
  @override
  final AxesData axes;
  @override
  final LegendData? legend;
}

class HistCellData extends PlotCellData {
  HistCellData({
    required this.binEdges,
    required this.counts,
    required this.color,
    required this.axes,
    this.legend,
  });

  final List<double> binEdges;
  final List<double> counts;
  final Color color;
  @override
  final AxesData axes;
  @override
  final LegendData? legend;
}

class AreaCellData extends PlotCellData {
  AreaCellData({
    required this.series,
    required this.baseline,
    required this.axes,
    this.legend,
  });

  final List<SeriesGeom> series;
  final double baseline;
  @override
  final AxesData axes;
  @override
  final LegendData? legend;

  @override
  List<SeriesGeom> get crosshairSeries => series;
}

class FillCellData extends PlotCellData {
  FillCellData({
    required this.polys,
    required this.axes,
    this.legend,
  });

  final List<SeriesGeom> polys;
  @override
  final AxesData axes;
  @override
  final LegendData? legend;

  @override
  List<SeriesGeom> get crosshairSeries => polys;
}

class PolarCellData extends PlotCellData {
  PolarCellData({required this.series, this.legend});

  final List<SeriesGeom> series;
  @override
  final LegendData? legend;

  @override
  List<SeriesGeom> get crosshairSeries => series;
}

class ErrorCellData extends PlotCellData {
  ErrorCellData({
    required this.series,
    required this.axes,
    this.legend,
  });

  final List<SeriesWithBand> series;
  @override
  final AxesData axes;
  @override
  final LegendData? legend;

  @override
  List<SeriesGeom> get crosshairSeries =>
      series.map((s) => s.base).toList();
}

/// سری errorbar: پایه + نوارهای قرینه/ناقرینه (null = بدون خطای آن محور).
class SeriesWithBand {
  SeriesWithBand({
    required this.base,
    required this.xNeg,
    required this.xPos,
    required this.yNeg,
    required this.yPos,
  });

  final SeriesGeom base;
  final List<double>? xNeg, xPos, yNeg, yPos;
}

/// محورهای سه‌بعدی + دوربین (v3 — گام 3.8).
class Axes3DData {
  Axes3DData({
    required this.title,
    required this.xlabel,
    required this.ylabel,
    required this.zlabel,
    required this.grid,
    required this.boxOn,
    required this.view,
    required this.xLimits,
    required this.yLimits,
    required this.zLimits,
  });

  final String? title, xlabel, ylabel, zlabel;
  final bool grid, boxOn;

  /// (az, el) بر حسب درجه — پیش‌فرض متلب (-37.5, 30).
  final (double, double) view;
  final (double, double) xLimits, yLimits, zLimits;
}

/// سری plot3 — منحنی فضایی.
class Series3DGeom {
  Series3DGeom({
    required this.x,
    required this.y,
    required this.z,
    required this.color,
    required this.width,
    required this.dash,
  });

  final List<double> x, y, z;
  final Color color;
  final double width;
  final List<double>? dash;
}

/// سطح surf/mesh — شبکهٔ منظم + نرمال رأس‌ها (از موتور).
class SurfaceCellData extends PlotCellData {
  SurfaceCellData({
    required this.x,
    required this.y,
    required this.z,
    required this.isMesh,
    required this.shading,
    required this.colormap,
    required this.caxis,
    required this.colorbar,
    required this.vertexNormals,
    required this.axes3d,
  });

  final List<double> x, y;

  /// z[i][j] — سطر i = y ثابت، ستون j = x ثابت (قرارداد meshgrid).
  final List<List<double>> z;
  final bool isMesh;
  final api.Shading shading;
  final api.Colormap colormap;
  final (double, double)? caxis;
  final bool colorbar;

  /// تخت، stride ۳ (nx, ny, nz) — row-major.
  final List<double> vertexNormals;
  final Axes3DData axes3d;

  @override
  AxesData? get axes => null; // مسیر چیدمان دوبعدی ندارد
  @override
  LegendData? get legend => null;
}

/// contour/contourf — رندر دوبعدی با محور معمولی.
class ContourCellData extends PlotCellData {
  ContourCellData({
    required this.x,
    required this.y,
    required this.z,
    required this.levels,
    required this.filled,
    required this.colormap,
    required this.caxis,
    required this.colorbar,
    required this.axes,
    this.legend,
  });

  final List<double> x, y;
  final List<List<double>> z;
  final List<double> levels;
  final bool filled;
  final api.Colormap colormap;
  final (double, double)? caxis;
  final bool colorbar;
  @override
  final AxesData axes;
  @override
  final LegendData? legend;
}

/// plot3 — منحنی فضایی + محور سه‌بعدی.
class Plot3CellData extends PlotCellData {
  Plot3CellData({
    required this.series,
    required this.axes3d,
    this.legend,
  });

  final List<Series3DGeom> series;
  final Axes3DData axes3d;
  @override
  final LegendData? legend;

  @override
  AxesData? get axes => null;
}

GeomLabelStyle _labelStyleOf(api.LabelStyle s) => GeomLabelStyle(
      fontSize: s.fontSize,
      bold: s.bold,
      italic: s.italic,
      color: s.color == null ? null : resolvePlotColor(s.color!),
    );

GeomText _textOf(api.TextAnnotation t) => GeomText(
      x: t.x,
      y: t.y,
      text: t.text,
      fontSize: t.fontSize,
      color: t.color == null ? null : resolvePlotColor(t.color!),
      hAlign: switch (t.hAlign) {
        api.HAlign.left => GeomHAlign.left,
        api.HAlign.center => GeomHAlign.center,
        api.HAlign.right => GeomHAlign.right,
      },
      vAlign: switch (t.vAlign) {
        api.VAlign.top => GeomVAlign.top,
        api.VAlign.middle => GeomVAlign.middle,
        api.VAlign.bottom => GeomVAlign.bottom,
      },
    );

/// استخراج مدل میانی از قرارداد — از v3 سه‌بعدی هم رندر می‌شود (گام 3.8).
PlotCellData? cellDataFromSpec(api.PlotSpec spec) {
  AxesData axesOf(api.Axes2D a) => AxesData(
        title: a.title,
        xlabel: a.xlabel,
        ylabel: a.ylabel,
        grid: a.grid,
        xLimits: a.xLimits == null
            ? (0, 1)
            : (a.xLimits!.min, a.xLimits!.max),
        yLimits: a.yLimits == null
            ? (0, 1)
            : (a.yLimits!.min, a.yLimits!.max),
        equalAspect: a.equalAspect,
        logX: a.logX,
        logY: a.logY,
        visible: a.visible,
        xTicks: a.xTicks,
        yTicks: a.yTicks,
        gridMinor: a.gridMinor,
        boxOn: a.boxOn,
        square: a.square,
        xMinorTicks: a.xMinorTicks,
        yMinorTicks: a.yMinorTicks,
        xExponent: a.xExponent,
        yExponent: a.yExponent,
        xTicksAuto: a.xTicksAuto,
        yTicksAuto: a.yTicksAuto,
        fontSize: a.fontSize,
        fontName: a.fontName,
        axesLineWidth: a.axesLineWidth,
        titleStyle: _labelStyleOf(a.titleStyle),
        xlabelStyle: _labelStyleOf(a.xlabelStyle),
        ylabelStyle: _labelStyleOf(a.ylabelStyle),
        texts: [for (final t in a.texts) _textOf(t)],
      );
  LegendData? legendOf(api.Legend? l) => l == null
      ? null
      : LegendData(
          l.entries,
          l.position,
          horizontal: l.horizontal,
          numColumns: l.numColumns,
          boxOn: l.boxOn,
          fontSize: l.fontSize,
        );
  Axes3DData axes3dOf(api.Axes3D a) => Axes3DData(
        title: a.title,
        xlabel: a.xlabel,
        ylabel: a.ylabel,
        zlabel: a.zlabel,
        grid: a.grid,
        boxOn: a.boxOn,
        view: (a.view.az, a.view.el),
        xLimits: (a.xLimits.min, a.xLimits.max),
        yLimits: (a.yLimits.min, a.yLimits.max),
        zLimits: (a.zLimits.min, a.zLimits.max),
      );
  SeriesGeom geomOf(BigInt id, Float64List x, Float64List y, api.LineStyle st) =>
      SeriesGeom(
        id: id.toInt(),
        x: x.toList(),
        y: y.toList(),
        color: resolvePlotColor(st.color),
        width: st.width,
        dash: dashPatternFor(st.dash),
        marker: st.marker == api.Marker.none ? null : st.marker,
        markerSize: st.markerSize,
        markerEdgeColor: st.markerEdgeColor == null
            ? null
            : resolvePlotColor(st.markerEdgeColor!),
        markerFaceColor: st.markerFaceColor == null
            ? null
            : resolvePlotColor(st.markerFaceColor!),
        markerEdgeWidth: st.markerEdgeWidth,
      );
  SeriesGeom seriesOf(api.Series2D s) => geomOf(s.id, s.x, s.y, s.style);
  List<SeriesGeom> seriesOfAll(Iterable<api.Series2D> ss) =>
      ss.map(seriesOf).toList();

  return switch (spec) {
    api.PlotSpec_Line2D() => LineCellData(
        series: seriesOfAll(spec.series),
        axes: axesOf(spec.axes),
        legend: legendOf(spec.legend),
      ),
    api.PlotSpec_Scatter2D() => LineCellData(
        series: seriesOfAll(spec.series),
        axes: axesOf(spec.axes),
        legend: legendOf(spec.legend),
      ),
    api.PlotSpec_Bar2D() => BarCellData(
        series: seriesOfAll(spec.series),
        width: spec.width,
        horizontal: spec.horizontal,
        stacked: spec.stacked,
        axes: axesOf(spec.axes),
        legend: legendOf(spec.legend),
      ),
    api.PlotSpec_Histogram() => HistCellData(
        binEdges: spec.binEdges.toList(),
        counts: spec.counts.toList(),
        color: resolvePlotColor(spec.style.color),
        axes: axesOf(spec.axes),
        legend: legendOf(spec.legend),
      ),
    api.PlotSpec_Area2D() => AreaCellData(
        series: seriesOfAll(spec.series),
        baseline: spec.baseline,
        axes: axesOf(spec.axes),
        legend: legendOf(spec.legend),
      ),
    api.PlotSpec_Fill2D() => FillCellData(
        polys: seriesOfAll(spec.series),
        axes: axesOf(spec.axes),
      ),
    api.PlotSpec_Polar() => PolarCellData(
        series: seriesOfAll(spec.series),
        legend: legendOf(spec.legend),
      ),
    api.PlotSpec_ErrorBar2D() => ErrorCellData(
        series: [
          for (final s in spec.series)
            SeriesWithBand(
              base: geomOf(s.id, s.x, s.y, s.style),
              xNeg: s.xErr?.neg.toList(),
              xPos: s.xErr?.pos.toList(),
              yNeg: s.yErr?.neg.toList(),
              yPos: s.yErr?.pos.toList(),
            ),
        ],
        axes: axesOf(spec.axes),
        legend: legendOf(spec.legend),
      ),
    api.PlotSpec_Surface() => SurfaceCellData(
        x: spec.x.toList(),
        y: spec.y.toList(),
        z: spec.z.map((r) => r.toList()).toList(),
        isMesh: false,
        shading: spec.shading,
        colormap: spec.colormap,
        caxis: spec.caxis == null ? null : (spec.caxis!.min, spec.caxis!.max),
        colorbar: spec.colorbar,
        vertexNormals: spec.vertexNormals.toList(),
        axes3d: axes3dOf(spec.axes),
      ),
    api.PlotSpec_Mesh() => SurfaceCellData(
        x: spec.x.toList(),
        y: spec.y.toList(),
        z: spec.z.map((r) => r.toList()).toList(),
        isMesh: true,
        shading: api.Shading.faceted,
        colormap: spec.colormap,
        caxis: spec.caxis == null ? null : (spec.caxis!.min, spec.caxis!.max),
        colorbar: spec.colorbar,
        vertexNormals: const [],
        axes3d: axes3dOf(spec.axes),
      ),
    api.PlotSpec_Contour() => ContourCellData(
        x: spec.x.toList(),
        y: spec.y.toList(),
        z: spec.z.map((r) => r.toList()).toList(),
        levels: spec.levels.toList(),
        filled: spec.filled,
        colormap: spec.colormap,
        caxis: spec.caxis == null ? null : (spec.caxis!.min, spec.caxis!.max),
        colorbar: spec.colorbar,
        axes: axesOf(spec.axes),
        legend: legendOf(spec.legend),
      ),
    api.PlotSpec_Plot3() => Plot3CellData(
        series: [
          for (final s in spec.series)
            Series3DGeom(
              x: s.x.toList(),
              y: s.y.toList(),
              z: s.z.toList(),
              color: resolvePlotColor(s.style.color),
              width: s.style.width,
              dash: dashPatternFor(s.style.dash),
            ),
        ],
        axes3d: axes3dOf(spec.axes),
        legend: legendOf(spec.legend),
      ),
    api.PlotSpec_Quiver() => null, // هنوز بی‌رندر (فهرست کوتاه v3)
    api.PlotSpec_Subplot() => null, // سطح صفحه مدیریت می‌شود
  };
}

// ---------------------------------------------------------------------------
// viewport در فضای داده — تنها منبع حقیقت زوم/پن (بازطراحی 3.4.1)
// ---------------------------------------------------------------------------

/// پنجرهٔ دید در مختصات داده. زوم/پن این را تغییر می‌دهد و در دید
/// زوم‌شده تیک‌ها برای همین پنجره ساخته می‌شوند (پورت Dart الگوریتم متلب).
class PlotViewport {
  const PlotViewport({
    required this.xMin,
    required this.xMax,
    required this.yMin,
    required this.yMax,
  });

  /// نمای خانه — حدود fit موتور.
  factory PlotViewport.home(AxesData axes) => PlotViewport(
        xMin: axes.xLimits.$1,
        xMax: axes.xLimits.$2,
        yMin: axes.yLimits.$1,
        yMax: axes.yLimits.$2,
      );

  /// جایگزین بی‌معنا (پلار — viewport ندارد).
  static const any = PlotViewport(xMin: 0, xMax: 1, yMin: 0, yMax: 1);

  final double xMin, xMax, yMin, yMax;

  double get xSpan => xMax - xMin;
  double get ySpan => yMax - yMin;
  double get xCenter => (xMin + xMax) / 2;
  double get yCenter => (yMin + yMax) / 2;

  bool get isValid =>
      xSpan.isFinite && ySpan.isFinite && xSpan > 0 && ySpan > 0;

  /// زوم حول یک نقطهٔ داده‌ای (focal) — همان نقطه زیر انگشت سر جایش
  /// می‌ماند: فاصله‌های focal با ۱/factor کوچک/بزرگ می‌شوند.
  PlotViewport zoomAt({
    required double focalX,
    required double focalY,
    required double factor,
  }) {
    if (!factor.isFinite || factor <= 0) return this;
    return PlotViewport(
      xMin: focalX - (focalX - xMin) / factor,
      xMax: focalX + (xMax - focalX) / factor,
      yMin: focalY - (focalY - yMin) / factor,
      yMax: focalY + (yMax - focalY) / factor,
    );
  }

  /// پن به پیکسل — محتوا با انگشت حرکت می‌کند (درگ راست = دید به چپ).
  PlotViewport panPixels(Offset deltaPx, Size viewSize) {
    if (viewSize.width <= 0 || viewSize.height <= 0) return this;
    return PlotViewport(
      xMin: xMin - deltaPx.dx * xSpan / viewSize.width,
      xMax: xMax - deltaPx.dx * xSpan / viewSize.width,
      yMin: yMin + deltaPx.dy * ySpan / viewSize.height,
      yMax: yMax + deltaPx.dy * ySpan / viewSize.height,
    );
  }

  /// حد معقول دید: span هر محور در [خانه/۱۰۰۰۰، خانه×۴] — مرکز آزاد
  /// (مثل متلب می‌شود به فضای خالی هم پن کرد).
  PlotViewport clamped(PlotViewport home) {
    if (!isValid) return home.isValid ? home : this;
    final xS = xSpan.clamp(home.xSpan / 10000, home.xSpan * 4);
    final yS = ySpan.clamp(home.ySpan / 10000, home.ySpan * 4);
    return PlotViewport(
      xMin: xCenter - xS / 2,
      xMax: xCenter + xS / 2,
      yMin: yCenter - yS / 2,
      yMax: yCenter + yS / 2,
    );
  }

  @override
  bool operator ==(Object other) =>
      other is PlotViewport &&
      other.xMin == xMin &&
      other.xMax == xMax &&
      other.yMin == yMin &&
      other.yMax == yMax;

  @override
  int get hashCode => Object.hash(xMin, xMax, yMin, yMax);
}

/// مپینگ خطی داده→صفحه — مقدار مپ‌شدهٔ مستقیم.
double linearMap(
    double d, double dMin, double dMax, double sMin, double sMax) {
  final span = (dMax - dMin).abs() < 1e-12 ? 1.0 : (dMax - dMin);
  return sMin + (d - dMin) / span * (sMax - sMin);
}

// ---------------------------------------------------------------------------
// snap و tip
// ---------------------------------------------------------------------------

/// snap crosshair به نزدیک‌ترین رأس سری — binary search روی سری‌های
/// یکنوای x (سند ۰۶ §7.3)، scan کامل برای نامنظم‌ها.
CrosshairSnap? snapToNearest(
  List<SeriesGeom> series,
  double dataX,
  double dataY,
) {
  CrosshairSnap? best;
  var bestDist = double.infinity;
  for (var si = 0; si < series.length; si++) {
    final s = series[si];
    if (s.x.isEmpty) continue;
    final monotone = _isMonotone(s.x);
    final candidateIdx = monotone
        ? _nearestByBinarySearch(s.x, dataX)
        : _nearestByScan(s.x, s.y, dataX, dataY);
    final idxs = monotone ? _neighbors(s.x, candidateIdx) : [candidateIdx];
    for (final i in idxs) {
      if (i < 0 || i >= s.x.length) continue;
      final dx = s.x[i] - dataX;
      final dy = s.y[i] - dataY;
      final d = dx * dx + dy * dy;
      if (d < bestDist) {
        bestDist = d;
        best = CrosshairSnap(
          seriesId: s.id,
          seriesIndex: si,
          color: s.color,
          x: s.x[i],
          y: s.y[i],
        );
      }
    }
  }
  return best;
}

class CrosshairSnap {
  CrosshairSnap({
    required this.seriesId,
    required this.seriesIndex,
    required this.color,
    required this.x,
    required this.y,
  });

  final int seriesId;
  final int seriesIndex;
  final Color color;
  final double x;
  final double y;
}

/// data-tip پایدار — با TAP نزدیک یک رأس کاشته می‌شود (کشف‌پذیر، برخلاف
/// نگه‌داشتنِ پنهان 3.4).
class DataTip {
  DataTip({
    required this.seriesId,
    required this.seriesIndex,
    required this.color,
    required this.x,
    required this.y,
  });

  final int seriesId;
  final int seriesIndex;
  final Color color;
  final double x;
  final double y;
}

/// انتخاب tip با تپ: نزدیک‌ترین رأس در شعاع پیکسلی — برخورد در فضای
/// صفحه (شعاع لمس، نه داده — روی محورهای با مقیاس متفاوت درست است).
DataTip? pickTip(
  List<SeriesGeom> series,
  CellLayout layout, {
  required Offset positionPx,
  double radiusPx = 48,
}) {
  DataTip? best;
  var bestDist = double.infinity;
  final r2 = radiusPx * radiusPx;
  for (var si = 0; si < series.length; si++) {
    final s = series[si];
    for (var i = 0; i < s.x.length; i++) {
      final x = s.x[i];
      final y = s.y[i];
      if (!x.isFinite || !y.isFinite) continue;
      final p = layout.dataToScreen(x, y);
      final d2 = (p - positionPx).distanceSquared;
      if (d2 <= r2 && d2 < bestDist) {
        bestDist = d2;
        best = DataTip(
          seriesId: s.id,
          seriesIndex: si,
          color: s.color,
          x: x,
          y: y,
        );
      }
    }
  }
  return best;
}

bool _isMonotone(List<double> x) {
  if (x.length < 2) return true;
  var up = true;
  var down = true;
  for (var i = 1; i < x.length; i++) {
    if (x[i] < x[i - 1]) up = false;
    if (x[i] > x[i - 1]) down = false;
    if (!up && !down) return false;
  }
  return up || down;
}

int _nearestByBinarySearch(List<double> x, double target) {
  var lo = 0;
  var hi = x.length - 1;
  while (hi - lo > 1) {
    final mid = (lo + hi) >> 1;
    if (x[mid] < target) {
      lo = mid;
    } else {
      hi = mid;
    }
  }
  return (x[lo] - target).abs() <= (x[hi] - target).abs() ? lo : hi;
}

int _nearestByScan(List<double> x, List<double> y, double tx, double ty) {
  var best = 0;
  var bestD = double.infinity;
  for (var i = 0; i < x.length; i++) {
    final dx = x[i] - tx;
    final dy = y[i] - ty;
    final d = dx * dx + dy * dy;
    if (d < bestD) {
      bestD = d;
      best = i;
    }
  }
  return best;
}

List<int> _neighbors(List<double> x, int i) {
  final out = <int>[i];
  if (i - 1 >= 0) out.add(i - 1);
  if (i + 1 < x.length) out.add(i + 1);
  return out;
}

/// جمع نقاط یک سلول — برای شیت اطلاعات.
int rawPointCount(List<SeriesGeom> series) =>
    series.fold(0, (acc, s) => acc + s.x.length);

/// فاصلهٔ min مثبت بین xهای مرتب — عرض slot میله‌ها (fallback: 1).
double barSlot(List<double> x) {
  final sorted = [...x]..sort();
  var slot = double.infinity;
  for (var i = 1; i < sorted.length; i++) {
    final d = sorted[i] - sorted[i - 1];
    if (d > 1e-12) slot = math.min(slot, d);
  }
  return slot.isFinite ? slot : 1.0;
}

/// فیلتر NaN/Inf — نقاش مسیر با مقدار غیرمتناهی نمی‌کشد.
List<double> finiteOf(List<double> v) =>
    v.where((e) => e.isFinite).toList(growable: false);
