import 'package:flutter/material.dart';

// ---------------------------------------------------------------------------
// متنِ سبک متلب (تسک ۵۹): متریک‌های pt→px، فونت محور، و زیرمجموعهٔ TeX
// ---------------------------------------------------------------------------
// متریک متلب برحسب point است و رندرر با پیکسل منطقی کار می‌کند: در نمایشگر
// ۹۶dpi هر pt برابر ۴/۳ px (اندازهٔ پیش‌فرض figure متلب ۵۶۰×۴۲۰ px هم از همین
//جا می‌آید).

/// pt → پیکسل منطقی (نمایشگر ۹۶dpi متلب).
const double kPtToPx = 4 / 3;

/// فونت پیش‌فرض محورهای متلب: Helvetica (اینجا MathCraft Sans — زیرمجموعهٔ
/// متریک‌سازگار Liberation Sans) با fallback فارسی برای عنوان‌های غیرلاتین.
abstract final class MatlabFont {
  static const String family = 'Helvetica';
  static const List<String> fallback = <String>['Vazirmatn'];

  static TextStyle style(
    double px, {
    Color? color,
    bool bold = false,
    bool italic = false,
    String? family,
  }) =>
      TextStyle(
        fontFamily: family ?? MatlabFont.family,
        fontFamilyFallback: fallback,
        fontSize: px,
        fontWeight: bold ? FontWeight.w700 : FontWeight.w400,
        fontStyle: italic ? FontStyle.italic : FontStyle.normal,
        color: color,
      );
}

/// یک قطعهٔ هم‌گانهٔ متن — `script` = ۰ معمولی، ۱ بالانویس (^)، −۱ زیرنویس (_).
class TexRun {
  const TexRun(this.text, {this.script = 0});
  final String text;
  final int script;
}

const Map<String, String> _kTexSymbols = {
  // یونانی کوچک
  'alpha': 'α', 'beta': 'β', 'gamma': 'γ', 'delta': 'δ', 'epsilon': 'ϵ',
  'zeta': 'ζ', 'eta': 'η', 'theta': 'θ', 'iota': 'ι', 'kappa': 'κ',
  'lambda': 'λ', 'mu': 'µ', 'nu': 'ν', 'xi': 'ξ', 'pi': 'π', 'rho': 'ρ',
  'sigma': 'σ', 'tau': 'τ', 'upsilon': 'υ', 'phi': 'φ', 'chi': 'χ',
  'psi': 'ψ', 'omega': 'ω',
  // یونانی بزرگ
  'Gamma': 'Γ', 'Delta': 'Δ', 'Theta': 'Θ', 'Lambda': 'Λ', 'Xi': 'Ξ',
  'Pi': 'Π', 'Sigma': 'Σ', 'Upsilon': 'Υ', 'Phi': 'Φ', 'Psi': 'Ψ',
  'Omega': 'Ω',
  // نمادها
  'pm': '±', 'mp': '∓', 'times': '×', 'cdot': '·', 'div': '÷',
  'ast': '∗', 'star': '⋆', 'circ': '∘', 'bullet': '•', 'degree': '°',
  'leq': '≤', 'geq': '≥', 'neq': '≠', 'approx': '≈', 'equiv': '≡',
  'sim': '∼', 'propto': '∝', 'll': '≪', 'gg': '≫', 'infty': '∞',
  'partial': '∂', 'nabla': '∇', 'forall': '∀', 'exists': '∃',
  'in': '∈', 'notin': '∉', 'ni': '∋', 'subset': '⊂', 'supset': '⊃',
  'subseteq': '⊆', 'supseteq': '⊇', 'emptyset': '∅', 'cup': '∪',
  'cap': '∩', 'wedge': '∧', 'vee': '∨', 'neg': '¬', 'land': '∧',
  'lor': '∨', 'perp': '⊥', 'parallel': '∥', 'mid': '|',
  'rightarrow': '→', 'to': '→', 'leftarrow': '←', 'leftrightarrow': '↔',
  'Rightarrow': '⇒', 'Leftarrow': '⇐', 'uparrow': '↑', 'downarrow': '↓',
  'sum': '∑', 'prod': '∏', 'int': '∫', 'oint': '∮', 'sqrt': '√',
  'surd': '√', 'angle': '∠', 'triangle': '∆', 'prime': '′',
  'ldots': '…', 'cdots': '⋯', 'dots': '…', 'Re': 'ℜ', 'Im': 'ℑ',
  'aleph': 'ℵ', 'hbar': 'ℏ', 'ell': 'ℓ', 'wp': '℘', 'langle': '⟨',
  'rangle': '⟩', 'lfloor': '⌊', 'rfloor': '⌋', 'lceil': '⌈', 'rceil': '⌉',
  'oplus': '⊕', 'otimes': '⊗', 'ominus': '⊖', 'oslash': '⊘',
  'quad': '\u2003', 'qquad': '\u2003\u2003',
};

