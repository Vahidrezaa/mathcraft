import 'dart:math' as math;

import 'package:flutter/material.dart';

import '../../src/rust/api.dart' as api;

/// مارکرهای خط به سبک متلب: [diameter] قطر مارکر برحسب پیکسل منطقی
/// (MarkerSize برحسب pt × ۴/۳)، لبه با [edge]/[edgeWidth] و رویه با
/// [face] — null = توخالی (پیش‌فرض `plot`).
void drawPlotMarker(
  Canvas canvas,
  api.Marker marker,
  Offset p, {
  required double diameter,
  required Color edge,
  required double edgeWidth,
  Color? face,
}) {
  final r = diameter / 2;
  final stroke = Paint()
    ..color = edge
    ..style = PaintingStyle.stroke
    ..strokeWidth = edgeWidth
    ..strokeJoin = StrokeJoin.miter;
  final fill = Paint()..color = face ?? const Color(0x00000000);
  final filled = face != null;
  switch (marker) {
    case api.Marker.point:
      canvas.drawCircle(p, math.max(r * 0.45, 1.0), Paint()..color = edge);
    case api.Marker.circle:
      if (filled) canvas.drawCircle(p, r, fill);
      canvas.drawCircle(p, r, stroke);
    case api.Marker.square:
      final s = r * 1.6;
      final rect = Rect.fromCenter(center: p, width: s, height: s);
      if (filled) canvas.drawRect(rect, fill);
      canvas.drawRect(rect, stroke);
    case api.Marker.diamond:
      final path = Path()
        ..moveTo(p.dx, p.dy - r)
        ..lineTo(p.dx + r * 0.65, p.dy)
        ..lineTo(p.dx, p.dy + r)
        ..lineTo(p.dx - r * 0.65, p.dy)
        ..close();
      if (filled) canvas.drawPath(path, fill);
      canvas.drawPath(path, stroke);
    case api.Marker.cross:
      final k = r * 0.9;
      canvas.drawLine(Offset(p.dx - k, p.dy - k), Offset(p.dx + k, p.dy + k), stroke);
      canvas.drawLine(Offset(p.dx - k, p.dy + k), Offset(p.dx + k, p.dy - k), stroke);
    case api.Marker.plus:
      canvas.drawLine(Offset(p.dx - r, p.dy), Offset(p.dx + r, p.dy), stroke);
      canvas.drawLine(Offset(p.dx, p.dy - r), Offset(p.dx, p.dy + r), stroke);
    case api.Marker.star:
      for (var i = 0; i < 3; i++) {
        final a = i * math.pi / 3;
        final dx = math.cos(a) * r;
        final dy = math.sin(a) * r;
        canvas.drawLine(Offset(p.dx - dx, p.dy - dy),
            Offset(p.dx + dx, p.dy + dy), stroke);
      }
    case api.Marker.triangleUp:
      _triangle(canvas, p, r, up: true, stroke: stroke, fill: filled ? fill : null);
    case api.Marker.triangleDown:
      _triangle(canvas, p, r, up: false, stroke: stroke, fill: filled ? fill : null);
    case api.Marker.none:
      break;
  }
}

void _triangle(
  Canvas canvas,
  Offset p,
  double r, {
  required bool up,
  required Paint stroke,
  Paint? fill,
}) {
  // مثلث متعادل با ارتفاع r (مرکز = مرکز جرم مثلث)
  final tipY = up ? p.dy - r : p.dy + r;
  final baseY = up ? p.dy + r * 0.5 : p.dy - r * 0.5;
  final half = r * 0.87;
  final path = Path()
    ..moveTo(p.dx, tipY)
    ..lineTo(p.dx + half, baseY)
    ..lineTo(p.dx - half, baseY)
    ..close();
  if (fill != null) canvas.drawPath(path, fill);
  canvas.drawPath(path, stroke);
}
