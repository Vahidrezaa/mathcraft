import 'dart:typed_data';

import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:flutter_rust_bridge/flutter_rust_bridge.dart' as frb;

import 'package:mathcraft/core/cds/cds_tokens.dart';
import 'package:mathcraft/core/icons/craft_icons.dart';
import 'package:mathcraft/core/rust/engine_client.dart';
import 'package:mathcraft/core/rust/engine_provider.dart';
import 'package:mathcraft/features/plots/plot_format.dart';
import 'package:mathcraft/features/plots/plot_geometry.dart';
import 'package:mathcraft/features/plots/plot_palette.dart';
import 'package:mathcraft/features/plots/plot_ticks.dart';
import 'package:mathcraft/features/plots/plot_view.dart';
import 'package:mathcraft/features/plots/plots_page.dart';
import 'package:mathcraft/l10n/app_localizations.dart';
import 'package:mathcraft/src/rust/api.dart' as api;
import 'package:mathcraft/state/plots_state.dart';

/// تست‌های نمایشگر نمودار (P3-a گام 3.4 — سند ۰۶ §7.3):
/// واحدهای خالص (فرمت g4 آینهٔ Rust، پالت، هندسه، snap) + ویجت با موتور
/// ساختگی همان الگوی console_demo_test (سند ۰۸ بخش ۶).

/// سازندهٔ `api.Axes2D` با پیش‌فرض‌های متلب از قرارداد v4 (تسک ۵۹) — فیلدهای
/// اجباری تازه را یک‌جا می‌دهد تا لیترال‌های تست کوتاه بمانند.
api.Axes2D v4Axes({
  bool grid = false,
  bool equalAspect = false,
  bool visible = true,
  bool boxOn = false,
  bool square = false,
  api.Limits xLimits = const api.Limits(min: 0, max: 1),
  api.Limits yLimits = const api.Limits(min: 0, max: 1),
  List<api.Tick> xTicks = const [],
  List<api.Tick> yTicks = const [],
  bool xTicksAuto = true,
  bool yTicksAuto = true,
}) =>
    api.Axes2D(
      grid: grid,
      equalAspect: equalAspect,
      logX: false,
      logY: false,
      visible: visible,
      xLimits: xLimits,
      yLimits: yLimits,
      xTicks: xTicks,
      yTicks: yTicks,
      gridMinor: false,
      boxOn: boxOn,
      square: square,
      xMinorTicks: Float64List(0),
      yMinorTicks: Float64List(0),
      xTicksAuto: xTicksAuto,
      yTicksAuto: yTicksAuto,
      fontSize: 10,
      axesLineWidth: 0.5,
      titleStyle: const api.LabelStyle(italic: false),
      xlabelStyle: const api.LabelStyle(italic: false),
      ylabelStyle: const api.LabelStyle(italic: false),
      texts: const [],
    );

// ---------- فرمت %.4g — جدول هم‌ارز با Rust ticks.rs ----------

void expectG4(double v, String expected) {
  expect(formatG4(v), expected, reason: 'formatG4($v)');
}

