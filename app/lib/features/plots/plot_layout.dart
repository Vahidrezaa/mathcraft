import 'dart:math' as math;

import 'package:flutter/material.dart';

import '../../src/rust/api.dart' as api;
import 'plot_geometry.dart';
import 'plot_palette.dart';
import 'plot_text.dart';
import 'plot_ticks.dart';

// ---------------------------------------------------------------------------
// چیدمان محور دوبعدی به سبک متلب (تسک ۵۹) — خالص و تست‌پذیر (بدون canvas)
// ---------------------------------------------------------------------------
// تیک‌ها: دستی → فهرست موتور (فیلتر به دید)؛ خودکار در نمای خانه →
// تیک/فرعی/توان موتور (اوراکل Octave)؛ خودکار در دید زوم‌شده → پورت Dart
// الگوریتم متلب (`plot_ticks.dart`).
// حاشیه‌ها: از اندازهٔ واقعی متن‌ها (تیک‌ها، عنوان، برچسب‌ها، توان،
// legend بیرونی، colorbar) ساخته می‌شوند — در هر اندازهٔ بوم هیچ برچسبی
// بریده نمی‌شود.

/// `×10^{k}` — برچسب توان محور (بالانویس با زیرمجموعهٔ TeX).
String exponentLabel(int k) => '×10^{$k}';

/// یک محور حل‌شده: تیک‌های اصلی (با برچسب)، فرعی‌ها، توان برچسب.
class _AxisTicks {
  const _AxisTicks({
    required this.major,
    required this.minor,
    this.exponent,
  });

  final List<api.Tick> major;
  final List<double> minor;
  final int? exponent;
}

/// چیدمان یک سلول ۲بعدی.
class CellLayout {
  CellLayout({
    required this.plotRect,
    required this.xTickXs,
    required this.yTickYs,
    required this.xGridXs,
    required this.yGridYs,
    required this.viewport,
    this.xMajorXs = const [],
    this.yMajorYs = const [],
    this.xMinorXs = const [],
    this.yMinorYs = const [],
    this.xExponent,
    this.yExponent,
    this.atHome = true,
    this.tickLength = 4,
  });

  /// ناحیهٔ جعبهٔ محور (داخل حاشیهٔ برچسب‌ها).
  final Rect plotRect;

  /// تیک‌های برچسب‌دار + موقعیت صفحه.
  final List<(api.Tick, double)> xTickXs;
  final List<(api.Tick, double)> yTickYs;

  /// تیک‌های اصلی (همه — با/بدون برچسب) در مختصات صفحه — برای شبکه.
  final List<double> xGridXs;
  final List<double> yGridYs;

  /// تیک‌های اصلی در مختصات صفحه (علامت‌های تیک).
  final List<double> xMajorXs;
  final List<double> yMajorYs;

  /// تیک‌های فرعی در مختصات صفحه.
  final List<double> xMinorXs;
  final List<double> yMinorYs;

  /// دید مؤثر (با `axis equal` بازشده) — مبنای mapping و ژست‌ها.
  final PlotViewport viewport;

  /// توان برچسب‌های هر محور (`×10^k`) — null = بدون توان.
  final int? xExponent;
  final int? yExponent;

  /// دید جاری = نمای خانه؟ (chip وضعیت فقط در زوم/پن).
  final bool atHome;

  /// طول تیک اصلی (px) — `TickLength [0.01 0.025]` متلب (فرعی = نصف).
  final double tickLength;

  double _xToScreen(double x) => linearMap(
      x, viewport.xMin, viewport.xMax, plotRect.left, plotRect.right);

  double _yToScreen(double y) => linearMap(
      y, viewport.yMin, viewport.yMax, plotRect.bottom, plotRect.top);

  Offset dataToScreen(double x, double y) =>
      Offset(_xToScreen(x), _yToScreen(y));

  /// وارون مپینگ — مختصات داده برای crosshair/ژست‌ها.
  (double, double) screenToData(Offset p) => (
        linearMap(p.dx, plotRect.left, plotRect.right, viewport.xMin,
            viewport.xMax),
        linearMap(p.dy, plotRect.bottom, plotRect.top, viewport.yMin,
            viewport.yMax),
      );

  /// عرض ناحیهٔ colorbar در سمت راست جعبهٔ محور (۰ = بدون colorbar).
  static const double colorbarWidth = 58;

