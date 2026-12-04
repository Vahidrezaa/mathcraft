import 'dart:math' as math;

import '../../src/rust/api.dart' as api;
import 'plot_format.dart';

// ---------------------------------------------------------------------------
// تیک‌های متلب — آینهٔ Dart از `crates/mc-plot/src/ticks.rs` (تسک ۵۹)
// ---------------------------------------------------------------------------
// در نمای خانه رندرر تیک‌های موتور (خروجی اوراکل Octave — دقیقاً متلب) را
// می‌کشد؛ این پورت فقط برای دیدِ زوم/پن شدهاست که موتور آن را نمی‌بیند.
// همان دو قانون: گام تیک = `magform((hi-lo)/5)` با آستانه‌های √2/√10/√50،
// و توانِ بیرون‌کشیدهٔ برچسب‌ها (`×10^k`) وقتی بزرگ‌ترین |تیک| ≥ ۱۰⁴ یا
// کوچک‌ترین تیک غیرصفر < ۱۰⁻⁴.

/// نتیجهٔ مقیاس‌گذاری یک محور.
class AxisScale {
  const AxisScale({
    required this.limits,
    required this.major,
    required this.minor,
    this.exponent,
  });

  final (double, double) limits;
  final List<api.Tick> major;
  final List<double> minor;
  final int? exponent;
}

final Map<int, double> _pow10Cache = <int, double>{};

/// `10^k` دقیق (مثل جدول literal سمت Rust) — با parse رشته‌ای و کش.
double pow10(int k) {
  final cached = _pow10Cache[k];
  if (cached != null) return cached;
  if (k > 308) return double.infinity;
  if (k < -308) return 0.0;
  final v = double.parse('1e$k');
  _pow10Cache[k] = v;
  return v;
}

/// `floor(log10(x))` مقاوم در برابر خطای آخرین بیتِ log10 — اصلاح با
/// مقایسهٔ توان‌های ده (Dart log10 بومی ندارد و ln/ln10 روی توان‌های
/// دقیق ده خطا دارد).
int floorLog10(double x) {
  if (!x.isFinite || x <= 0) return 0;
  var e = (math.log(x) / math.ln10).floor();
  while (e > -307 && pow10(e) > x) {
    e--;
  }
  while (e < 307 && pow10(e + 1) <= x) {
    e++;
  }
  return e;
}

int _decadeCeil(double x) {
  final e = floorLog10(x);
  return pow10(e) == x ? e : e + 1;
}

/// `magform`: `(a, b)` با `x = a × 10^b` و `1 ≤ |a| < 10` — مثل منبع،
/// `floor(log10(|x|))` خام (بدون اصلاح مرز توان؛ بخشی از خروجی اوراکل).
(double, int) _magform(double x) {
  if (x == 0) return (0, 0);
  final b = (math.log(x.abs()) / math.ln10).floor();
  return (x / pow10(b), b);
}

/// گام تیک «زیبا» متلب (الگوریتم 463 ACM / Lewart) برای `[lo, hi]`.
double calcTickSep(double lo, double hi) {
  final (a, b) = _magform((hi - lo) / 5.0);
  final x = a < math.sqrt(2.0)
      ? 1.0
      : a < math.sqrt(10.0)
          ? 2.0
          : a < math.sqrt(50.0)
              ? 5.0
              : 10.0;
  return x * pow10(b);
}