void main() {
  group('formatG4 mirrors Rust %.4g', () {
    test('table', () {
      expectG4(0.0, '0');
      expectG4(0.5, '0.5');
      expectG4(0.001, '0.001');
      expectG4(0.0001, '0.0001');
      expectG4(0.00001, '1e-05');
      expectG4(1000.0, '1000');
      expectG4(1234.5, '1234');
      expectG4(12345.0, '1.234e+04');
      expectG4(100000.0, '1e+05');
      expectG4(-2.5, '-2.5');
      expectG4(-12345.0, '-1.234e+04');
      expectG4(9999.0, '9999');
      expectG4(double.nan, 'NaN');
      expectG4(double.infinity, 'Inf');
      expectG4(double.negativeInfinity, '-Inf');
    });
  });

  group('parseLogLabel', () {
    test('tex superscript and passthrough', () {
      final (b1, e1) = parseLogLabel('10^{-2}');
      expect(b1, '10');
      expect(e1, '-2');
      final (b2, e2) = parseLogLabel('0.5');
      expect(b2, '0.5');
      expect(e2, isNull);
    });
  });

  group('palette resolution (two-layer contract)', () {
    test('palette token resolves to the MATLAB ColorOrder', () {
      expect(
        resolvePlotColor(const api.PlotColor_Palette(3)),
        matlabColorOrder[3],
      );
      // سیکل مثل متلب — ایندکس ۹ ≡ ۲ (پیمانهٔ ۷ رنگ)
      expect(
        resolvePlotColor(const api.PlotColor_Palette(9)),
        matlabColorOrder[2],
      );
    });

    test('exact rgba passes through', () {
      final c = resolvePlotColor(
        const api.PlotColor_Rgba(r: 255, g: 0, b: 0, a: 255),
      );
      expect(c, const Color(0xFFFF0000));
    });

    test('dash patterns and invisible line', () {
      expect(dashPatternFor(api.DashStyle.solid), isNull);
      expect(dashPatternFor(api.DashStyle.dashed), [8, 4]);
      expect(dashPatternFor(api.DashStyle.invisible), const <double>[]);
      final invisible = api.LineStyle(
        color: const api.PlotColor_Palette(0),
        width: 2,
        dash: api.DashStyle.invisible,
        marker: api.Marker.circle,
      );
      expect(hasLine(invisible), isFalse, reason: "'b*' draws marker only");
    });
  });

  group('cellDataFromSpec', () {
    api.Series2D series({
      List<double> x = const [1, 2, 3],
      List<double> y = const [1, 2, 3],
      int palette = 0,
    }) =>
        api.Series2D(
          id: BigInt.one,
          rawLen: BigInt.from(x.length),
          x: Float64List.fromList(x),
          y: Float64List.fromList(y),
          style: api.LineStyle(
            color: api.PlotColor_Palette(palette),
            width: 2,
            dash: api.DashStyle.solid,
            marker: api.Marker.none,
          ),
        );

    api.Axes2D axes({
      List<double> xTicks = const [1, 2, 3],
    }) =>
        v4Axes(
          grid: true,
          xLimits: const api.Limits(min: 1, max: 3),
          yLimits: const api.Limits(min: 0, max: 3),
          xTicks: [
            for (final t in xTicks)
              api.Tick(position: t, label: formatG4(t)),
          ],
          yTicks: const [
            api.Tick(position: 0, label: '0'),
            api.Tick(position: 3, label: '3'),
          ],
        );

    test('line2d extracts with resolved palette color', () {
      final cell = cellDataFromSpec(
        api.PlotSpec_Line2D(series: [series(palette: 2)], axes: axes()),
      );
      expect(cell, isA<LineCellData>());
      final line = cell! as LineCellData;
      // رنگ سری = ColorOrder متلب (نه پالت تم تاریک)
      expect(line.series.single.color, matlabColorOrder[2]);
      expect(line.crosshairSeries, hasLength(1));
      expect(line.axes.xLimits, (1.0, 3.0));
    });

    test('scatter maps to line cell (engine already resolved style)', () {
      final cell = cellDataFromSpec(
        api.PlotSpec_Scatter2D(series: [series()], axes: axes()),
      );
      expect(cell, isA<LineCellData>());
    });

    test('quiver stays an honest null; surface now renders (v3)', () {
      expect(
        cellDataFromSpec(api.PlotSpec_Surface(
          x: Float64List.fromList([0, 1]),
          y: Float64List.fromList([0, 1]),
          z: [
            Float64List.fromList([0, 1]),
            Float64List.fromList([1, 2]),
          ],
          shading: api.Shading.flat,
          colormap: api.Colormap.parula,
          caxis: null,
          colorbar: false,
          vertexNormals: Float32List.fromList([0, 0, 1, 0, 0, 1, 0, 0, 1, 0, 0, 1]),
          axes: _axes3d(),
        )),
        isA<SurfaceCellData>(),
      );
      expect(
        cellDataFromSpec(api.PlotSpec_Quiver(
          x: Float64List.fromList([0]),
          y: Float64List.fromList([0]),
          u: Float64List.fromList([1]),
          v: Float64List.fromList([1]),
          axes: axes(),
        )),
        isNull,
      );
    });

    test('histogram and polar extract', () {
      final hist = cellDataFromSpec(api.PlotSpec_Histogram(
        binEdges: Float64List.fromList([0, 1, 2]),
        counts: Float64List.fromList([3, 7]),
        norm: api.HistNorm.count,
        style: api.LineStyle(
          color: const api.PlotColor_Palette(1),
          width: 2,
          dash: api.DashStyle.invisible,
          marker: api.Marker.none,
        ),
        axes: axes(),
        legend: null,
      ));
      expect(hist, isA<HistCellData>());
      final polar = cellDataFromSpec(api.PlotSpec_Polar(
        series: [series()],
        legend: null,
      ));
      expect(polar, isA<PolarCellData>());
    });
  });

  group('CellLayout (viewport-based, re-ticking)', () {
    LineCellData line() => LineCellData(
          series: [
            SeriesGeom(
              id: 1,
              x: const [0, 5, 10],
              y: const [-1, 0, 1],
              color: CdsColors.plotPalette[0],
              width: 2,
              dash: null,
            ),
          ],
          axes: AxesData(
            title: null,
            xlabel: null,
            ylabel: null,
            grid: false,
            xLimits: (0, 10),
            yLimits: (-1, 1),
            equalAspect: false,
            logX: false,
            logY: false,
            visible: true,
            xTicks: const [],
            yTicks: const [],
          ),
        );

    test('home view without engine ticks uses the MATLAB tick step', () {
      final cell = line();
      final layout =
          CellLayout.build(cell, const Size(320, 240), PlotViewport.home(cell.axes));
      // y: (1-(-1))/5 = 0.4 → magform 4×10⁻¹ < √50 → گام ۰٫۵
      expect(layout.yTickYs.map((t) => t.$1.label).toList(),
          ['-1', '-0.5', '0', '0.5', '1']);
      // x: 10/5 = 2 → 2 < √10 → گام ۲
      expect(layout.xTickXs.map((t) => t.$1.label).toList(),
          ['0', '2', '4', '6', '8', '10']);
      // ۴ تیک فرعی بین هر دو اصلی
      expect(layout.xMinorXs, hasLength(5 * 4));
      expect(layout.plotRect.left, greaterThan(8));
    });

    test('zoomed viewport re-ticks (regression: fixed ticks of 3.4)', () {
      final cell = line();
      final zoomed = const PlotViewport(
          xMin: 0, xMax: 1, yMin: -1, yMax: 1);
      final layout = CellLayout.build(cell, const Size(320, 240), zoomed);
      // دید به [0,1] → 1/5 = 0.2 → گام ۰٫۲ → برچسب‌های جدید، نه تیک‌های خانه
      expect(
        layout.xTickXs.map((t) => t.$1.label).toList(),
        ['0', '0.2', '0.4', '0.6', '0.8', '1'],
      );
      expect(layout.atHome, isFalse);
    });

    test('mapping and inverse roundtrip on current viewport', () {
      final cell = line();
      final vp = PlotViewport.home(cell.axes);
      final layout = CellLayout.build(cell, const Size(320, 240), vp);
      final p = layout.dataToScreen(5, 0);
      expect(p.dx, closeTo(layout.plotRect.center.dx, 0.5));
      expect(p.dy, closeTo(layout.plotRect.center.dy, 0.5));
      final (bx, by) = layout.screenToData(p);
      expect(bx, closeTo(5, 1e-9));
      expect(by, closeTo(0, 1e-9));
      // تیک‌ها روی موقعیت صحیح
      final (t0, sx0) = layout.xTickXs.first;
      expect(t0.position, 0);
      expect(sx0, closeTo(layout.plotRect.left, 1e-6));
    });

    test('axis off shrinks to minimal rect without ticks', () {
      final off = LineCellData(
        series: line().series,
        axes: AxesData(
          title: null,
          xlabel: null,
          ylabel: null,
          grid: false,
          xLimits: (0, 10),
          yLimits: (-1, 1),
          equalAspect: false,
          logX: false,
          logY: false,
          visible: false,
          xTicks: const [],
          yTicks: const [],
        ),
      );
      final layout = CellLayout.build(off, const Size(320, 240),
          PlotViewport.home(off.axes));
      expect(layout.plotRect.left, 2);
      expect(layout.xTickXs, isEmpty);
      expect(layout.yTickYs, isEmpty);
    });
  });

  group('custom ticks (v2.1 — engine sends only user ticks)', () {
    LineCellData cellWith(List<api.Tick> xt, List<api.Tick> yt) => LineCellData(
          series: [
            SeriesGeom(
              id: 1,
              x: const [0, 2, 4],
              y: const [-1, 0, 1],
              color: CdsColors.plotPalette[0],
              width: 2,
              dash: null,
            ),
          ],
          axes: AxesData(
            title: null,
            xlabel: null,
            ylabel: null,
            grid: false,
            xLimits: (0, 10),
            yLimits: (-1, 1),
            equalAspect: false,
            logX: false,
            logY: false,
            visible: true,
            xTicks: xt,
            yTicks: yt,
            // تیک دستی: زوم آن را بازتولید نمی‌کند (پارتی متلب)
            xTicksAuto: xt.isEmpty,
            yTicksAuto: yt.isEmpty,
          ),
        );

    test('user ticks replace auto-generation, labels as given', () {
      final cell = cellWith(
        const [
          api.Tick(position: 0, label: 'a'),
          api.Tick(position: 2, label: 'b'),
          api.Tick(position: 4, label: 'c'),
        ],
        const [],
      );
      final layout = CellLayout.build(
          cell, const Size(320, 240), PlotViewport.home(cell.axes));
      expect(
        layout.xTickXs.map((t) => t.$1.label).toList(),
        ['a', 'b', 'c'],
      );
      // y خودکار مانده (سفارشی خالی)
      expect(layout.yTickYs, isNotEmpty);
      expect(layout.yTickYs.first.$1.label, isNot('a'));
    });

    test('custom ticks filter to the viewport on zoom (no regeneration)', () {
      final cell = cellWith(
        const [
          api.Tick(position: 0, label: 'a'),
          api.Tick(position: 2, label: 'b'),
          api.Tick(position: 4, label: 'c'),
        ],
        const [],
      );
      final zoomed = const PlotViewport(xMin: 0, xMax: 1, yMin: -1, yMax: 1);
      final layout = CellLayout.build(cell, const Size(320, 240), zoomed);
      // فقط تیک داخل دید — بازتولید نمی‌شود (پارتی متلب)
      expect(layout.xTickXs.map((t) => t.$1.label).toList(), ['a']);
    });

    test('custom y ticks win and feed the left margin', () {
      final cell = cellWith(
        const [],
        const [
          api.Tick(position: 0, label: 'baseline'),
          api.Tick(position: 1, label: 'top'),
        ],
      );
      final layout = CellLayout.build(
          cell, const Size(320, 240), PlotViewport.home(cell.axes));
      expect(layout.yTickYs.map((t) => t.$1.label).toList(),
          ['baseline', 'top']);
      // حاشیهٔ چپ از «baseline» پهن‌تر از حالت خودکار است
      expect(layout.plotRect.left, greaterThan(30));
    });
  });

  group('auto ticks at home view come from the engine (v4)', () {
    LineCellData cellWithEngineTicks() => LineCellData(
          series: [
            SeriesGeom(
              id: 1,
              x: const [0, 2, 4],
              y: const [-1, 0, 1],
              color: matlabColorOrder[0],
              width: 0.5,
              dash: null,
            ),
          ],
          axes: AxesData(
            title: null,
            xlabel: null,
            ylabel: null,
            grid: false,
            xLimits: (0, 4),
            yLimits: (-1, 1),
            equalAspect: false,
            logX: false,
            logY: false,
            visible: true,
            // موتور (اوراکل Octave) تیک و فرعی را فرستاده — رندرر عیناً می‌کشد
            xTicks: const [
              api.Tick(position: 0, label: '0'),
              api.Tick(position: 2, label: '2'),
              api.Tick(position: 4, label: '4'),
            ],
            yTicks: const [],
            xMinorTicks: const [0.4, 0.8, 1.2, 1.6],
            xExponent: 4,
          ),
        );

    test('engine ticks/minors/exponent are used verbatim at home', () {
      final cell = cellWithEngineTicks();
      final layout = CellLayout.build(
          cell, const Size(320, 240), PlotViewport.home(cell.axes));
      expect(layout.xTickXs.map((t) => t.$1.label).toList(), ['0', '2', '4']);
      expect(layout.xMinorXs, hasLength(4));
      expect(layout.xExponent, 4);
      expect(layout.atHome, isTrue);
      // y خودکار و خالی از موتور → الگوریتم متلب
      expect(layout.yTickYs.map((t) => t.$1.label).toList(),
          ['-1', '-0.5', '0', '0.5', '1']);
    });

    test('zoom regenerates automatic ticks and drops the home exponent', () {
      final cell = cellWithEngineTicks();
      final zoomed = const PlotViewport(xMin: 0, xMax: 1, yMin: -1, yMax: 1);
      final layout = CellLayout.build(cell, const Size(320, 240), zoomed);
      expect(
        layout.xTickXs.map((t) => t.$1.label).toList(),
        ['0', '0.2', '0.4', '0.6', '0.8', '1'],
      );
      expect(layout.xExponent, isNull);
    });
  });

  group('MATLAB ticks (mirror of crates/mc-plot/src/ticks.rs)', () {
    test('calcTickSep follows the magform ladder (√2 / √10 / √50)', () {
      // (hi-lo)/5 = 0.4 → 4×10⁻¹ < √50 → 5×10⁻¹
      expect(calcTickSep(0.0, 2.0), 0.5);
      // 2 < √10 → 2
      expect(calcTickSep(0.0, 10.0), 2.0);
      // 7 < √50 → 5
      expect(calcTickSep(0.0, 35.0), 5.0);
      // 1.4×10 < √2×10 → 10
      expect(calcTickSep(0.0, 70.0), 10.0);
    });

    test('scaleForLimits keeps the bounds and only inner major ticks', () {
      // تست خودِ Octave (bug #45356): xlim([4.75 8.5]) → تیک‌های 5..8
      final s = scaleForLimits((4.75, 8.5), log: false);
      expect(s.limits, (4.75, 8.5));
      expect([for (final t in s.major) t.label], ['5', '6', '7', '8']);
      final fine = scaleForLimits((0.0, 0.1), log: false);
      expect(
        [for (final t in fine.major) t.label],
        ['0', '0.02', '0.04', '0.06', '0.08', '0.1'],
      );
    });

    test('minor ticks sit between majors and run up to the limits', () {
      final s = scaleForLimits((-1.0, 11.0), log: false);
      expect([for (final t in s.major) t.position], [0, 2, 4, 6, 8, 10]);
      expect(s.minor.first, closeTo(-0.8, 1e-9));
      expect(s.minor, contains(closeTo(0.4, 1e-9)));
      expect(s.minor.last, closeTo(10.8, 1e-9));
    });

    test('log scale uses decades with TeX labels; sub-decade → minors', () {
      final s = scaleForLimits((0.01, 100.0), log: true);
      expect(
        [for (final t in s.major) t.label],
        ['10^{-2}', '10^{-1}', '10^{0}', '10^{1}', '10^{2}'],
      );
      expect(s.minor, hasLength(8 * 4));
      final sub = scaleForLimits((2.0, 8.0), log: true);
      expect(sub.major, isEmpty);
      expect(sub.minor, containsAll([3, 4, 5, 6, 7]));
    });

    test('exponent is pulled out only at ≥10⁴ or <10⁻⁴ (MATLAB rule)', () {
      final big = scaleForLimits((0.0, 2e4), log: false);
      expect(big.exponent, 4);
      expect([for (final t in big.major) t.label],
          ['0', '0.5', '1', '1.5', '2']);
      final mid = scaleForLimits((0.0, 8e3), log: false);
      expect(mid.exponent, isNull);
      expect([for (final t in mid.major) t.label],
          ['0', '2000', '4000', '6000', '8000']);
    });

    test('formatShort uses five significant digits', () {
      expect(formatShort(0.1 + 0.2), '0.3');
      expect(formatShort(123.456), '123.46');
      expect(formatShort(12345.678), '12346');
      expect(formatShort(3.141592653589793), '3.1416');
      expect(formatShort(-0.0), '0');
      expect(formatShort(100.0), '100');
    });
  });

  group('PlotViewport math', () {
    const home = PlotViewport(xMin: 0, xMax: 10, yMin: -1, yMax: 1);

    test('zoomAt keeps the focal data point under the finger', () {
      final z = home.zoomAt(focalX: 3.0, focalY: 0.0, factor: 4.0);
      // فاصله‌های focal یک‌چهارم
      expect(z.xMin, closeTo(2.25, 1e-12));
      expect(z.xMax, closeTo(4.75, 1e-12));
      expect(z.yMin, closeTo(-0.25, 1e-12));
      expect(z.yMax, closeTo(0.25, 1e-12));
      // و وارون: با یک جعبهٔ رسم ثابت، دادهٔ زیر «انگشت» (پیکسل ثابت) در
      // دید زوم‌شده همان focal است. سیاست متلب: حاشیه‌ها از پهنای برچسب‌های
      // دید جاری ساخته می‌شوند (PositionConstraint = outerposition)، پس با
      // عوض‌شدن برچسب‌ها جعبه چند پیکسل جابه‌جا می‌شود — ناوردایی مپینگ را
      // با layout هم‌مبنا می‌سنجیم.
      CellLayout sameBox(PlotViewport v) => CellLayout(
            plotRect: const Rect.fromLTWH(40, 20, 200, 160),
            xTickXs: const [],
            yTickYs: const [],
            xGridXs: const [],
            yGridYs: const [],
            viewport: v,
          );
      final before = sameBox(home);
      final after = sameBox(z);
      final fingerPx = before.dataToScreen(3.0, 0.0);
      final (fx, fy) = after.screenToData(fingerPx);
      expect(fx, closeTo(3.0, 1e-6));
      expect(fy, closeTo(0.0, 1e-6));
      // با layout واقعی: دید زوم‌شده تیک‌های تازه دارد و دیگر خانه نیست
      final zoomed =
          CellLayout.build(_lineCell(), const Size(320, 240), z);
      expect(zoomed.atHome, isFalse);
      expect(
        [for (final t in zoomed.xTickXs) t.$1.label],
        ['2.5', '3', '3.5', '4', '4.5'],
      );
    });

    test('zoomAt guards invalid factor', () {
      expect(identical(home.zoomAt(focalX: 1, focalY: 0, factor: 0), home),
          isTrue);
      expect(
          identical(home.zoomAt(focalX: 1, focalY: 0, factor: double.nan),
              home),
          isTrue);
    });

    test('panPixels moves content with the finger', () {
      final v = home.panPixels(const Offset(60, 0), const Size(300, 200));
      // درگ راست → دید به چپ: xMin کم می‌شود؛ span ثابت
      expect(v.xMin, closeTo(-2.0, 1e-12));
      expect(v.xSpan, home.xSpan);
      // درگ پایین → دید به بالا: yMax بیشتر می‌شود
      final v2 = home.panPixels(const Offset(0, 40), const Size(300, 200));
      expect(v2.yMax, closeTo(1.4, 1e-12));
      expect(v2.ySpan, home.ySpan);
    });

    test('clamped bounds zoom span (home/10000 .. home*4), free center', () {
      // زوم عمیق فراتر از حد → span روی کف
      var deep = home;
      for (var i = 0; i < 6; i++) {
        deep = deep.zoomAt(focalX: 5, focalY: 0, factor: 10.0);
      }
      final c = deep.clamped(home);
      expect(c.xSpan, closeTo(home.xSpan / 10000, 1e-9));
      // زوم-اوت فراتر از حد → span روی سقف
      var wide = home;
      for (var i = 0; i < 8; i++) {
        wide = wide.zoomAt(focalX: 5, focalY: 0, factor: 0.1);
      }
      final w = wide.clamped(home);
      expect(w.xSpan, closeTo(home.xSpan * 4, 1e-9));
      // مرکز آزاد: پن به فضای خالی (دید به [5,15])، زوم حول focal=10
      // مرکز ۱۰ باقی می‌ماند — خارج از خانهٔ [0,10] و بدون نشت‌گیری
      final panned = home
          .panPixels(const Offset(-150, 0), const Size(300, 200))
          .zoomAt(focalX: 10, focalY: 0, factor: 2)
          .clamped(home);
      expect(panned.xCenter, greaterThan(9.9));
      expect(panned.xSpan, closeTo(5.0, 1e-9));
    });
  });

  group('pickTip (tap on series)', () {
    test('nearest vertex within pixel radius wins', () {
      final cell = _lineCell();
      final layout = CellLayout.build(
          cell, const Size(300, 220), PlotViewport.home(cell.axes));
      final target = layout.dataToScreen(1, 1);
      final tip = pickTip(cell.series, layout,
          positionPx: target + const Offset(10, 8));
      expect(tip, isNotNull);
      expect(tip!.x, 1);
      expect(tip.y, 1);
      expect(tip.seriesIndex, 0);
    });

    test('tap far from any vertex clears', () {
      final cell = _lineCell();
      final layout = CellLayout.build(
          cell, const Size(300, 220), PlotViewport.home(cell.axes));
      // گوشهٔ بالا-راستِ دور از هر سه رأس
      final tip = pickTip(cell.series, layout,
          positionPx: const Offset(285, 25));
      expect(tip, isNull);
    });
  });

  group('snapToNearest', () {
    SeriesGeom geom(List<double> x, List<double> y) => SeriesGeom(
          id: 7,
          x: x,
          y: y,
          color: CdsColors.plotPalette[0],
          width: 2,
          dash: null,
        );

    test('monotone series snaps via binary path', () {
      final s = geom([0, 1, 2, 3, 4, 5], [0, 1, 4, 9, 16, 25]);
      final snap = snapToNearest([s], 3.4, 8.0)!;
      expect(snap.seriesId, 7);
      expect(snap.x, 3);
      expect(snap.y, 9);
    });

    test('unsorted series snaps by full scan', () {
      final s = geom([5, 0, 3, 1], [10, 0, 6, 2]);
      final snap = snapToNearest([s], 2.6, 5.0)!;
      expect(snap.x, 3);
      expect(snap.y, 6);
    });

    test('no series or empty → null', () {
      expect(snapToNearest(const [], 0, 0), isNull);
      final s = geom([], []);
      expect(snapToNearest([s], 0, 0), isNull);
    });

    test('nearest among multiple series picks global minimum', () {
      final a = geom([0, 2], [0, 0]);
      final b = geom([0, 2], [1.5, 1.5]);
      final snap = snapToNearest([a, b], 1.9, 0.2)!;
      expect(snap.x, 2);
      expect(snap.y, 0);
    });
  });

  group('barSlot', () {
    test('min positive delta and fallback', () {
      expect(barSlot([1, 2, 4]), 1.0);
      expect(barSlot([0, 2.5, 5]), 2.5);
      expect(barSlot([5]), 1.0);
    });
  });

  group('plots state (pull/push/merge)', () {
    api.PlotFigure fig(int id, {int? touch}) => api.PlotFigure(
          figureId: BigInt.from(id),
          touchSeq: BigInt.from(touch ?? id),
          spec: api.PlotSpec_Line2D(
            series: [
              api.Series2D(
                id: BigInt.from(id),
                rawLen: BigInt.two,
                x: Float64List.fromList([0, 1]),
                y: Float64List.fromList([0, 1]),
                style: api.LineStyle(
                  color: const api.PlotColor_Palette(0),
                  width: 2,
                  dash: api.DashStyle.solid,
                  marker: api.Marker.none,
                ),
              ),
            ],
            axes: v4Axes(),
            legend: null,
          ),
        );

    test('applyResult replaces same id and keeps sorted order', () {
      final container = ProviderContainer();
      addTearDown(container.dispose);
      final notifier = container.read(plotsProvider.notifier);
      notifier.applyResult([fig(2), fig(1)]);
      expect(
        container.read(plotsProvider).figures.map((f) => f.figureId),
        [BigInt.one, BigInt.two],
      );
      // شکل ۲ به‌روزرسانی (همان id) — نه تکرار
      notifier.applyResult([fig(2)]);
      final figures = container.read(plotsProvider).figures;
      expect(figures, hasLength(2));
      expect(figures.last.figureId, BigInt.two);
    });

    test('empty push keeps state untouched', () {
      final container = ProviderContainer();
      addTearDown(container.dispose);
      final notifier = container.read(plotsProvider.notifier);
      notifier.applyResult([fig(1)]);
      notifier.applyResult(const []);
      expect(container.read(plotsProvider).figures, hasLength(1));
    });

    test('applyEvalResult removes closed figures (close / close all)', () {
      final container = ProviderContainer();
      addTearDown(container.dispose);
      final notifier = container.read(plotsProvider.notifier);
      notifier.applyResult([fig(1), fig(2), fig(3)]);
      notifier.applyEvalResult(
        api.EvalResult(
          jobId: BigInt.from(7),
          consoleEvents: const [],
          plots: const [],
          closedFigures: frb.Uint64List.fromList([1, 3]),
          workspaceDelta: const api.WorkspaceDelta(changed: []),
          status: api.JobStatus.done,
          durationMs: BigInt.one,
          filesWritten: const [],
        ),
      );
      expect(
        container.read(plotsProvider).figures.map((f) => f.figureId),
        [BigInt.two],
      );
    });

    test('latestFigureId follows touchSeq, not list order', () {
      final container = ProviderContainer();
      addTearDown(container.dispose);
      final notifier = container.read(plotsProvider.notifier);
      notifier.applyResult([fig(1, touch: 9), fig(2, touch: 4)]);
      expect(container.read(plotsProvider).latestFigureId, BigInt.one);
      notifier.applyResult([fig(2, touch: 10)]);
      expect(container.read(plotsProvider).latestFigureId, BigInt.two);
    });
  });

  group('PlotsTab widget (fake engine)', () {
    testWidgets('empty state when engine has no figures', (tester) async {
      await tester.pumpWidget(_Harness(const []));
      await tester.pumpAndSettle();
      expect(find.text('No plots yet'), findsOneWidget);
    });

    testWidgets('line figure renders viewer with floating bar', (tester) async {
      await tester.pumpWidget(_Harness([_lineFigure()]));
      await tester.pumpAndSettle();
      expect(find.byType(PlotView), findsOneWidget);
      // نوار شناور: ۴ دکمه CraftIcon (فهرست/ذخیره/اشتراک/اطلاعات)
      expect(find.byType(CraftIcon), findsNWidgets(4));
      expect(find.text('Figure 1'), findsNothing); // chipها پنهان‌اند
    });

    // r8 — بازخورد کاربر: نوار ابزار دیگر شناور روی نمودار نیست؛
    // سطر بالای بدنه (Column) می‌نشیند و بدنه Expanded است — هیچ
    // عنصری روی PlotView overlay نمی‌شود.
    testWidgets('toolbar is a non-overlay row above the plot body (r8)',
        (tester) async {
      await tester.pumpWidget(_Harness([_lineFigure()]));
      await tester.pumpAndSettle();

      final bar = tester.getRect(find.byType(PlotView).first);
      expect(bar, isNotNull);
      // نوار باید کاملاً بالای بالای PlotView باشد (بدون هم‌پوشانی).
      final plotRect = tester.getRect(find.byType(PlotView).first);
      final toolRect = tester.getRect(
        find.descendant(
          of: find.byType(PlotsTab),
          matching: find.byTooltip('Figure list'),
        ),
      );
      expect(toolRect.bottom, lessThanOrEqualTo(plotRect.top + 1));
    });

    testWidgets('figure list chip appears via list toggle', (tester) async {
      await tester.pumpWidget(_Harness([_lineFigure()]));
      await tester.pumpAndSettle();
      await tester.tap(find.byTooltip('Figure list'));
      await tester.pumpAndSettle();
      expect(find.text('Figure 1'), findsOneWidget);
    });

    testWidgets('crosshair callback fires on long-press and clears on end',
        (tester) async {
      CrosshairSnap? last;
      final cell = cellDataFromSpec(_lineFigure().spec)!;
      await tester.pumpWidget(
        MaterialApp(
          home: Scaffold(
            body: SizedBox(
              width: 300,
              height: 220,
              child: PlotView(
                cell: cell,
                brightness: Brightness.dark,
                onCrosshair: (snap) => last = snap,
              ),
            ),
          ),
        ),
      );
      await tester.pumpAndSettle();
      final center = tester.getCenter(find.byType(PlotView));
      final gesture = await tester.startGesture(center);
      await tester.pump(const Duration(milliseconds: 700));
      await gesture.up();
      await tester.pumpAndSettle();
      // long-press کامل → snap روی نزدیک‌ترین رأس سری
      expect(last, isNotNull);
      expect(last!.x.isFinite, isTrue);
      expect(last!.y.isFinite, isTrue);
    });

    testWidgets('drag pans the viewport (content follows finger)',
        (tester) async {
      final cell = cellDataFromSpec(_lineFigure().spec)!;
      await tester.pumpWidget(_plotViewHarness(cell));
      await tester.pumpAndSettle();
      final state = tester.state<PlotViewState>(find.byType(PlotView));
      final homeCenter = state.viewport.xCenter;
      final homeXMin = state.viewport.xMin;
      // درگ به راست → دید به چپ
      await tester.drag(find.byType(PlotView), const Offset(60, 0));
      await tester.pumpAndSettle();
      expect(state.viewport.xCenter, lessThan(homeCenter));
      expect(state.viewport.xMin, lessThan(homeXMin));
      // span دست‌نخورده — پن است نه زوم
      expect(state.viewport.xSpan, closeTo(2.0, 1e-6));
    });

    testWidgets('pinch zooms the viewport around the focal point',
        (tester) async {
      final cell = cellDataFromSpec(_lineFigure().spec)!;
      await tester.pumpWidget(_plotViewHarness(cell));
      await tester.pumpAndSettle();
      final state = tester.state<PlotViewState>(find.byType(PlotView));
      final homeSpan = state.viewport.xSpan;
      final center = tester.getCenter(find.byType(PlotView));
      final g1 = await tester.startGesture(center - const Offset(30, 0));
      final g2 = await tester.startGesture(center + const Offset(30, 0));
      await g1.moveBy(const Offset(-60, 0));
      await g2.moveBy(const Offset(60, 0));
      await tester.pumpAndSettle();
      await g1.up();
      await g2.up();
      await tester.pumpAndSettle();
      // فاصلهٔ انگشت‌ها بیشتر → span کوچک‌تر (سیم‌کشی pinch→zoom)
      expect(state.viewport.xSpan, lessThan(homeSpan * 0.95));
      expect(state.viewport.xSpan, greaterThan(homeSpan * 0.1));
    });

    testWidgets('tap near a vertex plants a persistent data tip',
        (tester) async {
      final cell = cellDataFromSpec(_lineFigure().spec)!;
      await tester.pumpWidget(_plotViewHarness(cell));
      await tester.pumpAndSettle();
      final state = tester.state<PlotViewState>(find.byType(PlotView));
      // جای دقیق رأس (1,1) را از همان ریاضیات خالص می‌گیریم
      final layout = CellLayout.build(
          cell, const Size(300, 220), PlotViewport.home(cell.axes!));
      final topLeft = tester.getTopLeft(find.byType(PlotView));
      final vertexPx = layout.dataToScreen(1, 1);
      // tapAt مختصات جهانی می‌گیرد — آفست ویجت را اضافه می‌کنیم
      await tester.tapAt(topLeft + vertexPx);
      await tester.pumpAndSettle();
      expect(state.dataTip, isNotNull);
      expect(state.dataTip!.x, 1);
      expect(state.dataTip!.y, 1);
      // تپ دور → پاک می‌شود
      await tester.tapAt(topLeft + const Offset(285, 25));
      await tester.pumpAndSettle();
      expect(state.dataTip, isNull);
    });

    testWidgets('double-tap resets pan and zoom to home', (tester) async {
      final cell = cellDataFromSpec(_lineFigure().spec)!;
      await tester.pumpWidget(_plotViewHarness(cell));
      await tester.pumpAndSettle();
      final state = tester.state<PlotViewState>(find.byType(PlotView));
      await tester.drag(find.byType(PlotView), const Offset(80, 0));
      await tester.pumpAndSettle();
      expect(state.viewport.xCenter, isNot(closeTo(1.0, 0.05)));
      await tester.tap(find.byType(PlotView));
      await tester.pump(const Duration(milliseconds: 60));
      await tester.tap(find.byType(PlotView));
      await tester.pumpAndSettle();
      expect(state.viewport.xMin, 0.0);
      expect(state.viewport.xMax, 2.0);
      expect(state.viewport.yMin, 0.0);
      expect(state.viewport.yMax, 1.0);
    });

    testWidgets('surface figure renders the 3-D viewer (v3 — step 3.8)',
        (tester) async {
      await tester.pumpWidget(_Harness([_surfaceFigure()]));
      await tester.pumpAndSettle();
      // 3.8: سه‌بعدی واقعاً رندر می‌شود — نه جای‌نگه‌ین «هنوز نه»
      expect(find.byType(PlotView), findsOneWidget);
      expect(find.text('Vector field (quiver) plots arrive in a future update'),
          findsNothing);
    });

    testWidgets('quiver stays an honest not-yet', (tester) async {
      await tester.pumpWidget(_Harness([
        api.PlotFigure(
          figureId: BigInt.from(3),
          touchSeq: BigInt.from(3),
          spec: api.PlotSpec_Quiver(
            x: Float64List.fromList([0, 1]),
            y: Float64List.fromList([0, 1]),
            u: Float64List.fromList([1, 1]),
            v: Float64List.fromList([0, 1]),
            axes: v4Axes(),
          ),
        ),
      ]));
      await tester.pumpAndSettle();
      expect(find.byType(PlotView), findsNothing);
      expect(find.text('Vector field (quiver) plots arrive in a future update'),
          findsOneWidget);
    });
  });
}