  /// layout کامل از مدل سلول + viewport جاری.
  factory CellLayout.build(
      PlotCellData cell, Size size, PlotViewport viewport) {
    final axes = cell.axes!;
    if (!axes.visible) {
      // axis off — فقط داده، بدون تزئینات (حاشیهٔ حداقلی)
      return CellLayout(
        plotRect: Rect.fromLTWH(2, 2, size.width - 4, size.height - 4),
        xTickXs: const [],
        yTickYs: const [],
        xGridXs: const [],
        yGridYs: const [],
        viewport: viewport,
        atHome: false,
      );
    }
    final atHome = viewport == PlotViewport.home(axes);
    final legend = cell.legend;
    final hasLegend = legend != null && legend.entries.isNotEmpty;
    final hasColorbar = cell is ContourCellData && cell.colorbar;

    _AxisTicks solve(
      List<api.Tick> engine,
      bool auto,
      bool log,
      double lo,
      double hi,
      int? engineExp,
      List<double> engineMinor,
      bool engineUsable,
    ) {
      if (!auto) {
        // تیک دستی: در هر دید همان فهرست موتور، فیلتر به دید (متلب هم
        // تیک دستی را با زوم بازتولید نمی‌کند).
        return _AxisTicks(
          major: [
            for (final t in engine)
              if (t.position >= lo && t.position <= hi) t,
          ],
          minor: [
            for (final m in engineMinor)
              if (m >= lo && m <= hi) m,
          ],
        );
      }
      if (engineUsable && engine.isNotEmpty) {
        // نمای خانه: دقیقاً خروجی موتور (اوراکل Octave).
        return _AxisTicks(
          major: engine,
          minor: engineMinor,
          exponent: engineExp,
        );
      }
      final scale = scaleForLimits((lo, hi), log: log);
      return _AxisTicks(
        major: scale.major,
        minor: scale.minor,
        exponent: scale.exponent,
      );
    }

    var eff = viewport.isValid ? viewport : PlotViewport.home(axes);
    var xt = const _AxisTicks(major: [], minor: []);
    var yt = const _AxisTicks(major: [], minor: []);
    var rect = Rect.zero;
    // چند گذر: حاشیه → rect → دیدِ `axis equal` → تیک‌های دید بازشده.
    for (var pass = 0; pass < 4; pass++) {
      final homeView = atHome && eff == viewport;
      xt = solve(
        axes.xTicks,
        axes.xTicksAuto,
        axes.logX,
        eff.xMin,
        eff.xMax,
        axes.xExponent,
        axes.xMinorTicks,
        homeView,
      );
      yt = solve(
        axes.yTicks,
        axes.yTicksAuto,
        axes.logY,
        eff.yMin,
        eff.yMax,
        axes.yExponent,
        axes.yMinorTicks,
        homeView,
      );
      rect = _rectFor(size, axes, xt, yt, hasLegend ? legend : null,
          hasColorbar: hasColorbar);
      if (axes.equalAspect && viewport.isValid) {
        final next = _equalized(viewport, rect.size);
        if (next == eff) break;
        eff = next;
      } else {
        break;
      }
    }

    final tickLen =
        MatlabColors.tickLength * math.max(rect.width, rect.height);

    List<(api.Tick, double)> labeled(
            List<api.Tick> ticks, double Function(double) map) =>
        [
          for (final t in ticks)
            if (t.label != null) (t, map(t.position)),
        ];
    double mx(double v) => linearMap(v, eff.xMin, eff.xMax, rect.left, rect.right);
    double my(double v) => linearMap(v, eff.yMin, eff.yMax, rect.bottom, rect.top);
    return CellLayout(
      plotRect: rect,
      xTickXs: List.unmodifiable(labeled(xt.major, mx)),
      yTickYs: List.unmodifiable(labeled(yt.major, my)),
      xGridXs: List.unmodifiable([for (final t in xt.major) mx(t.position)]),
      yGridYs: List.unmodifiable([for (final t in yt.major) my(t.position)]),
      xMajorXs: List.unmodifiable([for (final t in xt.major) mx(t.position)]),
      yMajorYs: List.unmodifiable([for (final t in yt.major) my(t.position)]),
      xMinorXs: List.unmodifiable([for (final m in xt.minor) mx(m)]),
      yMinorYs: List.unmodifiable([for (final m in yt.minor) my(m)]),
      viewport: eff,
      xExponent: xt.exponent,
      yExponent: yt.exponent,
      atHome: atHome,
      tickLength: tickLen,
    );
  }

