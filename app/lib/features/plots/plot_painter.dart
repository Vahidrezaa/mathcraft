import 'dart:math' as math;

import 'package:flutter/material.dart';

import '../../core/cds/cds_tokens.dart';
import '../../src/rust/api.dart' as api;
import 'plot_format.dart';
import 'plot_geometry.dart';
import 'plot_markers.dart';
import 'plot_painter_3d.dart';
import 'plot_palette.dart';
import 'plot_text.dart';

/// رنگ‌های نقاش — روشن: مقادیر پیش‌فرض متلب (پس‌زمینهٔ سفید، محور
/// `#262626`، شبکه با آلفای ۰٫۱۵)؛ تیره: همان چیدمان با رنگ روشن روی
/// سطح تیرهٔ CDS.
class PlotTheme {
  PlotTheme._({
    required this.bg,
    required this.axes,
    required this.grid,
    required this.gridMinor,
    required this.title,
    required this.text,
    required this.textSecondary,
    required this.chipBg,
    required this.accent,
    required this.hairline,
  });

  factory PlotTheme.of(Brightness brightness) {
    final dark = brightness == Brightness.dark;
    final axes =
        dark ? const Color(0xFFD9D9D9) : MatlabColors.axes;
    return PlotTheme._(
      bg: dark ? CdsColors.darkBgSurface : MatlabColors.background,
      axes: axes,
      grid: axes.withOpacity(MatlabColors.gridAlpha),
      gridMinor: axes.withOpacity(0.10),
      title: dark ? CdsColors.darkTextPrimary : MatlabColors.title,
      text: dark ? CdsColors.darkTextPrimary : MatlabColors.axes,
      textSecondary:
          dark ? CdsColors.darkTextSecondary : const Color(0xFF595959),
      chipBg: dark ? CdsColors.darkBgElevated : const Color(0xFFFFFFFF),
      accent:
          dark ? CdsColors.darkAccentSecondary : MatlabColors.axes,
      // ۰٫۵pt — `LineWidth` پیش‌فرض محور متلب.
      hairline: 0.5 * kPtToPx,
    );
  }

  final Color bg;

  /// خط محور، تیک، برچسب، لبهٔ legend.
  final Color axes;
  final Color grid;
  final Color gridMinor;
  final Color title;
  final Color text;
  final Color textSecondary;
  final Color chipBg;
  final Color accent;
  final double hairline;

  /// فونت برچسب تیک پیش‌فرض متلب (۱۰pt).
  TextStyle tickStyle() =>
      MatlabFont.style(10 * kPtToPx, color: axes);
}

/// نقاش یک سلول — رندر مستقیم از viewport (بازطراحی 3.4.1):
/// زوم/پن یعنی پنجرهٔ داده عوض می‌شود و تیک‌ها/برچسب‌ها/مقیاس در همین
/// فریم بازسازی می‌شوند.
///
/// ترتیب لایه‌ها مثل متلب (`Layer bottom`): شبکه → داده → خطوط محور و
/// تیک‌های رو‌به‌داخل → برچسب‌ها → حاشیه‌نویسی‌ها → legend. لایه‌های
/// تعاملی (crosshair، data-tip، chip وضعیت) فقط هنگام لمس/زوم دیده می‌شوند.
class PlotPainter extends CustomPainter {
  PlotPainter({
    required this.cell,
    required this.viewport,
    required this.brightness,
    this.crosshair,
    this.dataTip,
    this.viewOverride,
  });

  final PlotCellData cell;
  final PlotViewport viewport;
  final Brightness brightness;
  final CrosshairSnap? crosshair;
  final DataTip? dataTip;

  /// چرخش تعاملی سه‌بعدی (az, el) — null = نمای قرارداد (view از DTO).
  final (double, double)? viewOverride;

