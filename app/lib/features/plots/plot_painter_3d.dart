import 'dart:math' as math;

import 'package:flutter/material.dart';

import '../../src/rust/api.dart' as api;
import 'plot_colormap.dart';
import 'plot_format.dart';
import 'plot_geometry.dart';
import 'plot_markers.dart';
import 'plot_palette.dart';
import 'plot_painter.dart' show PlotTheme;
import 'plot_text.dart';
import 'plot_ticks.dart';

// ---------------------------------------------------------------------------
// رندر پلار، سه‌بعدی (surf/mesh/plot3) و کانتور — الگوریتم گام 3.6/3.8
// (پورت mc_plot::pdf::project) با فونت/رنگ سبک متلب (تسک ۵۹).
// ---------------------------------------------------------------------------

/// مارکرهای یک سری پلار/دوبعدی — قطر از MarkerSize (pt) و رنگ لبه/رویه.
void paintSeriesMarkers(
  Canvas canvas,
  Iterable<Offset> points,
  SeriesGeom s,
) {
  for (final p in points) {
    drawPlotMarker(
      canvas,
      s.marker!,
      p,
      diameter: s.markerPx,
      edge: s.edgeColor,
      edgeWidth: s.markerEdgeWidth == null
          ? s.widthPx
          : s.markerEdgeWidth! * kPtToPx,
      face: s.markerFaceColor,
    );
  }
}

/// پلار — شبکهٔ حلقوی + ۸ ستون؛ x = θ (رادیان)، y = شعاع نرمال به rmax.
void paintPolar(
  Canvas canvas,
  Size size,
  PolarCellData cell,
  PlotTheme theme,
) {
  final center = Offset(size.width / 2, size.height / 2);
  final radius = math.min(size.width, size.height) / 2 - 34;
  final gridPaint = Paint()
    ..color = theme.grid
    ..style = PaintingStyle.stroke
    ..strokeWidth = theme.hairline;
  for (var ring = 1; ring <= 4; ring++) {
    canvas.drawCircle(center, radius * ring / 4, gridPaint);
  }
  for (var spoke = 0; spoke < 8; spoke++) {
    final a = spoke * math.pi / 4;
    canvas.drawLine(
      center,
      center + Offset(math.cos(a), math.sin(a)) * radius,
      gridPaint,
    );
  }
  var rMax = 0.0;
  for (final s in cell.series) {
    for (final y in s.y) {
      if (y.isFinite) rMax = math.max(rMax, y.abs());
    }
  }
  if (rMax <= 0) rMax = 1;
  for (final s in cell.series) {
    final paint = Paint()
      ..color = s.color
      ..style = PaintingStyle.stroke
      ..strokeWidth = s.widthPx
      ..strokeCap = StrokeCap.butt
      ..strokeJoin = StrokeJoin.round;
    final path = Path();
    final points = <Offset>[];
    var penDown = false;
    for (var i = 0; i < s.x.length; i++) {
      final theta = s.x[i];
      final r = s.y[i];
      if (!theta.isFinite || !r.isFinite) {
        penDown = false;
        continue;
      }
      final p = _polarPoint(center, radius, rMax, theta, r);
      points.add(p);
      if (!penDown) {
        path.moveTo(p.dx, p.dy);
        penDown = true;
      } else {
        path.lineTo(p.dx, p.dy);
      }
    }
    final pattern = s.dash;
    if (pattern == null) {
      canvas.drawPath(path, paint);
    } else if (pattern.isNotEmpty) {
      drawDashedPath(canvas, path, pattern, paint);
    }
    if (s.marker != null) paintSeriesMarkers(canvas, points, s);
  }
  TexText(formatG4(rMax), theme.tickStyle()).paint(
    canvas,
    Offset(center.dx + radius + 6, center.dy),
    hAlign: TextAlign.left,
    vAlign: VTextAlign.middle,
  );
}

Offset _polarPoint(
    Offset center, double radius, double rMax, double theta, double r) {
  final rr = r / rMax * radius;
  return center + Offset(math.cos(theta), math.sin(theta)) * rr;
}

/// خط‌چین دستی با PathMetrics — Canvas dash بومی ندارد.
void drawDashedPath(
  Canvas canvas,
  Path path,
  List<double> pattern,
  Paint paint,
) {
  for (final m in path.computeMetrics()) {
    var dist = 0.0;
    var on = true;
    var i = 0;
    while (dist < m.length) {
      final seg = pattern[i % pattern.length].clamp(0.5, 1000.0);
      final end = math.min(dist + seg, m.length);
      if (on) {
        canvas.drawPath(m.extractPath(dist, end), paint);
      }
      dist = end;
      on = !on;
      i++;
    }
  }
}