String texSymbol(String name) {
  final direct = _kTexSymbols[name];
  if (direct != null) return direct;
  // \it, \bf, \rm و مشابه‌ها: فقط حذف می‌شوند (سبک‌کننده‌های TeX متلب)
  const modifiers = {'it', 'bf', 'rm', 'sl', 'tt', 'fontname'};
  if (modifiers.contains(name)) return '';
  // نویسهٔ تکی بعد از backslash (مثل \% \_ \{ \}) یا نام ناشناخته
  if (name.length == 1) return name;
  return name;
}

bool _isLetter(String c) =>
    (c.codeUnitAt(0) >= 0x61 && c.codeUnitAt(0) <= 0x7A) ||
    (c.codeUnitAt(0) >= 0x41 && c.codeUnitAt(0) <= 0x5A);

/// تجزیهٔ زیرمجموعهٔ TeX مفسر پیش‌فرض متلب (`^`/`_` با `{...}` یا یک
/// نشانه، و `\name` برای نمادها). متن بدون نشانه → یک قطعه.
List<TexRun> texRuns(String s) {
  final out = <TexRun>[];
  final buf = StringBuffer();

  void flush() {
    if (buf.isNotEmpty) {
      out.add(TexRun(buf.toString()));
      buf.clear();
    }
  }

  /// نشانهٔ بعد از `^`/`_` (براکت‌دار یا تکی) — ممکن است خودش TeX داشته باشد.
  (String, int) tokenAt(int j) {
    if (j < s.length && s[j] == '{') {
      var depth = 1;
      var k = j + 1;
      while (k < s.length && depth > 0) {
        if (s[k] == '{') depth++;
        if (s[k] == '}') depth--;
        if (depth > 0) k++;
      }
      return (s.substring(j + 1, k.clamp(0, s.length)), k < s.length ? k + 1 : s.length);
    }
    if (j < s.length && s[j] == '\\' && j + 1 < s.length) {
      var k = j + 1;
      if (_isLetter(s[k])) {
        while (k < s.length && _isLetter(s[k])) {
          k++;
        }
      } else {
        k++;
      }
      return (s.substring(j, k), k);
    }
    if (j < s.length) return (s.substring(j, j + 1), j + 1);
    return ('', j);
  }

  var i = 0;
  while (i < s.length) {
    final c = s[i];
    if (c == '\\' && i + 1 < s.length) {
      flush();
      var j = i + 1;
      if (_isLetter(s[j])) {
        while (j < s.length && _isLetter(s[j])) {
          j++;
        }
      } else {
        j++;
      }
      final sym = texSymbol(s.substring(i + 1, j));
      if (sym.isNotEmpty) out.add(TexRun(sym));
      i = j;
    } else if ((c == '^' || c == '_') && i + 1 < s.length) {
      flush();
      final script = c == '^' ? 1 : -1;
      final (token, next) = tokenAt(i + 1);
      for (final r in texRuns(token)) {
        out.add(TexRun(r.text, script: r.script == 0 ? script : r.script));
      }
      i = next;
    } else {
      buf.write(c);
      i++;
    }
  }
  flush();
  return out;
}