  @override
  void paint(Canvas canvas, Size size) {
    final theme = PlotTheme.of(brightness);

    // پس‌زمینهٔ بوم
    canvas.drawRect(Offset.zero & size, Paint()..color = theme.bg);

    // پلار باید قبل از CellLayout.build برگردد — سلول پلار axes ندارد.
    final c = cell;
    if (c is PolarCellData) {
      paintPolar(canvas, size, c, theme);
      _paintLegend(canvas, size, null, theme);
      return;
    }
    if (c is SurfaceCellData) {
      paintSurface3D(canvas, size, c, theme, viewOverride: viewOverride);
      return;
    }
    if (c is Plot3CellData) {
      paintPlot3(canvas, size, c, theme, viewOverride: viewOverride);
      _paintLegend(canvas, size, null, theme);
      return;
    }

    final axes = c.axes!;
    final layout = CellLayout.build(c, size, viewport);
    final rect = layout.plotRect;

    if (axes.visible && axes.grid) {
      _paintGrid(canvas, layout, axes, theme);
    }

    // داده — clip به جعبهٔ محور (خارج دید = بریده می‌شود)
    canvas.save();
    canvas.clipRect(rect);
    switch (c) {
      case LineCellData(:final series):
        for (final s in series) {
          _paintSeries(canvas, layout, s);
        }
      case BarCellData(
          :final series,
          :final width,
          :final horizontal,
          :final stacked,
        ):
        _paintBars(canvas, layout, series, width, horizontal, stacked);
      case HistCellData(:final binEdges, :final counts, :final color):
        _paintHistogram(canvas, layout, binEdges, counts, color);
      case AreaCellData(:final series, :final baseline):
        for (final s in series) {
          _paintArea(canvas, layout, s, baseline);
        }
      case FillCellData(:final polys):
        for (final p in polys) {
          _paintFill(canvas, layout, p);
        }
      case ErrorCellData(:final series):
        for (final s in series) {
          _paintErrorSeries(canvas, layout, s);
        }
      case ContourCellData():
        paintContour(canvas, layout, c);
      default:
        break;
    }
    canvas.restore();

    if (axes.visible) {
      _paintAxes(canvas, layout, axes, theme);
      _paintLabels(canvas, layout, axes, theme);
    }

    if (c is ContourCellData && c.colorbar) {
      paintColorbar(canvas, rect, c.colormap, c.caxis ?? zRangeOf(c.z), theme);
    }

    // لایه‌های تعاملی — بیرون از clip، فقط هنگام تعامل/زوم
    if (axes.visible) {
      if (dataTip != null) {
        _paintDataTip(canvas, layout, dataTip!, theme);
      }
      if (crosshair != null) {
        _paintCrosshair(canvas, layout, crosshair!, theme);
      }
      if (!layout.atHome) {
        _paintStatusChip(canvas, layout, theme);
      }
    }

    _paintLegend(canvas, size, layout, theme);
  }

  // ---------- شبکه و محورها (سبک متلب) ----------

  /// شبکهٔ خط‌صاف روی تیک‌های اصلی (آلفای ۰٫۱۵) و فرعی‌ها (نقطه‌چین).
  void _paintGrid(
      Canvas canvas, CellLayout layout, AxesData axes, PlotTheme theme) {
    final rect = layout.plotRect;
    final major = Paint()
      ..color = theme.grid
      ..strokeWidth = theme.hairline;
    for (final gx in layout.xGridXs) {
      if (gx > rect.left + 0.5 && gx < rect.right - 0.5) {
        canvas.drawLine(Offset(gx, rect.top), Offset(gx, rect.bottom), major);
      }
    }
    for (final gy in layout.yGridYs) {
      if (gy > rect.top + 0.5 && gy < rect.bottom - 0.5) {
        canvas.drawLine(Offset(rect.left, gy), Offset(rect.right, gy), major);
      }
    }
    if (!axes.gridMinor) return;
    final minor = Paint()
      ..color = theme.gridMinor
      ..strokeWidth = theme.hairline;
    for (final gx in layout.xMinorXs) {
      if (gx > rect.left + 0.5 && gx < rect.right - 0.5) {
        drawDashedPath(
          canvas,
          Path()
            ..moveTo(gx, rect.top)
            ..lineTo(gx, rect.bottom),
          const [1.5, 2.5],
          minor,
        );
      }
    }
    for (final gy in layout.yMinorYs) {
      if (gy > rect.top + 0.5 && gy < rect.bottom - 0.5) {
        drawDashedPath(
          canvas,
          Path()
            ..moveTo(rect.left, gy)
            ..lineTo(rect.right, gy),
          const [1.5, 2.5],
          minor,
        );
      }
    }
  }