// ---------------------------------------------------------------------------
// سه‌بعدی
// ---------------------------------------------------------------------------

/// دامنهٔ z یک ماتریس (برای caxis خودکار رنگ‌نوار).
(double, double) zRangeOf(List<List<double>> z) {
  var lo = double.infinity, hi = double.negativeInfinity;
  for (final row in z) {
    for (final v in row) {
      if (!v.isFinite) continue;
      if (v < lo) lo = v;
      if (v > hi) hi = v;
    }
  }
  if (lo > hi) return (0, 1);
  return (lo, hi);
}

/// ناحیهٔ رسم سه‌بعدی: حاشیه + عنوان + نوار رنگ اختیاری.
Rect _rect3D(Size size, bool hasColorbar, bool hasTitle) {
  var left = 56.0, top = 16.0, right = 20.0, bottom = 40.0;
  if (hasTitle) top += 26;
  if (hasColorbar) right += 64;
  return Rect.fromLTWH(
    left,
    top,
    (size.width - left - right).clamp(40.0, size.width),
    (size.height - top - bottom).clamp(40.0, size.height),
  );
}

/// جعبهٔ مختصات سه‌بعدی (۱۲ یال مکعب نرمال‌شده) + برچسب‌ها.
void _paintBox3D(
  Canvas canvas,
  Rect rect,
  (double, double) view,
  Axes3DData axes,
  PlotTheme theme,
) {
  final edge = Paint()
    ..color = theme.axes
    ..style = PaintingStyle.stroke
    ..strokeWidth = theme.hairline;
  // رأس‌های مکعب [0,1]³
  Offset p3(double x, double y, double z) {
    final (sx, sy, d) = project3d(view.$1, view.$2, x, y, z);
    // مرکز‌چین و مقیاس ۰٫۸۶ برای جای‌گیری جعبه در مستطیل
    final cx = rect.left + (sx * 0.86 + 0.07) * rect.width;
    final cy = rect.bottom - (sy * 0.86 + 0.07) * rect.height;
    return Offset(cx, cy);
  }

  final corners = <List<double>>[
    [0, 0, 0], [1, 0, 0], [1, 1, 0], [0, 1, 0],
    [0, 0, 1], [1, 0, 1], [1, 1, 1], [0, 1, 1],
  ];
  const edges = [
    (0, 1), (1, 2), (2, 3), (3, 0), // کف
    (4, 5), (5, 6), (6, 7), (7, 4), // سقف
    (0, 4), (1, 5), (2, 6), (3, 7), // عمودی
  ];
  for (final (a, b) in edges) {
    final ca = corners[a], cb = corners[b];
    canvas.drawLine(p3(ca[0], ca[1], ca[2]), p3(cb[0], cb[1], cb[2]), edge);
  }
  // شبکهٔ دیوارهای عقب
  if (axes.grid) {
    final grid = Paint()
      ..color = theme.grid
      ..style = PaintingStyle.stroke
      ..strokeWidth = theme.hairline;
    for (var k = 1; k < 5; k++) {
      final t = k / 5;
      // دیوار z-x (y=0)
      canvas.drawLine(p3(t, 0, 0), p3(t, 0, 1), grid);
      canvas.drawLine(p3(0, 0, t), p3(1, 0, t), grid);
      // دیوار z-y (x=0)
      canvas.drawLine(p3(0, t, 0), p3(0, t, 1), grid);
      canvas.drawLine(p3(0, 0, t), p3(0, 1, t), grid);
    }
  }
  // برچسب‌ها — نزدیک وسط یال مربوطه
  final label = MatlabFont.style(11 * kPtToPx, color: theme.axes);
  void text(String? t, Offset pos) {
    if (t == null || t.isEmpty) return;
    TexText(t, label).paint(canvas, pos, vAlign: VTextAlign.top);
  }

  text(axes.xlabel, p3(0.5, 0, -0.06) + const Offset(-10, 4));
  text(axes.ylabel, p3(-0.02, 0.5, 0) + const Offset(-34, 0));
  text(axes.zlabel, p3(0, 1.02, 0.5) + const Offset(4, -6));
}