  /// `axis equal` (DataAspectRatio [1 1 1]): واحد داده در x و y هم‌طول
  /// می‌شود — محوری که px/unit بزرگ‌تری دارد حول مرکز خود باز می‌شود
  /// (جعبهٔ رسم ثابت می‌ماند، مثل متلب).
  static PlotViewport _equalized(PlotViewport vp, Size box) {
    if (box.width <= 0 || box.height <= 0 || !vp.isValid) return vp;
    final pxPerX = box.width / vp.xSpan;
    final pxPerY = box.height / vp.ySpan;
    if (pxPerX > pxPerY) {
      final span = box.width / pxPerY;
      return PlotViewport(
        xMin: vp.xCenter - span / 2,
        xMax: vp.xCenter + span / 2,
        yMin: vp.yMin,
        yMax: vp.yMax,
      );
    }
    final span = box.height / pxPerX;
    return PlotViewport(
      xMin: vp.xMin,
      xMax: vp.xMax,
      yMin: vp.yCenter - span / 2,
      yMax: vp.yCenter + span / 2,
    );
  }

  /// فاصلهٔ خط محور تا لبهٔ برچسب تیک (px).
  static const double tickLabelGap = 8;

  /// جعبهٔ محور از حاشیه‌های محتوامحور (اندازهٔ واقعی متن‌ها).
  static Rect _rectFor(
    Size size,
    AxesData axes,
    _AxisTicks xt,
    _AxisTicks yt,
    LegendData? legend, {
    required bool hasColorbar,
  }) {
    final tick = axes.tickStyle();
    final yLabels = [for (final t in yt.major) if (t.label != null) t.label!];
    final xLabels = [for (final t in xt.major) if (t.label != null) t.label!];
    double maxW(List<String> labels) => labels.isEmpty
        ? 0.0
        : labels.map((l) => TexText(l, tick).width).reduce(math.max);
    final tickH = yLabels.isEmpty && xLabels.isEmpty ? 0.0 : TexText('0', tick).height;

    // برچسب محور y چرخیده است: پهنای متنش فضای عمودی و بلندی‌اش فضای
    // افقی می‌گیرد.
    final ylabelW = axes.ylabel == null
        ? 0.0
        : TexText(axes.ylabel!, axes.labelTextStyle(x: false)).height;
    final xlabelH = axes.xlabel == null
        ? 0.0
        : TexText(axes.xlabel!, axes.labelTextStyle(x: true)).height;
    final titleH = axes.title == null
        ? 0.0
        : TexText(axes.title!, axes.titleTextStyle()).height;
    final xExpW = xt.exponent == null
        ? 0.0
        : TexText(exponentLabel(xt.exponent!), tick).width;
    final yExpW = yt.exponent == null
        ? 0.0
        : TexText(exponentLabel(yt.exponent!), tick).width;

    var left = 2.0 + (axes.ylabel == null ? 0.0 : ylabelW + 8);
    if (yLabels.isNotEmpty) {
      left += math.max(maxW(yLabels), yExpW) + tickLabelGap;
    }
    var right = math.max(
        10.0,
        (xLabels.isEmpty ? 0.0 : TexText(xLabels.last, tick).width / 2) +
            4 +
            xExpW);
    var top = 2.0 + (titleH > 0 ? titleH + 6 : 0.0);
    // توانِ محور y بالای بلندترین برچسب تیک می‌نشیند.
    if (yt.exponent != null) top += tickH + 2;
    var bottom = 2.0 +
        (xLabels.isEmpty ? 0.0 : tickH + tickLabelGap) +
        (axes.xlabel == null ? 0.0 : xlabelH + 6);
    if (hasColorbar) right += colorbarWidth;

    // legend بیرونی: فضایش از همان طرف رزرو می‌شود.
    if (legend != null && legend.outside) {
      final ls = legendBoxSize(legend);
      switch (legend.position) {
        case api.LegendPosition.northOutside:
          top += ls.height + 6;
        case api.LegendPosition.southOutside:
          bottom += ls.height + 6;
        case api.LegendPosition.eastOutside ||
              api.LegendPosition.bestOutside:
          right += ls.width + 6;
        case api.LegendPosition.westOutside:
          left += ls.width + 6;
        default:
          break;
      }
    }
    final maxSide = size.width * 0.45;
    final maxVert = size.height * 0.45;
    left = left.clamp(2.0, maxSide);
    right = right.clamp(2.0, maxSide);
    top = top.clamp(2.0, maxVert);
    bottom = bottom.clamp(2.0, maxVert);
    var rect = Rect.fromLTWH(
      left,
      top,
      math.max(10.0, size.width - left - right),
      math.max(10.0, size.height - top - bottom),
    );
    if (axes.square) {
      // `axis square` (PlotBoxAspectRatio [1 1 1]): مربع، وسط‌چین در فضای موجود.
      final side = math.min(rect.width, rect.height);
      rect = Rect.fromCenter(
        center: rect.center,
        width: side,
        height: side,
      );
    }
    return rect;
  }
}