// ---------- سازنده‌های تست ----------

LineCellData _lineCell() => LineCellData(
      series: [
        SeriesGeom(
          id: 1,
          x: const [0, 1, 2],
          y: const [0, 1, 0],
          color: CdsColors.plotPalette[0],
          width: 2,
          dash: null,
        ),
      ],
      axes: AxesData(
        title: null,
        xlabel: null,
        ylabel: null,
        grid: false,
        xLimits: (0, 2),
        yLimits: (0, 1),
        equalAspect: false,
        logX: false,
        logY: false,
        visible: true,
        xTicks: const [],
        yTicks: const [],
      ),
    );

Widget _plotViewHarness(PlotCellData cell) => MaterialApp(
      home: Scaffold(
        body: Center(
          child: SizedBox(
            width: 300,
            height: 220,
            child: PlotView(
              cell: cell,
              brightness: Brightness.dark,
            ),
          ),
        ),
      ),
    );

api.PlotFigure _lineFigure() => api.PlotFigure(
      figureId: BigInt.one,
      touchSeq: BigInt.one,
      spec: api.PlotSpec_Line2D(
        series: [
          api.Series2D(
            id: BigInt.one,
            rawLen: BigInt.from(3),
            x: Float64List.fromList([0, 1, 2]),
            y: Float64List.fromList([0, 1, 0]),
            style: api.LineStyle(
              color: const api.PlotColor_Palette(0),
              width: 2,
              dash: api.DashStyle.solid,
              marker: api.Marker.none,
            ),
          ),
        ],
        axes: v4Axes(
          grid: true,
          xLimits: const api.Limits(min: 0, max: 2),
          yLimits: const api.Limits(min: 0, max: 1),
          xTicks: const [
            api.Tick(position: 0, label: '0'),
            api.Tick(position: 1, label: '1'),
            api.Tick(position: 2, label: '2'),
          ],
          yTicks: const [
            api.Tick(position: 0, label: '0'),
            api.Tick(position: 1, label: '1'),
          ],
        ),
        legend: null,
      ),
    );