void paintSurface3D(
  Canvas canvas,
  Size size,
  SurfaceCellData cell,
  PlotTheme theme, {
  (double, double)? viewOverride,
}) {
  final view = viewOverride ?? cell.axes3d.view;
  final rect = _rect3D(size, cell.colorbar, cell.axes3d.title != null);
  _paintBox3D(canvas, rect, view, cell.axes3d, theme);

  final rows = cell.z.length;
  final cols = rows > 0 ? cell.z[0].length : 0;
  if (rows < 2 || cols < 2) return;

  // نرمال‌سازی داده به [0,1]³ (از حدود محور — همان Rust)
  final (xlo, xhi) = cell.axes3d.xLimits;
  final (ylo, yhi) = cell.axes3d.yLimits;
  final (zlo, zhi) = cell.axes3d.zLimits;
  final zSpan = (zhi - zlo) > 1e-12 ? (zhi - zlo) : 1.0;
  final caxis = cell.caxis ?? (zlo, zhi);
  final hasNormals = cell.vertexNormals.length >= rows * cols * 3;

  // پروجکشن همهٔ رأس‌ها
  final pts = List<Offset>.filled(rows * cols, Offset.zero);
  final depth = List<double>.filled(rows * cols, 0);
  for (var i = 0; i < rows; i++) {
    for (var j = 0; j < cols; j++) {
      final nx = (cell.x[j] - xlo) / ((xhi - xlo) > 1e-12 ? (xhi - xlo) : 1);
      final ny = (cell.y[i] - ylo) / ((yhi - ylo) > 1e-12 ? (yhi - ylo) : 1);
      final nz = (cell.z[i][j] - zlo) / zSpan;
      final (sx, sy, d) = project3d(view.$1, view.$2, nx, ny, nz);
      pts[i * cols + j] = Offset(
        rect.left + (sx * 0.86 + 0.07) * rect.width,
        rect.bottom - (sy * 0.86 + 0.07) * rect.height,
      );
      depth[i * cols + j] = d;
    }
  }

  // خانه‌ها بر عمق مرکز — دورها اول (الگوریتم نقاش)
  final quads = <(int, int, double)>[
    for (var i = 0; i < rows - 1; i++)
      for (var j = 0; j < cols - 1; j++)
        (i, j, depth[i * cols + j] + depth[(i + 1) * cols + j + 1]),
  ]..sort((a, b) => b.$3.compareTo(a.$3));

  final light = project3d(view.$1, view.$2, 0.5, 0.5, 2.0);
  final lightLen = math.sqrt(
    light.$1 * light.$1 + light.$2 * light.$2 + light.$3 * light.$3,
  );

  for (final (i, j, _) in quads) {
    final a = pts[i * cols + j];
    final b = pts[(i + 1) * cols + j];
    final c = pts[(i + 1) * cols + j + 1];
    final d = pts[i * cols + j + 1];
    final zc = (cell.z[i][j] +
            cell.z[i + 1][j] +
            cell.z[i][j + 1] +
            cell.z[i + 1][j + 1]) /
        4;

    if (!cell.isMesh) {
      // سایهٔ صاف: میانگین نرمال رأس‌ها → فضای دید → نقطه‌چین نور سرِ
      // دوربین؛ fallback نرمال (0,0,1) وقتی موتور نفرستاده (mesh)
      var shade = 1.0;
      if (hasNormals) {
        var nx = 0.0, ny = 0.0, nz = 0.0;
        for (final (vi, vj) in [(i, j), (i + 1, j), (i + 1, j + 1), (i, j + 1)]) {
          final base = (vi * cols + vj) * 3;
          nx += cell.vertexNormals[base];
          ny += cell.vertexNormals[base + 1];
          nz += cell.vertexNormals[base + 2];
        }
        final nLen = math.sqrt(nx * nx + ny * ny + nz * nz);
        if (nLen > 1e-9) {
          final rn = project3d(view.$1, view.$2, nx / nLen, ny / nLen, nz / nLen);
          final dot =
              (rn.$1 * light.$1 + rn.$2 * light.$2 + rn.$3 * light.$3) / lightLen;
          shade = 0.35 + 0.65 * math.max(0, dot);
        }
      }
      final base = sampleColormapZ(cell.colormap, zc, caxis);
      final face = Paint()
        ..color = Color.fromARGB(
          255,
          (base.red * shade).round().clamp(0, 255),
          (base.green * shade).round().clamp(0, 255),
          (base.blue * shade).round().clamp(0, 255),
        );
      final path = Path()
        ..moveTo(a.dx, a.dy)
        ..lineTo(b.dx, b.dy)
        ..lineTo(c.dx, c.dy)
        ..lineTo(d.dx, d.dy)
        ..close();
      canvas.drawPath(path, face);
      if (cell.shading == api.Shading.faceted) {
        canvas.drawPath(
          path,
          Paint()
            ..color = Colors.black.withOpacity(0.35)
            ..style = PaintingStyle.stroke
            ..strokeWidth = 0.5,
        );
      }
    } else {
      // mesh: سیم‌باف — یال‌های رنگی از z (وجه‌ها نامرئی)
      final wire = Paint()
        ..color = sampleColormapZ(cell.colormap, zc, caxis)
        ..style = PaintingStyle.stroke
        ..strokeWidth = 1;
      final path = Path()
        ..moveTo(a.dx, a.dy)
        ..lineTo(b.dx, b.dy)
        ..lineTo(c.dx, c.dy)
        ..lineTo(d.dx, d.dy)
        ..close();
      canvas.drawPath(path, wire);
    }
  }

  if (cell.colorbar) {
    paintColorbar(canvas, rect, cell.colormap, cell.caxis ?? (zlo, zhi), theme);
  }
  if (cell.axes3d.title case final t?) {
    _paintTitle3D(canvas, size, t);
  }
}