  /// خطوط محور (چپ/پایین؛ با `box on` همهٔ چهار ضلع) + تیک‌های
  /// رو‌به‌داخل (فرعی = نصف طول اصلی).
  void _paintAxes(
      Canvas canvas, CellLayout layout, AxesData axes, PlotTheme theme) {
    final rect = layout.plotRect;
    final paint = Paint()
      ..color = theme.axes
      ..strokeWidth = math.max(axes.axesLineWidth * kPtToPx, 0.5)
      ..strokeCap = StrokeCap.butt;
    canvas.drawLine(rect.bottomLeft, rect.bottomRight, paint);
    canvas.drawLine(rect.bottomLeft, rect.topLeft, paint);
    if (axes.boxOn) {
      canvas.drawLine(rect.topLeft, rect.topRight, paint);
      canvas.drawLine(rect.bottomRight, rect.topRight, paint);
    }
    final tl = layout.tickLength;
    void tick(Offset a, Offset b) => canvas.drawLine(a, b, paint);
    for (final x in layout.xMajorXs) {
      if (x < rect.left - 0.5 || x > rect.right + 0.5) continue;
      tick(Offset(x, rect.bottom), Offset(x, rect.bottom - tl));
      if (axes.boxOn) tick(Offset(x, rect.top), Offset(x, rect.top + tl));
    }
    for (final y in layout.yMajorYs) {
      if (y < rect.top - 0.5 || y > rect.bottom + 0.5) continue;
      tick(Offset(rect.left, y), Offset(rect.left + tl, y));
      if (axes.boxOn) tick(Offset(rect.right, y), Offset(rect.right - tl, y));
    }
    for (final x in layout.xMinorXs) {
      if (x < rect.left - 0.5 || x > rect.right + 0.5) continue;
      tick(Offset(x, rect.bottom), Offset(x, rect.bottom - tl / 2));
      if (axes.boxOn) tick(Offset(x, rect.top), Offset(x, rect.top + tl / 2));
    }
    for (final y in layout.yMinorYs) {
      if (y < rect.top - 0.5 || y > rect.bottom + 0.5) continue;
      tick(Offset(rect.left, y), Offset(rect.left + tl / 2, y));
      if (axes.boxOn) tick(Offset(rect.right, y), Offset(rect.right - tl / 2, y));
    }
  }

  /// برچسب تیک‌ها، توان‌های `×10^k`، عنوان، برچسب محورها و `text`ها.
  void _paintLabels(
      Canvas canvas, CellLayout layout, AxesData axes, PlotTheme theme) {
    final rect = layout.plotRect;
    final style = MatlabFont.style(
      axes.fontSize * kPtToPx,
      color: theme.axes,
      family: axes.fontName,
    );
    for (final (t, sx) in layout.xTickXs) {
      TexText(t.label!, style).paint(
        canvas,
        Offset(sx, rect.bottom + CellLayout.tickLabelGap),
        hAlign: TextAlign.center,
        vAlign: VTextAlign.top,
      );
    }
    for (final (t, sy) in layout.yTickYs) {
      TexText(t.label!, style).paint(
        canvas,
        Offset(rect.left - CellLayout.tickLabelGap, sy),
        hAlign: TextAlign.right,
        vAlign: VTextAlign.middle,
      );
    }
    // توان محور x: ادامهٔ ردیف برچسب‌های پایین، بعد از آخرین برچسب.
    if (layout.xExponent case final k?) {
      final hasLast = layout.xTickXs.isNotEmpty;
      final lastX = hasLast ? layout.xTickXs.last.$2 : rect.right;
      final lastW =
          hasLast ? TexText(layout.xTickXs.last.$1.label!, style).width : 0.0;
      TexText(exponentLabel(k), style).paint(
        canvas,
        Offset(lastX + lastW / 2 + 6, rect.bottom + CellLayout.tickLabelGap),
        hAlign: TextAlign.left,
        vAlign: VTextAlign.top,
      );
    }
    // توان محور y: بالای بلندترین برچسب، هم‌تراز با لبهٔ راست برچسب‌ها.
    if (layout.yExponent case final k?) {
      TexText(exponentLabel(k), style).paint(
        canvas,
        Offset(rect.left - CellLayout.tickLabelGap, rect.top - 2),
        hAlign: TextAlign.right,
        vAlign: VTextAlign.bottom,
      );
    }
    if (axes.title case final title?) {
      TexText(title, axes.titleTextStyle().copyWith(color: theme.title)).paint(
        canvas,
        Offset(rect.center.dx, rect.top - 4),
        hAlign: TextAlign.center,
        vAlign: VTextAlign.bottom,
      );
    }
    final tickH = layout.xTickXs.isEmpty && layout.yTickYs.isEmpty
        ? 0.0
        : TexText('0', style).height;
    if (axes.xlabel case final label?) {
      TexText(
        label,
        axes.labelTextStyle(x: true).copyWith(color: theme.axes),
      ).paint(
        canvas,
        Offset(
          rect.center.dx,
          rect.bottom + (layout.xTickXs.isEmpty ? 6 : tickH + 10),
        ),
        hAlign: TextAlign.center,
        vAlign: VTextAlign.top,
      );
    }
    if (axes.ylabel case final label?) {
      final t = TexText(
        label,
        axes.labelTextStyle(x: false).copyWith(color: theme.axes),
      );
      t.paintRotated(canvas, Offset(2 + t.height / 2, rect.center.dy));
    }
    for (final a in axes.texts) {
      final s = MatlabFont.style(
        (a.fontSize ?? axes.fontSize) * kPtToPx,
        color: a.color ?? theme.axes,
        family: axes.fontName,
      );
      TexText(a.text, s).paint(
        canvas,
        layout.dataToScreen(a.x, a.y),
        hAlign: switch (a.hAlign) {
          GeomHAlign.left => TextAlign.left,
          GeomHAlign.center => TextAlign.center,
          GeomHAlign.right => TextAlign.right,
        },
        vAlign: switch (a.vAlign) {
          GeomVAlign.top => VTextAlign.top,
          GeomVAlign.middle => VTextAlign.middle,
          GeomVAlign.bottom => VTextAlign.bottom,
        },
      );
    }
  }