/// تیک‌های فرعی: ۴ تا بین اصلی‌ها (۸ برای لگاریتمی) + ادامه تا مرزهای دید.
List<double> minorTicks(
  List<double> ticks,
  double loLim,
  double hiLim, {
  required bool log,
}) {
  final n = ticks.length;
  if (n < 2) return const [];
  final per = log ? 8 : 4;
  final div = per + 1.0;
  final multBelow = log ? ticks[1] / ticks[0] : 1.0;
  final multAbove = log ? ticks[n - 1] / ticks[n - 2] : 1.0;
  final dBelow = (ticks[1] - ticks[0]) / multBelow / div;
  final dAbove = (ticks[n - 1] - ticks[n - 2]) * multAbove / div;
  final nBelow = dBelow.isFinite && dBelow > 0
      ? ((ticks[0] - loLim) / dBelow).floor().clamp(0, 1000)
      : 0;
  final nAbove = dAbove.isFinite && dAbove > 0
      ? ((hiLim - ticks[n - 1]) / dAbove).floor().clamp(0, 1000)
      : 0;
  final out = <double>[
    for (var i = 0; i < nBelow; i++)
      ticks[0] - (nBelow - i) * dBelow,
  ];
  for (var i = 0; i < n - 1; i++) {
    final d = (ticks[i + 1] - ticks[i]) / div;
    for (var j = 0; j < per; j++) {
      out.add(ticks[i] + d * (j + 1.0));
    }
  }
  for (var i = 0; i < nAbove; i++) {
    out.add(ticks[n - 1] + (i + 1.0) * dAbove);
  }
  return out;
}

/// گذر ۲ برای محور خطی — حدود ثابت (`scale_for_limits` موتور: فقط تیک‌های
/// داخل بازه).
({(double, double) limits, List<double> ticks, List<double> minor})
    calcTicksLinear(double loLim, double hiLim) {
  var lo = loLim;
  var hi = hiLim;
  if (hi < lo) {
    final t = lo;
    lo = hi;
    hi = t;
  }
  final tickSep = calcTickSep(lo, hi);
  var i1 = (lo / tickSep).floorToDouble();
  var i2 = (hi / tickSep).ceilToDouble();
  if (i1 * tickSep < lo) i1 += 1;
  if (i2 * tickSep > hi && i2 > i1) i2 -= 1;
  final count = (i2 - i1 + 1).clamp(0.0, 4096.0).toInt();
  final ticks = <double>[
    for (var i = 0; i < count; i++) tickSep * (i + i1),
  ]..retainWhere((t) => t >= lo && t <= hi);
  final minor = minorTicks(ticks, loLim, hiLim, log: false);
  return (limits: (loLim, hiLim), ticks: ticks, minor: minor);
}

/// گذر ۲ برای محور لگاریتمی: اصلی هر دهه، فرعی ۸تایی؛ زیر یک دهه
/// فرعی‌های ۲..۹.
({(double, double) limits, List<double> ticks, List<double> minor})
    calcTicksLog(double loLim, double hiLim) {
  if (!(loLim > 0 && hiLim > 0 && loLim.isFinite && hiLim.isFinite)) {
    return (limits: (loLim, hiLim), ticks: const [], minor: const []);
  }
  var lo = loLim;
  var hi = hiLim;
  if (hi < lo) {
    final t = lo;
    lo = hi;
    hi = t;
  }
  final k1 = floorLog10(lo);
  final k2 = _decadeCeil(hi);
  final first = pow10(k1) < lo ? k1 + 1 : k1;
  var last = k2;
  if (pow10(k2) > hi && k2 > first) last = k2 - 1;
  final count = (last - first + 1).clamp(0, 4096);
  final ticks = <double>[
    for (var i = 0; i < count; i++) pow10(first + i),
  ]..retainWhere((t) => t >= lo && t <= hi);
  // فرعی‌ها بعداً تکمیل می‌شوند — نسخهٔ قابل‌تغییر (خروجی minorTicks برای
  // کمتر از دو اصلی `const []` است).
  final minor = <double>[
    ...minorTicks(ticks, loLim, hiLim, log: true),
  ];
  if (ticks.length < 2) {
    var k = floorLog10(lo);
    while (true) {
      for (var m = 2; m < 10; m++) {
        final v = m * pow10(k);
        if (v > lo && v < hi) minor.add(v);
      }
      k++;
      if (k > _decadeCeil(hi)) break;
    }
    minor.sort();
    // حذف تکراری‌های مجاور
    final dedup = <double>[];
    for (final v in minor) {
      if (dedup.isEmpty || dedup.last != v) dedup.add(v);
    }
    minor
      ..clear()
      ..addAll(dedup);
  }
  return (limits: (loLim, hiLim), ticks: ticks, minor: minor);
}