void paintPlot3(
  Canvas canvas,
  Size size,
  Plot3CellData cell,
  PlotTheme theme, {
  (double, double)? viewOverride,
}) {
  final view = viewOverride ?? cell.axes3d.view;
  final rect = _rect3D(size, false, cell.axes3d.title != null);
  _paintBox3D(canvas, rect, view, cell.axes3d, theme);

  final (xlo, xhi) = cell.axes3d.xLimits;
  final (ylo, yhi) = cell.axes3d.yLimits;
  final (zlo, zhi) = cell.axes3d.zLimits;
  Offset p3(double x, double y, double z) {
    final nx = (x - xlo) / ((xhi - xlo) > 1e-12 ? (xhi - xlo) : 1);
    final ny = (y - ylo) / ((yhi - ylo) > 1e-12 ? (yhi - ylo) : 1);
    final nz = (z - zlo) / ((zhi - zlo) > 1e-12 ? (zhi - zlo) : 1);
    final (sx, sy, _) = project3d(view.$1, view.$2, nx, ny, nz);
    return Offset(
      rect.left + (sx * 0.86 + 0.07) * rect.width,
      rect.bottom - (sy * 0.86 + 0.07) * rect.height,
    );
  }

  for (final s in cell.series) {
    final paint = Paint()
      ..color = s.color
      ..style = PaintingStyle.stroke
      ..strokeWidth = math.max(s.width * kPtToPx, 0.5)
      ..strokeCap = StrokeCap.butt;
    if (s.dash != null && s.dash!.isNotEmpty) {
      // خط‌چین پاره‌خطی — همان الگوی دوبعدی
      Offset? last;
      for (var k = 0; k < s.x.length; k++) {
        if (!s.x[k].isFinite || !s.y[k].isFinite || !s.z[k].isFinite) {
          last = null;
          continue;
        }
        final p = p3(s.x[k], s.y[k], s.z[k]);
        if (last != null) {
          drawDashedPath(
            canvas,
            Path()
              ..moveTo(last.dx, last.dy)
              ..lineTo(p.dx, p.dy),
            s.dash!,
            paint,
          );
        }
        last = p;
      }
    } else {
      var pen = false;
      var last = Offset.zero;
      for (var k = 0; k < s.x.length; k++) {
        if (!s.x[k].isFinite || !s.y[k].isFinite || !s.z[k].isFinite) {
          pen = false;
          continue;
        }
        final p = p3(s.x[k], s.y[k], s.z[k]);
        if (pen) canvas.drawLine(last, p, paint);
        last = p;
        pen = true;
      }
    }
  }
  if (cell.axes3d.title case final t?) {
    _paintTitle3D(canvas, size, t);
  }
}

void _paintTitle3D(Canvas canvas, Size size, String text) {
  final t = TexText(text, MatlabFont.style(11 * kPtToPx, bold: true, color: MatlabColors.title));
  t.paint(
    canvas,
    Offset(size.width / 2, 6),
    hAlign: TextAlign.center,
    vAlign: VTextAlign.top,
  );
}

// ---------------------------------------------------------------------------
// کانتور: پُرکردن نوار-سلولی + خطوط سطح marching squares
// ---------------------------------------------------------------------------