/// متن چیده‌شده با بالانویس/زیرنویس — اندازه‌گیری و نقاشی هم‌راستا.
class TexText {
  TexText(this.raw, this.style) {
    _lay();
  }

  final String raw;
  final TextStyle style;

  late final double width;
  late final double height;

  /// بالاترین نقطهٔ جعبهٔ متن نسبت به بالای خط مبنا (≤ ۰ برای بالانویس).
  late final double top;

  final List<(TexRun, TextPainter, double, double)> _placed = [];

  /// نسبت اندازه و جابه‌جایی بالانویس/زیرنویس (نزدیک به خروجی متلب).
  static const double _scriptScale = 0.72;
  static const double _supRise = 0.42;
  static const double _subDrop = 0.20;

  /// فاصلهٔ خط مبنا (alphabetic) از بالای جعبهٔ یک متن تک‌قطعه.
  static double _baselineOf(TextStyle style) {
    final tp = TextPainter(
      text: TextSpan(text: '0', style: style),
      textDirection: TextDirection.ltr,
    )..layout();
    return tp.computeDistanceToActualBaseline(TextBaseline.alphabetic);
  }

  void _lay() {
    final base = style.fontSize ?? 14.0;
    final baseTp = TextPainter(
      text: TextSpan(text: '0', style: style),
      textDirection: TextDirection.ltr,
    )..layout();
    final ascent =
        baseTp.computeDistanceToActualBaseline(TextBaseline.alphabetic);
    var x = 0.0;
    var topMost = 0.0;
    var bottomMost = baseTp.height;
    for (final run in texRuns(raw)) {
      if (run.text.isEmpty) continue;
      final scripted = run.script != 0;
      final tp = TextPainter(
        text: TextSpan(
          text: run.text,
          style: scripted
              ? style.copyWith(fontSize: base * _scriptScale)
              : style,
        ),
        textDirection: TextDirection.ltr,
      )..layout();
      final baseline = ascent + (scripted
          ? (run.script > 0 ? -_supRise : _subDrop) * base
          : 0.0);
      final top = baseline - tp.computeDistanceToActualBaseline(TextBaseline.alphabetic);
      _placed.add((run, tp, x, top));
      x += tp.width;
      if (top < topMost) topMost = top;
      if (top + tp.height > bottomMost) bottomMost = top + tp.height;
    }
    width = x;
    top = topMost;
    height = bottomMost - topMost;
  }

  /// نقاشی با لنگرگاه — تراز افقی/عمودی روی جعبهٔ کل متن.
  void paint(
    Canvas canvas,
    Offset anchor, {
    TextAlign hAlign = TextAlign.left,
    VTextAlign vAlign = VTextAlign.middle,
  }) {
    final dx = switch (hAlign) {
      TextAlign.center => anchor.dx - width / 2,
      TextAlign.right => anchor.dx - width,
      _ => anchor.dx,
    };
    final dy = switch (vAlign) {
      VTextAlign.top => anchor.dy - top,
      VTextAlign.bottom => anchor.dy - top - height,
      VTextAlign.baseline => anchor.dy - _baselineOffset,
      VTextAlign.middle => anchor.dy - top - height / 2,
    };
    for (final (_, tp, x, y) in _placed) {
      tp.paint(canvas, Offset(dx + x, dy + y));
    }
  }

  /// فاصلهٔ بالای جعبه تا خط مبنا (برای تراز baseline).
  late final double _baselineOffset = _placed.isEmpty
      ? 0.0
      : _baselineOf(style) - top;

  /// نقاشی چرخیدهٔ ۹۰ درجه پادساعتگرد (برچسب محور y) — لنگرگاه مرکز جعبه.
  void paintRotated(Canvas canvas, Offset center) {
    canvas.save();
    canvas.translate(center.dx, center.dy);
    canvas.rotate(-3.1415926535897932 / 2);
    paint(
      canvas,
      Offset.zero,
      hAlign: TextAlign.center,
      vAlign: VTextAlign.middle,
    );
    canvas.restore();
  }
}

/// تراز عمودی متن نسبت به لنگرگاه.
enum VTextAlign { top, middle, bottom, baseline }
