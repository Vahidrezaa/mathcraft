import 'package:flutter/material.dart';

import '../../src/rust/api.dart' as api;
import 'plot_geometry.dart';
import 'plot_painter.dart';

/// اندازهٔ پیش‌فرض figure متلب (۵۶۰×۴۲۰ پیکسل منطقی در نمایشگر ۹۶dpi).
const Size kMatlabFigureSize = Size(560, 420);

/// دید خانهٔ یک سلول (پلار/سه‌بعدی = دید بی‌معنا).
PlotViewport homeViewportOf(PlotCellData cell) {
  final axes = cell.axes;
  return axes == null ? PlotViewport.any : PlotViewport.home(axes);
}

/// رندر مستقل از ویجت — همان `PlotPainter` روی بوم دلخواه (خروجی PNG،
/// goldenها، پیش‌نمایش فهرست). تک‌سلول و شبکهٔ subplot.
void paintFigureSpec(
  Canvas canvas,
  Size size,
  api.PlotSpec spec, {
  Brightness brightness = Brightness.light,
}) {
  canvas.drawRect(
    Offset.zero & size,
    Paint()..color = PlotTheme.of(brightness).bg,
  );
  final spec2 = spec;
  if (spec2 is api.PlotSpec_Subplot) {
    const gap = 10.0;
    final rows = spec2.rows.clamp(1, 16);
    final cols = spec2.cols.clamp(1, 16);
    final cellW = (size.width - gap * (cols + 1)) / cols;
    final cellH = (size.height - gap * (rows + 1)) / rows;
    for (final c in spec2.cells) {
      final cell = cellDataFromSpec(c.spec);
      if (cell == null) continue;
      final origin = Offset(gap + c.col * (cellW + gap), gap + c.row * (cellH + gap));
      canvas.save();
      canvas.translate(origin.dx, origin.dy);
      PlotPainter(
        cell: cell,
        viewport: homeViewportOf(cell),
        brightness: brightness,
      ).paint(canvas, Size(cellW, cellH));
      canvas.restore();
    }
    return;
  }
  final cell = cellDataFromSpec(spec);
  if (cell == null) return;
  PlotPainter(
    cell: cell,
    viewport: homeViewportOf(cell),
    brightness: brightness,
  ).paint(canvas, size);
}