void paintContour(Canvas canvas, CellLayout layout, ContourCellData cell) {
  final rows = cell.z.length;
  final cols = rows > 0 ? cell.z[0].length : 0;
  if (rows < 2 || cols < 2) return;
  final caxis = cell.caxis ?? zRangeOf(cell.z);

  if (cell.filled) {
    for (var i = 0; i < rows - 1; i++) {
      for (var j = 0; j < cols - 1; j++) {
        final zc = (cell.z[i][j] +
                cell.z[i][j + 1] +
                cell.z[i + 1][j] +
                cell.z[i + 1][j + 1]) /
            4;
        final paint = Paint()..color = sampleColormapZ(cell.colormap, zc, caxis);
        final a = layout.dataToScreen(cell.x[j], cell.y[i]);
        final c = layout.dataToScreen(cell.x[j + 1], cell.y[i + 1]);
        canvas.drawRect(
          Rect.fromLTRB(math.min(a.dx, c.dx), math.min(a.dy, c.dy),
              math.max(a.dx, c.dx), math.max(a.dy, c.dy)),
          paint,
        );
      }
    }
  }

  // خطوط سطح — یک رنگ بر سطح، پاره‌خط‌های یکجا
  for (final level in cell.levels) {
    final t = caxis.$2 > caxis.$1
        ? (level - caxis.$1) / (caxis.$2 - caxis.$1)
        : 0.5;
    final paint = Paint()
      ..color = sampleColormap(cell.colormap, t)
      ..style = PaintingStyle.stroke
      ..strokeWidth = cell.filled ? 0.8 : 1.4;
    final path = Path();
    for (var i = 0; i < rows - 1; i++) {
      for (var j = 0; j < cols - 1; j++) {
        _marchingCell(
          layout,
          cell.x[j], cell.x[j + 1], cell.y[i], cell.y[i + 1],
          cell.z[i][j], cell.z[i][j + 1],
          cell.z[i + 1][j + 1], cell.z[i + 1][j],
          level, path,
        );
      }
    }
    canvas.drawPath(path, paint);
  }
}

/// یک خانهٔ دوبی‌خطی بر سطح L — پاره‌خط به path اضافه می‌شود.
void _marchingCell(
  CellLayout layout,
  double x0, double x1, double y0, double y1,
  double z00, double z10, double z11, double z01,
  double level,
  Path path,
) {
  double? lerp(double a, double b, double za, double zb) {
    if ((za < level && zb < level) || (za > level && zb > level)) return null;
    final t = (zb - za).abs() < 1e-15
        ? 0.5
        : ((level - za) / (zb - za)).clamp(0.0, 1.0);
    return a + t * (b - a);
  }

  final pts = <Offset>[
    if (lerp(x0, x1, z00, z10) case final x?)
      layout.dataToScreen(x, y0),
    if (lerp(y0, y1, z10, z11) case final y?)
      layout.dataToScreen(x1, y),
    if (lerp(x1, x0, z11, z01) case final x?)
      layout.dataToScreen(x, y1),
    if (lerp(y0, y1, z00, z01) case final y?)
      layout.dataToScreen(x0, y),
  ];
  // نقاط منطبق گوشه‌ای را یکی کن (برخورد سطح با رأس)
  final dedup = <Offset>[];
  for (final p in pts) {
    if (!dedup.any((q) => (q - p).distanceSquared < 1e-16)) dedup.add(p);
  }
  if (dedup.length == 2) {
    path
      ..moveTo(dedup[0].dx, dedup[0].dy)
      ..lineTo(dedup[1].dx, dedup[1].dy);
  }
}

/// نوار رنگ عمودی سمت راست + سه برچسب مقدار.
void paintColorbar(
  Canvas canvas,
  Rect plotRect,
  api.Colormap cm,
  (double, double) caxis,
  PlotTheme theme,
) {
  const steps = 64;
  final left = plotRect.right + 10;
  const width = 12.0;
  for (var k = 0; k < steps; k++) {
    final t = k / steps;
    final top = plotRect.bottom - (t + 1 / steps) * plotRect.height;
    final h = plotRect.height / steps + 0.6;
    canvas.drawRect(
      Rect.fromLTWH(left, top, width, h),
      Paint()..color = sampleColormap(cm, t),
    );
  }
  canvas.drawRect(
    Rect.fromLTWH(left, plotRect.top, width, plotRect.height),
    Paint()
      ..color = theme.axes
      ..style = PaintingStyle.stroke
      ..strokeWidth = theme.hairline,
  );
  final style = theme.tickStyle();
  for (final (t, v) in [
    (0.0, caxis.$1),
    (0.5, (caxis.$1 + caxis.$2) / 2),
    (1.0, caxis.$2),
  ]) {
    final label = TexText(formatShort(v), style);
    final y = plotRect.bottom - t * plotRect.height;
    label.paint(
      canvas,
      Offset(left + width + 5, y),
      hAlign: TextAlign.left,
      vAlign: VTextAlign.middle,
    );
  }
}