  // ---------- سری‌ها ----------

  void _paintSeries(Canvas canvas, CellLayout layout, SeriesGeom s) {
    final pattern = s.dash;
    if (pattern == null || pattern.isNotEmpty) {
      final path = _seriesPath(layout, s);
      final paint = Paint()
        ..color = s.color
        ..style = PaintingStyle.stroke
        ..strokeWidth = s.widthPx
        ..strokeCap = StrokeCap.butt
        ..strokeJoin = StrokeJoin.round;
      if (pattern == null) {
        canvas.drawPath(path, paint);
      } else {
        drawDashedPath(canvas, path, pattern, paint);
      }
    }
    if (s.marker != null) {
      paintSeriesMarkers(canvas, _seriesPoints(layout, s), s);
    }
  }

  /// نقاط متناهی سری در فضای صفحه (مارکرها).
  Iterable<Offset> _seriesPoints(CellLayout layout, SeriesGeom s) sync* {
    for (var i = 0; i < s.x.length; i++) {
      final x = s.x[i];
      final y = s.y[i];
      if (!x.isFinite || !y.isFinite) continue;
      yield layout.dataToScreen(x, y);
    }
  }

  /// مسیر سری در فضای صفحه — NaN/Inf = گپ در خط (رفتار متلب).
  Path _seriesPath(CellLayout layout, SeriesGeom s) {
    final path = Path();
    var penDown = false;
    for (var i = 0; i < s.x.length; i++) {
      final x = s.x[i];
      final y = s.y[i];
      if (!x.isFinite || !y.isFinite) {
        penDown = false;
        continue;
      }
      final p = layout.dataToScreen(x, y);
      if (!penDown) {
        path.moveTo(p.dx, p.dy);
        penDown = true;
      } else {
        path.lineTo(p.dx, p.dy);
      }
    }
    return path;
  }

  // ---------- میله‌ها و هیستوگرام (patch پر + لبهٔ نازک) ----------

  void _paintBars(
    Canvas canvas,
    CellLayout layout,
    List<SeriesGeom> series,
    double width,
    bool horizontal,
    bool stacked,
  ) {
    if (series.isEmpty) return;
    final slot = barSlot(series.first.x);
    final n = series.length;
    final groupWidth = slot * width.clamp(0.05, 1.0);
    final edge = Paint()
      ..color = PlotTheme.of(brightness).axes
      ..style = PaintingStyle.stroke
      ..strokeWidth = PlotTheme.of(brightness).hairline;
    for (var i = 0; i < n; i++) {
      final s = series[i];
      final cumulative = List<double>.filled(s.x.length, 0);
      for (var k = 0; k < s.x.length; k++) {
        final x = s.x[k];
        final y = s.y[k];
        if (!x.isFinite || !y.isFinite) continue;
        final barWidth = stacked ? groupWidth : groupWidth / n;
        final bandStart = stacked
            ? x - groupWidth / 2
            : x - groupWidth / 2 + i * barWidth;
        final (vLo, vHi) = stacked
            ? (cumulative[k], cumulative[k] + y)
            : (math.min(0.0, y), math.max(0.0, y));
        if (stacked) cumulative[k] = vHi;

        final Rect rect;
        if (horizontal) {
          final a = layout.dataToScreen(vLo, bandStart);
          final b = layout.dataToScreen(vHi, bandStart + barWidth);
          rect = Rect.fromPoints(
            Offset(math.min(a.dx, b.dx), math.min(a.dy, b.dy)),
            Offset(math.max(a.dx, b.dx), math.max(a.dy, b.dy)),
          );
        } else {
          final a = layout.dataToScreen(bandStart, vLo);
          final b = layout.dataToScreen(bandStart + barWidth, vHi);
          rect = Rect.fromPoints(
            Offset(math.min(a.dx, b.dx), math.min(a.dy, b.dy)),
            Offset(math.max(a.dx, b.dx), math.max(a.dy, b.dy)),
          );
        }
        canvas.drawRect(rect, Paint()..color = s.color);
        canvas.drawRect(rect, edge);
      }
    }
  }