api.Axes3D _axes3d() => api.Axes3D(
      title: null,
      xlabel: 'x',
      ylabel: 'y',
      zlabel: 'z',
      grid: true,
      boxOn: false,
      view: const api.View3D(az: -37.5, el: 30),
      xLimits: const api.Limits(min: 0, max: 1),
      yLimits: const api.Limits(min: 0, max: 1),
      zLimits: const api.Limits(min: 0, max: 2),
    );

api.PlotFigure _surfaceFigure() => api.PlotFigure(
      figureId: BigInt.two,
      touchSeq: BigInt.two,
      spec: api.PlotSpec_Surface(
        x: Float64List.fromList([0, 1]),
        y: Float64List.fromList([0, 1]),
        z: [
          Float64List.fromList([0, 1]),
          Float64List.fromList([1, 2]),
        ],
        shading: api.Shading.flat,
        colormap: api.Colormap.parula,
        caxis: null,
        colorbar: false,
        vertexNormals: Float32List.fromList([0, 0, 1, 0, 0, 1, 0, 0, 1, 0, 0, 1]),
        axes: _axes3d(),
      ),
    );

class _FakeEngine implements EngineClient {

  // گام 5.1 — بازرس متغیرها: Fakeهای قدیمی workspace خالی می‌دهند
  @override
  Future<List<VarSummary>> workspaceVars() async => const [];

