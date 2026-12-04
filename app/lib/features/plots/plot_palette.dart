import 'package:flutter/material.dart';

import '../../src/rust/api.dart' as api;

/// حل رنگ قرارداد رسم در Dart — دو لایه (سند ۰۴ §8.4):
/// - `PlotColor_Palette(i)` = توکن پالت؛ resolve روی **ColorOrder پیش‌فرض
///   متلب** (۷ رنگ، سیکل — همان `mc_plot::palette::PALETTE`) با سیکل.
///   تا تسک ۵۹ پالت CDS بود؛ خروجی باید از متلب واقعی تشخیص‌ناپذیر باشد.
/// - `PlotColor_Rgba` = مقدار دقیق (رنگ نامی LineSpec متلب و سه‌تایی‌ها).
const List<Color> matlabColorOrder = <Color>[
  Color(0xFF0072BD), // [0 0.4470 0.7410]
  Color(0xFFD95319), // [0.8500 0.3250 0.0980]
  Color(0xFFEDB120), // [0.9290 0.6940 0.1250]
  Color(0xFF7E2F8E), // [0.4940 0.1840 0.5560]
  Color(0xFF77AC30), // [0.4660 0.6740 0.1880]
  Color(0xFF4DBEEE), // [0.3010 0.7450 0.9330]
  Color(0xFFA2142F), // [0.6350 0.0780 0.1840]
];

/// رنگ‌های ثابت محورهای متلب (پیش‌فرض‌های R2014b+).
abstract final class MatlabColors {
  /// `[0.15 0.15 0.15]` — خط محور، برچسب تیک، xlabel/ylabel، لبهٔ legend.
  static const Color axes = Color(0xFF262626);

  /// رنگ عنوان پیش‌فرض (`[0 0 0]`).
  static const Color title = Color(0xFF000000);

  /// پس‌زمینهٔ figure/legend (`[1 1 1]`).
  static const Color background = Color(0xFFFFFFFF);

  /// آلفای شبکه (`GridAlpha` پیش‌فرض).
  static const double gridAlpha = 0.15;

  /// `TickLength [0.01 0.025]` — کسر بلندترین ضلع جعبهٔ محور (تیک فرعی = نصف).
  static const double tickLength = 0.01;
}

Color resolvePlotColor(api.PlotColor color) {
  return switch (color) {
    api.PlotColor_Palette(:final field0) =>
      matlabColorOrder[field0 < 0 ? 0 : field0 % matlabColorOrder.length],
    api.PlotColor_Rgba(:final r, :final g, :final b, :final a) =>
        Color.fromARGB(a, r, g, b),
  };
}

/// الگوی خط‌چین برحسب پیکسل منطقی (پارتی `--`/`:`/`-.`؛ سند ۰۴ §8.4).
/// null = خط صاف؛ لیست خالی/نامرئی = بدون خط (فقط مارکر — `'b*'` متلب).
List<double>? dashPatternFor(api.DashStyle style) => switch (style) {
      api.DashStyle.solid => null,
      api.DashStyle.dashed => const [8, 4],
      api.DashStyle.dotted => const [2, 3],
      api.DashStyle.dashDot => const [8, 3, 2, 3],
      api.DashStyle.invisible => const [],
    };

/// آیا این استایل خط قابل‌کشیدن دارد؟ (Invisible = فقط مارکر)
bool hasLine(api.LineStyle style) => style.dash != api.DashStyle.invisible;