  void _paintHistogram(
    Canvas canvas,
    CellLayout layout,
    List<double> edges,
    List<double> counts,
    Color color,
  ) {
    final theme = PlotTheme.of(brightness);
    final edge = Paint()
      ..color = theme.axes
      ..style = PaintingStyle.stroke
      ..strokeWidth = theme.hairline;
    for (var i = 0; i + 1 < edges.length && i < counts.length; i++) {
      final x0 = edges[i];
      final x1 = edges[i + 1];
      final c = counts[i];
      if (!x0.isFinite || !x1.isFinite || !c.isFinite) continue;
      final a = layout.dataToScreen(x0, 0);
      final b = layout.dataToScreen(x1, c);
      final rect = Rect.fromPoints(
        Offset(a.dx, math.min(a.dy, b.dy)),
        Offset(b.dx, math.max(a.dy, b.dy)),
      );
      canvas.drawRect(rect, Paint()..color = color);
      canvas.drawRect(rect, edge);
    }
  }

  void _paintArea(
    Canvas canvas,
    CellLayout layout,
    SeriesGeom s,
    double baseline,
  ) {
    final line = _seriesPath(layout, s);
    final n = s.x.length;
    if (n > 0) {
      final lastX = s.x[n - 1];
      final firstX = s.x[0];
      if (lastX.isFinite && firstX.isFinite) {
        final fillPath = Path.from(line)
          ..lineTo(
            layout.dataToScreen(lastX, baseline).dx,
            layout.dataToScreen(lastX, baseline).dy,
          )
          ..lineTo(
            layout.dataToScreen(firstX, baseline).dx,
            layout.dataToScreen(firstX, baseline).dy,
          )
          ..close();
        canvas.drawPath(
          fillPath,
          Paint()..color = s.color.withOpacity(0.35),
        );
      }
    }
    canvas.drawPath(
      line,
      Paint()
        ..color = s.color
        ..style = PaintingStyle.stroke
        ..strokeWidth = s.widthPx
        ..strokeCap = StrokeCap.butt,
    );
  }

  void _paintFill(Canvas canvas, CellLayout layout, SeriesGeom poly) {
    final theme = PlotTheme.of(brightness);
    final path = Path();
    var first = true;
    for (var i = 0; i < poly.x.length; i++) {
      final x = poly.x[i];
      final y = poly.y[i];
      if (!x.isFinite || !y.isFinite) continue;
      final p = layout.dataToScreen(x, y);
      if (first) {
        path.moveTo(p.dx, p.dy);
        first = false;
      } else {
        path.lineTo(p.dx, p.dy);
      }
    }
    if (!first) {
      path.close();
      canvas.drawPath(path, Paint()..color = poly.color.withOpacity(0.55));
      canvas.drawPath(
        path,
        Paint()
          ..color = theme.axes
          ..style = PaintingStyle.stroke
          ..strokeWidth = theme.hairline,
      );
    }
  }

  void _paintErrorSeries(Canvas canvas, CellLayout layout, SeriesWithBand s) {
    _paintSeries(canvas, layout, s.base);
    final cap = s.base.markerPx / 2 + 1;
    final b = s.base;
    final paint = Paint()
      ..color = b.color
      ..strokeWidth = b.widthPx;
    for (var i = 0; i < b.x.length; i++) {
      if (!b.x[i].isFinite || !b.y[i].isFinite) continue;
      if (s.yNeg != null && i < s.yNeg!.length) {
        final yTop = b.y[i] + (i < (s.yPos?.length ?? 0) ? s.yPos![i] : 0.0);
        final top = layout.dataToScreen(b.x[i], yTop);
        final bot = layout.dataToScreen(b.x[i], b.y[i] - s.yNeg![i]);
        canvas.drawLine(top, bot, paint);
        canvas.drawLine(
            Offset(top.dx - cap, top.dy), Offset(top.dx + cap, top.dy), paint);
        canvas.drawLine(
            Offset(bot.dx - cap, bot.dy), Offset(bot.dx + cap, bot.dy), paint);
      }
      if (s.xNeg != null && i < s.xNeg!.length) {
        final xRight = b.x[i] + (i < (s.xPos?.length ?? 0) ? s.xPos![i] : 0.0);
        final left = layout.dataToScreen(b.x[i] - s.xNeg![i], b.y[i]);
        final right = layout.dataToScreen(xRight, b.y[i]);
        canvas.drawLine(left, right, paint);
        canvas.drawLine(Offset(left.dx, left.dy - cap),
            Offset(left.dx, left.dy + cap), paint);
        canvas.drawLine(Offset(right.dx, right.dy - cap),
            Offset(right.dx, right.dy + cap), paint);
      }
    }
  }