// ---------------------------------------------------------------------------
// legend — چیدمان خالص (جعبهٔ سفید، نشانک + متن؛ ستون‌ major)
// ---------------------------------------------------------------------------

/// چیدمان legend: جعبه + مستطیل نشانک هر ورودی + لنگرگاه متن.
class LegendLayout {
  const LegendLayout({
    required this.box,
    required this.swatchRects,
    required this.textAnchors,
  });

  final Rect box;

  /// ناحیهٔ نشانک هر ورودی (خط/مارکر/patch) — بلندی‌اش ردیف است.
  final List<Rect> swatchRects;

  /// لنگرگاه «چپ‌وسط» متن هر ورودی.
  final List<Offset> textAnchors;

  /// ناحیهٔ داخلی که نشانک‌ها و متن‌ها را می‌پوشاند (بدون padding).
  Rect get contentRect {
    if (swatchRects.isEmpty) return box;
    var l = double.infinity;
    var t = double.infinity;
    var r = double.negativeInfinity;
    var b = double.negativeInfinity;
    for (var i = 0; i < swatchRects.length; i++) {
      final s = swatchRects[i];
      l = math.min(l, s.left);
      t = math.min(t, s.top);
      r = math.max(r, s.right);
      b = math.max(b, s.bottom);
    }
    return Rect.fromLTRB(l, t, r, b);
  }
}

/// اندازهٔ جعبهٔ legend برای فونت پیش‌فرضش.
Size legendBoxSize(LegendData legend) =>
    layoutLegend(legend, topLeft: Offset.zero).box.size;

/// padding داخل جعبه، پهنای نشانک، فاصلهٔ نشانک تا متن، فاصلهٔ ستون‌ها.
const double _kLegendPad = 6;
const double _kLegendSwatch = 22;
const double _kLegendGap = 7;
const double _kLegendColGap = 16;

/// چیدمان ورودی‌های legend — پر شدن ستون‌به‌ستون (روبه‌پایین، بعد ستون
/// بعد) مثل `NumColumns` متلب؛ [maxWidth] تعداد ستون‌ها را محدود می‌کند.
LegendLayout layoutLegend(
  LegendData legend, {
  required Offset topLeft,
  double maxWidth = double.infinity,
}) {
  final style = MatlabFont.style(legend.fontPx, color: MatlabColors.axes);
  final texts = [for (final e in legend.entries) TexText(e, style)];
  final n = texts.length;
  final rowH = n == 0 ? 0.0 : texts.map((t) => t.height).reduce(math.max) + 7;
  var cols = math.min(
    math.max(1, legend.horizontal ? n : (legend.numColumns ?? 1)),
    math.max(1, n),
  );

  double widthFor(int c) {
    final rows = (n / c).ceil().clamp(1, n);
    var w = _kLegendPad * 2 + c * (_kLegendSwatch + _kLegendGap);
    for (var col = 0; col < c; col++) {
      var cw = 0.0;
      for (var i = col * rows; i < math.min(n, (col + 1) * rows); i++) {
        cw = math.max(cw, texts[i].width);
      }
      w += cw;
      if (col < c - 1) w += _kLegendColGap;
    }
    return w;
  }

  // در بوم باریک ستون‌ها کم می‌شوند تا جعبه از [maxWidth] فراتر نرود.
  while (cols > 1 && widthFor(cols) > maxWidth) {
    cols--;
  }
  final rows = (n / cols).ceil().clamp(1, math.max(1, n));
  final box = Rect.fromLTWH(
    topLeft.dx,
    topLeft.dy,
    widthFor(cols),
    _kLegendPad * 2 + rows * rowH,
  );
  final colW = List<double>.filled(cols, 0);
  for (var i = 0; i < n; i++) {
    final c = i ~/ rows;
    colW[c] = math.max(colW[c], texts[i].width);
  }
  final swatches = <Rect>[];
  final anchors = <Offset>[];
  var x = box.left + _kLegendPad;
  for (var c = 0; c < cols; c++) {
    for (var r = 0; r < rows; r++) {
      final i = c * rows + r;
      if (i >= n) break;
      final y = box.top + _kLegendPad + r * rowH;
      swatches.add(Rect.fromLTWH(x, y, _kLegendSwatch, rowH));
      anchors.add(Offset(x + _kLegendSwatch + _kLegendGap, y + rowH / 2));
    }
    x += _kLegendSwatch + _kLegendGap + colW[c] + _kLegendColGap;
  }
  return LegendLayout(
    box: box,
    swatchRects: List.unmodifiable(swatches),
    textAnchors: List.unmodifiable(anchors),
  );
}