  @override
  Future<int> clearWorkspace() async => 0;
  @override
  Future<void> vfsRegister(String name, Uint8List bytes) async {}

  _FakeEngine(this.figures);

  final List<api.PlotFigure> figures;

  @override
  Future<api.EvalResult> evaluateLine(String code) async =>
      api.EvalResult(
        jobId: BigInt.one,
        consoleEvents: const [],
        plots: const [],
        closedFigures: frb.Uint64List(0),
        workspaceDelta: const api.WorkspaceDelta(changed: []),
        status: api.JobStatus.done,
        durationMs: BigInt.one,
        filesWritten: const [],
      );

  @override
  Future<List<api.PlotFigure>> getPlots() async => figures;

  @override
  Stream<api.ScriptEvent> runScript(String code) => const Stream.empty();

  @override
  Future<bool> cancelActive() async => false;
}

class _Harness extends StatelessWidget {
  const _Harness(this.figures);

  final List<api.PlotFigure> figures;

  @override
  Widget build(BuildContext context) {
    return ProviderScope(
      overrides: [
        engineProvider.overrideWithValue(_FakeEngine(figures)),
      ],
      child: MaterialApp(
        localizationsDelegates: AppLocalizations.localizationsDelegates,
        supportedLocales: AppLocalizations.supportedLocales,
        locale: const Locale('en'),
        home: const Scaffold(body: PlotsTab()),
      ),
    );
  }
}