  // ---------- لایه‌های تعاملی (بازطراحی 3.4.1) ----------

  /// crosshair + chip عددی + تگ مقدار روی هر دو محور (خوانش مقیاس).
  void _paintCrosshair(
    Canvas canvas,
    CellLayout layout,
    CrosshairSnap snap,
    PlotTheme theme,
  ) {
    final p = layout.dataToScreen(snap.x, snap.y);
    final rect = layout.plotRect;
    final line = Paint()
      ..color = theme.accent.withOpacity(0.6)
      ..strokeWidth = 1;
    canvas.drawLine(Offset(p.dx, rect.top), Offset(p.dx, rect.bottom), line);
    canvas.drawLine(Offset(rect.left, p.dy), Offset(rect.right, p.dy), line);
    canvas.drawCircle(
      p,
      5,
      Paint()
        ..color = snap.color
        ..style = PaintingStyle.stroke
        ..strokeWidth = 2,
    );
    final chipStyle = MatlabFont.style(11, color: theme.text);
    _paintChip(
      canvas,
      text: '(${formatG4(snap.x)}, ${formatG4(snap.y)})',
      anchor: p + const Offset(10, -10),
      align: _ChipAlign.topLeft,
      rect: rect,
      style: chipStyle,
      bg: theme.chipBg.withOpacity(0.95),
    );
    _paintChip(
      canvas,
      text: formatG4(snap.x),
      anchor: Offset(p.dx, rect.bottom + 6),
      align: _ChipAlign.abovePoint,
      rect: rect,
      style: chipStyle.copyWith(color: theme.accent),
      bg: theme.chipBg.withOpacity(0.95),
      border: theme.accent,
    );
    _paintChip(
      canvas,
      text: formatG4(snap.y),
      anchor: Offset(rect.left - 8, p.dy),
      align: _ChipAlign.leftOfPoint,
      rect: rect,
      style: chipStyle.copyWith(color: theme.accent),
      bg: theme.chipBg.withOpacity(0.95),
      border: theme.accent,
    );
  }

  /// data-tip پایدار — حلقهٔ سری‌رنگ + جعبهٔ مقدار با نام سری.
  void _paintDataTip(
    Canvas canvas,
    CellLayout layout,
    DataTip tip,
    PlotTheme theme,
  ) {
    final p = layout.dataToScreen(tip.x, tip.y);
    final rect = layout.plotRect;
    canvas.drawCircle(
      p,
      6,
      Paint()
        ..color = tip.color
        ..style = PaintingStyle.stroke
        ..strokeWidth = 2,
    );
    canvas.drawCircle(p, 2.5, Paint()..color = tip.color);
    final seriesName = _seriesLabel(tip.seriesIndex);
    final value = TexText(
      '(${formatG4(tip.x)}, ${formatG4(tip.y)})',
      MatlabFont.style(11, color: theme.text),
    );
    final name = seriesName == null
        ? null
        : TexText(seriesName, MatlabFont.style(11, color: theme.textSecondary));
    const padH = 8.0;
    const padV = 5.0;
    final w = math.max(value.width, name?.width ?? 0) + padH * 2;
    final h = value.height + (name == null ? 0 : name.height + 2) + padV * 2;
    // خط راهنما از نقطه به جعبه (بالا-راست، fallback پایین-راست)
    var topLeft = p + const Offset(14, -14) - Offset(0, h);
    if (topLeft.dy < rect.top + 2) {
      topLeft = p + const Offset(14, 14);
    }
    topLeft = Offset(
      topLeft.dx.clamp(rect.left + 2, math.max(rect.left + 2, rect.right - w - 2)),
      topLeft.dy.clamp(rect.top + 2, math.max(rect.top + 2, rect.bottom - h - 2)),
    );
    final leader = Paint()
      ..color = tip.color.withOpacity(0.7)
      ..strokeWidth = 1;
    canvas.drawLine(p, topLeft + Offset(w / 2, h / 2), leader);
    final box = Rect.fromLTWH(topLeft.dx, topLeft.dy, w, h);
    canvas.drawRect(box, Paint()..color = theme.chipBg.withOpacity(0.96));
    canvas.drawRect(
      box,
      Paint()
        ..color = tip.color
        ..style = PaintingStyle.stroke
        ..strokeWidth = 1,
    );
    var cy = topLeft.dy + padV;
    name?.paint(canvas, Offset(topLeft.dx + padH, cy), vAlign: VTextAlign.top);
    if (name != null) cy += name.height + 2;
    value.paint(canvas, Offset(topLeft.dx + padH, cy), vAlign: VTextAlign.top);
  }