/// مکان‌های گوشه‌ای داخل جعبهٔ محور برای legend بیرونی/داخلی.
enum LegendCorner { northEast, northWest, southEast, southWest }

/// جعبهٔ legend داخل [plotRect] برای جایگاه‌های داخلی — [inset] فاصله از لبه.
Rect legendInsideRect(
  Size box,
  Rect plotRect,
  api.LegendPosition pos, {
  double inset = 5,
}) {
  final w = math.min(box.width, plotRect.width);
  final h = math.min(box.height, plotRect.height);
  final l = plotRect.left + inset;
  final r = plotRect.right - inset;
  final t = plotRect.top + inset;
  final b = plotRect.bottom - inset;
  return switch (pos) {
    api.LegendPosition.northEast => Rect.fromLTWH(r - w, t, w, h),
    api.LegendPosition.northWest => Rect.fromLTWH(l, t, w, h),
    api.LegendPosition.southEast => Rect.fromLTWH(r - w, b - h, w, h),
    api.LegendPosition.southWest => Rect.fromLTWH(l, b - h, w, h),
    api.LegendPosition.north => Rect.fromLTWH(l + (r - l - w) / 2, t, w, h),
    api.LegendPosition.south => Rect.fromLTWH(l + (r - l - w) / 2, b - h, w, h),
    api.LegendPosition.east => Rect.fromLTWH(r - w, t + (b - t - h) / 2, w, h),
    api.LegendPosition.west => Rect.fromLTWH(l, t + (b - t - h) / 2, w, h),
    // best و جایگاه‌های بیرونی: گوشهٔ شمال‌شرقی (فراخوان «best» را
    // خودش کم‌تراکم‌ترین گوشه می‌کند).
    _ => Rect.fromLTWH(r - w, t, w, h),
  };
}

/// جعبهٔ legend بیرونی نسبت به [plotRect] (فضایش از قبل رزرو شده).
Rect legendOutsideRect(Size box, Rect plotRect, Size legend, api.LegendPosition pos) {
  final cx = plotRect.center.dx;
  final cy = plotRect.center.dy;
  return switch (pos) {
    api.LegendPosition.northOutside => Rect.fromLTWH(
        (cx - legend.width / 2).clamp(2.0, math.max(2.0, box.width - legend.width - 2)),
        math.max(2.0, plotRect.top - 6 - legend.height),
        legend.width,
        legend.height),
    api.LegendPosition.southOutside => Rect.fromLTWH(
        (cx - legend.width / 2).clamp(2.0, math.max(2.0, box.width - legend.width - 2)),
        math.min(box.height - legend.height - 2, plotRect.bottom + 6),
        legend.width,
        legend.height),
    api.LegendPosition.eastOutside ||
    api.LegendPosition.bestOutside =>
      Rect.fromLTWH(
        math.min(box.width - legend.width - 2, plotRect.right + 6),
        cy - legend.height / 2,
        legend.width,
        legend.height),
    api.LegendPosition.westOutside => Rect.fromLTWH(
        math.max(2.0, plotRect.left - 6 - legend.width),
        cy - legend.height / 2,
        legend.width,
        legend.height),
    _ => Rect.fromLTWH(plotRect.right - legend.width - 5, plotRect.top + 5,
        legend.width, legend.height),
  };
}