/// توان دهِ بیرون‌کشیده — قانون متلب (≥ ۱۰⁴ یا < ۱۰⁻⁴).
int? tickExponent(List<double> major) {
  var maxAbs = 0.0;
  for (final v in major) {
    if (v.abs() > maxAbs) maxAbs = v.abs();
  }
  var minAbs = double.infinity;
  for (final v in major) {
    if (v != 0 && v.abs() < minAbs) minAbs = v.abs();
  }
  if (maxAbs == 0 || !maxAbs.isFinite) return null;
  if (maxAbs >= 1e4 || minAbs < 1e-4) return floorLog10(maxAbs);
  return null;
}

/// قالب عدد متلب برای برچسب تیک: تا ۵ رقم معنادار، بدون نماد علمی،
/// بدون صفرهای بی‌معنا (گرد نیم‌به‌زوج مثل Rust).
String formatShort(double v) {
  if (v == 0) return '0';
  if (!v.isFinite) {
    if (v.isNaN) return 'NaN';
    return v > 0 ? 'Inf' : '-Inf';
  }
  final a = v.abs();
  final exp = floorLog10(a);
  final prec = 4 - exp;
  // toStringAsFixed تا ۲۰ رقم اعشار دارد؛ زیر آن از قالب دقت (۵ رقم
  // معنادار، گرد دقیق) استفاده و به اعشار ساده باز می‌کنیم.
  var fs = prec <= 20 ? fixedHalfEven(a, prec) : _expandPrecision(a);
  if (fs.contains('.')) {
    while (fs.endsWith('0')) {
      fs = fs.substring(0, fs.length - 1);
    }
    if (fs.endsWith('.')) fs = fs.substring(0, fs.length - 1);
  }
  return v < 0 ? '-$fs' : fs;
}

/// `toStringAsPrecision(5)` → اعشار ساده (بدون نماد علمی).
String _expandPrecision(double a) {
  final sci = a.toStringAsPrecision(5); // d.dddd e±x
  final eIdx = sci.indexOf('e');
  final exp = int.parse(sci.substring(eIdx + 1));
  final digits = sci.substring(0, eIdx).replaceAll('.', '');
  final sb = StringBuffer();
  if (exp >= 0) {
    sb.write(digits.substring(0, exp + 1));
    if (digits.length > exp + 1) {
      sb
        ..write('.')
        ..write(digits.substring(exp + 1));
    } else {
      sb.write('0' * (exp + 1 - digits.length));
    }
  } else {
    sb
      ..write('0.')
      ..write('0' * (-exp - 1))
      ..write(digits);
  }
  return sb.toString();
}

/// برچسب تیک‌های خطی (مانتیس با توان بیرون‌کشیده).
List<String> linearTickLabels(List<double> positions, int? exponent) => [
      for (final v in positions)
        formatShort(exponent == null ? v : v / pow10(exponent)),
    ];

/// تیک‌های اصلی + برچسب — خطی با توان احتمالی، لگاریتمی `10^{k}`.
List<api.Tick> labelTicks(List<double> positions, {required bool log}) {
  if (log) {
    return [
      for (final p in positions)
        api.Tick(position: p, label: '10^{${floorLog10(p)}}'),
    ];
  }
  final exp = tickExponent(positions);
  final labels = linearTickLabels(positions, exp);
  return [
    for (var i = 0; i < positions.length; i++)
      api.Tick(position: positions[i], label: labels[i]),
  ];
}

/// مقیاس برای حدود دید جاری (`scale_for_limits` موتور).
AxisScale scaleForLimits((double, double) lims, {required bool log}) {
  final r = log ? calcTicksLog(lims.$1, lims.$2) : calcTicksLinear(lims.$1, lims.$2);
  return AxisScale(
    limits: r.limits,
    major: labelTicks(r.ticks, log: log),
    minor: r.minor,
    exponent: log ? null : tickExponent(r.ticks),
  );
}