  String? _seriesLabel(int seriesIndex) {
    final legend = cell.legend;
    if (legend == null || seriesIndex >= legend.entries.length) return null;
    return legend.entries[seriesIndex];
  }

  /// chip «x ∈ [a, b] · y ∈ [c, d]» — فقط در دید زوم/پن‌شده (در نمای
  /// خانهٔ متلب‌مانند چیزی روی نمودار نمی‌نشیند).
  void _paintStatusChip(Canvas canvas, CellLayout layout, PlotTheme theme) {
    final vp = layout.viewport;
    final rect = layout.plotRect;
    final text = TexText(
      'x: [${formatG4(vp.xMin)}, ${formatG4(vp.xMax)}]  y: [${formatG4(vp.yMin)}, ${formatG4(vp.yMax)}]',
      MatlabFont.style(10, color: theme.textSecondary),
    );
    const padH = 8.0;
    const padV = 4.0;
    final w = text.width + padH * 2;
    final h = text.height + padV * 2;
    final topLeft = Offset(rect.right - w - 6, rect.bottom - h - 6);
    final box = Rect.fromLTWH(topLeft.dx, topLeft.dy, w, h);
    canvas.drawRect(box, Paint()..color = theme.chipBg.withOpacity(0.8));
    text.paint(
      canvas,
      Offset(topLeft.dx + padH, topLeft.dy + padV),
      vAlign: VTextAlign.top,
    );
  }

  // ---------- legend (جعبهٔ سفید با لبهٔ نازک — سبک متلب) ----------

  void _paintLegend(
      Canvas canvas, Size size, CellLayout? layout, PlotTheme theme) {
    final legend = cell.legend;
    if (legend == null || legend.entries.isEmpty) return;
    // نشانک هر ورودی: خط/مارکر سری یا patch میله/هیستوگرام
    final lines = <SeriesGeom>[];
    final patches = <Color>[];
    switch (cell) {
      case LineCellData(:final series):
        lines.addAll(series);
      case AreaCellData(:final series):
        lines.addAll(series);
      case PolarCellData(:final series):
        lines.addAll(series);
      case ErrorCellData(:final series):
        lines.addAll(series.map((s) => s.base));
      case BarCellData(:final series):
        patches.addAll(series.map((s) => s.color));
      case HistCellData(:final color):
        patches.add(color);
      case FillCellData(:final polys):
        patches.addAll(polys.map((s) => s.color));
      case Plot3CellData(:final series):
        for (final s in series) {
          lines.add(SeriesGeom(
            id: 0,
            x: const [],
            y: const [],
            color: s.color,
            width: s.width,
            dash: s.dash,
          ));
        }
      default:
        break;
    }
    var pos = legend.position;
    final double maxWidth;
    if (layout == null) {
      maxWidth = size.width - 20;
    } else if (legend.outside) {
      maxWidth = size.width - 12;
    } else {
      maxWidth = math.max(60.0, layout.plotRect.width - 10);
    }
    final lay = layoutLegend(legend, topLeft: Offset.zero, maxWidth: maxWidth);
    final box = lay.box.size;
    Rect at;
    if (layout == null) {
      final right = pos == api.LegendPosition.west ||
          pos == api.LegendPosition.northWest ||
          pos == api.LegendPosition.southWest ||
          pos == api.LegendPosition.westOutside;
      final bottom = pos == api.LegendPosition.south ||
          pos == api.LegendPosition.southEast ||
          pos == api.LegendPosition.southWest ||
          pos == api.LegendPosition.southOutside;
      at = Rect.fromLTWH(
        right ? 10 : size.width - box.width - 10,
        bottom ? size.height - box.height - 10 : 10,
        box.width,
        box.height,
      );
    } else if (legend.outside) {
      at = legendOutsideRect(size, layout.plotRect, box, pos);
    } else {
      if (pos == api.LegendPosition.best) {
        pos = _bestLegendCorner(layout, box);
      }
      at = legendInsideRect(box, layout.plotRect, pos);
      at = Rect.fromLTWH(
        at.left.clamp(2.0, math.max(2.0, size.width - box.width - 2)),
        at.top.clamp(2.0, math.max(2.0, size.height - box.height - 2)),
        box.width,
        box.height,
      );
    }
    if (legend.boxOn) {
      canvas.drawRect(at, Paint()..color = theme.chipBg);
      canvas.drawRect(
        at,
        Paint()
          ..color = theme.axes
          ..style = PaintingStyle.stroke
          ..strokeWidth = theme.hairline,
      );
    }
    final textStyle = MatlabFont.style(legend.fontPx, color: theme.axes);
    for (var i = 0; i < legend.entries.length; i++) {
      final sw = lay.swatchRects[i].shift(at.topLeft);
      final cy = sw.center.dy;
      if (i < lines.length) {
        final s = lines[i];
        final paint = Paint()
          ..color = s.color
          ..strokeWidth = s.widthPx
          ..strokeCap = StrokeCap.butt;
        final seg = Path()
          ..moveTo(sw.left + 1, cy)
          ..lineTo(sw.right - 1, cy);
        final pattern = s.dash;
        if (pattern == null) {
          canvas.drawPath(seg, paint);
        } else if (pattern.isNotEmpty) {
          drawDashedPath(canvas, seg, pattern, paint);
        }
        if (s.marker != null) {
          drawPlotMarker(
            canvas,
            s.marker!,
            sw.center,
            diameter: s.markerPx,
            edge: s.edgeColor,
            edgeWidth: s.markerEdgeWidth == null
                ? s.widthPx
                : s.markerEdgeWidth! * kPtToPx,
            face: s.markerFaceColor,
          );
        }
      } else if (i - lines.length < patches.length) {
        final patch = Rect.fromCenter(
          center: sw.center,
          width: sw.width - 2,
          height: math.min(sw.height - 4, 10.0),
        );
        canvas.drawRect(
          patch,
          Paint()..color = patches[i - lines.length],
        );
        canvas.drawRect(
          patch,
          Paint()
            ..color = theme.axes
            ..style = PaintingStyle.stroke
            ..strokeWidth = theme.hairline,
        );
      }
      TexText(legend.entries[i], textStyle).paint(
        canvas,
        lay.textAnchors[i] + at.topLeft,
        hAlign: TextAlign.left,
        vAlign: VTextAlign.middle,
      );
    }
  }

  /// `Location best`: گوشه‌ای که کمترین تعداد نقطهٔ داده را می‌پوشاند.
  api.LegendPosition _bestLegendCorner(CellLayout layout, Size box) {
    const corners = [
      api.LegendPosition.northEast,
      api.LegendPosition.northWest,
      api.LegendPosition.southEast,
      api.LegendPosition.southWest,
    ];
    var best = corners.first;
    var bestCount = 1 << 62;
    for (final c in corners) {
      final r = legendInsideRect(box, layout.plotRect, c);
      var count = 0;
      for (final s in cell.crosshairSeries) {
        for (var i = 0; i < s.x.length; i++) {
          if (!s.x[i].isFinite || !s.y[i].isFinite) continue;
          if (r.contains(layout.dataToScreen(s.x[i], s.y[i]))) count++;
        }
      }
      if (count < bestCount) {
        bestCount = count;
        best = c;
      }
    }
    return best;
  }

  // ---------- ابزار ----------

  void _paintChip(
    Canvas canvas, {
    required String text,
    required Offset anchor,
    required _ChipAlign align,
    required Rect rect,
    required TextStyle style,
    required Color bg,
    Color? border,
  }) {
    final tp = TexText(text, style);
    const padH = 8.0;
    const padV = 5.0;
    final w = tp.width + padH * 2;
    final h = tp.height + padV * 2;
    Offset topLeft;
    switch (align) {
      case _ChipAlign.topLeft:
        topLeft = anchor;
      case _ChipAlign.abovePoint:
        topLeft = Offset(anchor.dx - w / 2, anchor.dy);
      case _ChipAlign.leftOfPoint:
        topLeft = Offset(anchor.dx - w, anchor.dy - h / 2);
    }
    topLeft = Offset(
      topLeft.dx.clamp(rect.left + 2, math.max(rect.left + 2, rect.right - w - 2)),
      topLeft.dy.clamp(rect.top + 2, math.max(rect.top + 2, rect.bottom - h - 2)),
    );
    final box = Rect.fromLTWH(topLeft.dx, topLeft.dy, w, h);
    canvas.drawRect(box, Paint()..color = bg);
    if (border != null) {
      canvas.drawRect(
        box,
        Paint()
          ..color = border
          ..style = PaintingStyle.stroke
          ..strokeWidth = 1,
      );
    }
    tp.paint(
      canvas,
      Offset(topLeft.dx + padH, topLeft.dy + padV),
      vAlign: VTextAlign.top,
    );
  }

  @override
  bool shouldRepaint(covariant PlotPainter oldDelegate) =>
      oldDelegate.cell != cell ||
      oldDelegate.viewport != viewport ||
      oldDelegate.crosshair != crosshair ||
      oldDelegate.dataTip != dataTip ||
      oldDelegate.brightness != brightness ||
      oldDelegate.viewOverride != viewOverride;
}

enum _ChipAlign { topLeft, abovePoint, leftOfPoint }
