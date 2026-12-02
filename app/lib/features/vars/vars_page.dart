import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';

import '../../core/cds/cds_theme.dart';
import '../../core/cds/cds_tokens.dart';
import '../../core/icons/craft_icons.dart';
import '../../core/rust/engine_client.dart';
import '../../core/rust/engine_provider.dart';
import '../../l10n/app_localizations.dart';
import '../shell/app_shell.dart';
import '../../state/plots_state.dart';

/// تب متغیرها — بازرس فضای کار (گام 5.1 — سند ۰۶ §7.4):
/// - نوار فیلتر نام + دکمهٔ به‌روزرسانی و clear با تأیید
/// - کارت هر متغیر: نام mono + شکل `R×C` + کلاس بومی‌شده + پیش‌نمایش
///   (ماتریس کوچک: جدول ۳×۳؛ بردار: sparkline)
/// - شیت نمای جزئیات: گرید مجازی روی preview قرارداد (حداکثر ۲۵۶ مقدار
///   اولِ ستون‌به‌ستون)؛ برای ماتریس‌های بزرگ‌تر لیست مجازی همان پنجره +
///   یادداشت صداقت — نمای کامل ۱M سلولی با FFI بعدیِ P5 می‌آید (DoD P5)
/// - جزیرهٔ LTR همیشگی برای داده‌های ماتریسی (سند ۰۶ §4)
/// - مدل pull مثل نمودار: فعال‌شدن تب = workspaceVars (سند ۰۲ §7)
class VarsPage extends ConsumerStatefulWidget {
  const VarsPage({super.key});

  /// اندازهٔ تب متغیرها در شل — نقطهٔ اتصال مدل pull (سند ۰۲ §7).
  static const varsTabIndex = 3;

  @override
  ConsumerState<VarsPage> createState() => _VarsPageState();
}

class _VarsPageState extends ConsumerState<VarsPage> {
  List<VarSummary> _vars = const [];
  String _query = '';
  bool _loading = false;
  String? _error;

  @override
  void initState() {
    super.initState();
    // IndexedStack هر پنج صفحه را در شروع می‌سازد؛ اولین pull همین‌جاست.
    _reload();
  }

  Future<void> _reload() async {
    if (_loading) return;
    setState(() {
      _loading = true;
      _error = null;
    });
    try {
      final vars = await ref.read(engineProvider).workspaceVars();
      if (!mounted) return;
      setState(() {
        _vars = vars;
        _loading = false;
      });
    } catch (e) {
      // موتور بوت نشده — پیام واضح، نه کرش (سند ۰۲ §3)
      if (!mounted) return;
      setState(() {
        _error = e.toString();
        _loading = false;
      });
    }
  }

  Future<void> _clearAll() async {
    final l10n = AppLocalizations.of(context)!;
    final confirmed = await showDialog<bool>(
      context: context,
      builder: (context) => AlertDialog(
        title: Text(l10n.varsClearConfirmTitle),
        content: Text(l10n.varsClearConfirmText),
        actions: [
          TextButton(
            onPressed: () => Navigator.of(context).pop(false),
            child: Text(l10n.varsCancel),
          ),
          TextButton(
            onPressed: () => Navigator.of(context).pop(true),
            child: Text(l10n.varsClearConfirmYes),
          ),
        ],
      ),
    );
    if (confirmed != true) return;
    try {
      final count = await ref.read(engineProvider).clearWorkspace();
      if (!mounted) return;
      final l10n2 = AppLocalizations.of(context)!;
      ScaffoldMessenger.of(context).showSnackBar(
        SnackBar(content: Text(l10n2.varsClearedToast(count))),
      );
    } catch (e) {
      if (!mounted) return;
      setState(() => _error = e.toString());
    }
    await _reload();
  }

  List<VarSummary> get _filtered {
    final q = _query.trim().toLowerCase();
    if (q.isEmpty) return _vars;
    return _vars.where((v) => v.name.toLowerCase().contains(q)).toList();
  }

  @override
  Widget build(BuildContext context) {
    final scheme = Theme.of(context).colorScheme;
    final l10n = AppLocalizations.of(context)!;
    final vars = _filtered;

    // مدل pull سند ۰۲ §7: ورود به تب متغیرها = refresh (الگوی نمودار)
    ref.listen(activeTabProvider, (prev, tab) {
      if (prev != tab && tab == VarsPage.varsTabIndex) _reload();
    });

    return Column(
      children: [
        // نوار فیلتر/جست‌وجو + به‌روزرسانی + clear (سند ۰۶ §7.4)
        Padding(
          padding: const EdgeInsets.fromLTRB(
            CdsDimens.gutterPortrait, 12, CdsDimens.gutterPortrait, 8,
          ),
          child: Row(
            children: [
              Expanded(
                child: TextField(
                  onChanged: (v) => setState(() => _query = v),
                  decoration: InputDecoration(
                    hintText: l10n.varsSearchHint,
                    isDense: true,
                    prefixIcon: CraftIcon(
                      CraftIcons.actionSearch,
                      size: 20,
                      color: scheme.onSurfaceVariant,
                    ),
                  ),
                ),
              ),
              const SizedBox(width: 8),
              CdsPressable(
                onTap: _reload,
                child: Tooltip(
                  message: l10n.varsRefreshTooltip,
                  child: Container(
                    width: 40,
                    height: 40,
                    decoration: BoxDecoration(
                      borderRadius: BorderRadius.circular(
                        CdsDimens.radiusSmall,
                      ),
                    ),
                    child: _loading
                        ? const Padding(
                            padding: EdgeInsets.all(12),
                            child: CircularProgressIndicator(strokeWidth: 2),
                          )
                        : CraftIcon(
                            CraftIcons.actionRefresh,
                            color: scheme.onSurfaceVariant,
                          ),
                  ),
                ),
              ),
              const SizedBox(width: 4),
              CdsPressable(
                onTap: _vars.isEmpty ? null : _clearAll,
                child: Tooltip(
                  message: l10n.varsClearTooltip,
                  child: Container(
                    width: 40,
                    height: 40,
                    decoration: BoxDecoration(
                      borderRadius: BorderRadius.circular(
                        CdsDimens.radiusSmall,
                      ),
                    ),
                    child: CraftIcon(
                      CraftIcons.actionClear,
                      color: _vars.isEmpty
                          ? scheme.onSurfaceVariant.withOpacity(0.4)
                          : scheme.error,
                    ),
                  ),
                ),
              ),
            ],
          ),
        ),
        Expanded(
          child: _error != null
              ? _MessageState(message: l10n.varsEngineUnavailable)
              : vars.isEmpty
                  ? _EmptyVarsState(hasQuery: _query.trim().isNotEmpty)
                  : ListView.builder(
                      padding: const EdgeInsets.symmetric(
                        horizontal: CdsDimens.gutterPortrait,
                        vertical: 4,
                      ),
                      itemCount: vars.length,
                      itemBuilder: (context, i) => _VarCard(
                        variable: vars[i],
                        onOpen: () => _openDetail(vars[i]),
                      ),
                    ),
        ),
      ],
    );
  }

  /// شیت جزئیات — باز شدن از پایین ۲۵۰ms cubic(0.2,0,0,1) (سند ۰۶ §8).
  void _openDetail(VarSummary v) {
    showModalBottomSheet<void>(
      context: context,
      isScrollControlled: true,
      shape: const RoundedRectangleBorder(
        borderRadius: BorderRadius.vertical(
          top: Radius.circular(CdsDimens.radiusSheet),
        ),
      ),
      builder: (context) => _DetailSheet(variable: v),
    );
  }
}

/// کارت متغیر — همان قالب سند ۰۶ §7.4: `A  3×3  double` + پیش‌نمایش.
class _VarCard extends StatelessWidget {
  const _VarCard({required this.variable, required this.onOpen});

  final VarSummary variable;
  final VoidCallback onOpen;

  @override
  Widget build(BuildContext context) {
    final scheme = Theme.of(context).colorScheme;
    final l10n = AppLocalizations.of(context)!;
    final shape = variable.shape.length >= 2
        ? '${variable.shape[0]}×${variable.shape[1]}'
        : '1×1';
    final hasNumeric = variable.preview.isNotEmpty;
    final isVector = hasNumeric &&
        ((variable.shape[0] == 1) != (variable.shape[1] == 1));

    return CdsPressable(
      onTap: onOpen,
      child: Container(
        margin: const EdgeInsets.symmetric(vertical: 4),
        padding: const EdgeInsets.all(12),
        decoration: BoxDecoration(
          color: scheme.surfaceContainerHighest,
          borderRadius: BorderRadius.circular(CdsDimens.radiusSmall),
          border: Border.all(color: scheme.outline),
        ),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            Row(
              children: [
                Expanded(
                  // نام متغیر همیشه LTR mono — حتی در UI فارسی (سند ۰۶ §4)
                  child: Directionality(
                    textDirection: TextDirection.ltr,
                    child: Text(
                      variable.name,
                      style: CdsTheme.codeStyle(context),
                      overflow: TextOverflow.ellipsis,
                    ),
                  ),
                ),
                const SizedBox(width: 8),
                Directionality(
                  textDirection: TextDirection.ltr,
                  child: Container(
                    padding: const EdgeInsets.symmetric(
                      horizontal: 8,
                      vertical: 2,
                    ),
                    decoration: BoxDecoration(
                      color: scheme.surface,
                      borderRadius: BorderRadius.circular(
                        CdsDimens.radiusSmall,
                      ),
                    ),
                    child: Text(
                      shape,
                      style: CdsTheme.monoStyle(
                        size: 12,
                        color: scheme.onSurfaceVariant,
                      ),
                    ),
                  ),
                ),
              ],
            ),
            const SizedBox(height: 2),
            Text(
              _classLabel(variable.class_, l10n),
              style: Theme.of(context).textTheme.bodySmall?.copyWith(
                    color: scheme.onSurfaceVariant,
                  ),
            ),
            if (isVector) ...[
              const SizedBox(height: 8),
              // بردار → sparkline کوچک (سند ۰۶ §7.4)
              _Sparkline(values: variable.preview),
            ] else if (hasNumeric) ...[
              const SizedBox(height: 8),
              // ماتریس کوچک → جدول پیش‌نمایش تا ۳×۳
              _MiniTable(
                values: variable.preview,
                rows: variable.shape[0],
                cols: variable.shape[1],
              ),
            ],
          ],
        ),
      ),
    );
  }
}

/// برچسب بومی‌شدهٔ کلاس متلب — نام کلاس خام لاتین می‌ماند (جزیرهٔ LTR).
String _classLabel(String cls, AppLocalizations l10n) => switch (cls) {
      'double' => l10n.varsClassDouble,
      'char' => l10n.varsClassChar,
      'struct' => l10n.varsClassStruct,
      'sym' => l10n.varsClassSym,
      'cell' => l10n.varsClassCell,
      'function_handle' => l10n.varsClassFnHandle,
      _ => cls,
    };

/// قالب سلول به سبک format short متلب: ۵ رقم معنادار، حذف صفرهای انتهایی،
/// نماد علمی بیرون از بازه. فقط نمایش است — مقدار از قرارداد می‌آید.
String formatCell(double v) {
  if (v.isNaN) return 'NaN';
  if (v.isInfinite) return v > 0 ? 'Inf' : '-Inf';
  if (v == v.roundToDouble() && v.abs() < 1e15) {
    return v.toInt().toString();
  }
  final a = v.abs();
  if (a >= 1e5 || a < 1e-4) return v.toStringAsExponential(3);
  var s = v.toStringAsPrecision(5);
  if (s.contains('.')) {
    s = s.replaceFirst(RegExp(r'0+$'), '');
    s = s.replaceFirst(RegExp(r'\.$'), '');
  }
  return s;
}

/// جدول پیش‌نمایش کوچک کارت — حداکثر ۳×۳ از مقادیر ستون‌به‌ستون.
class _MiniTable extends StatelessWidget {
  const _MiniTable({
    required this.values,
    required this.rows,
    required this.cols,
  });

  final List<double> values;
  final int rows;
  final int cols;

  @override
  Widget build(BuildContext context) {
    final scheme = Theme.of(context).colorScheme;
    // گارد اندیس ستون‌به‌ستون: preview فقط پنجرهٔ اول داده است — برای
    // ماتریس بزرگ (مثلاً 10000×10000 با preview=256) فقط ستون‌های موجود
    // از همان پنجره نمایش داده می‌شوند، هرگز بیرون اندیس (تست گام 5.1).
    final firstCol = rows < values.length ? rows : values.length;
    final availCols =
        rows == 0 ? 0 : ((values.length + rows - 1) ~/ rows);
    final r = firstCol < 3 ? (firstCol < 1 ? 1 : firstCol) : 3;
    final cMax = cols < 3 ? cols : 3;
    final c = availCols < cMax ? (availCols < 1 ? 1 : availCols) : cMax;
    return Directionality(
      textDirection: TextDirection.ltr,
      child: Container(
        decoration: BoxDecoration(
          color: scheme.surface,
          borderRadius: BorderRadius.circular(CdsDimens.radiusSmall),
          border: Border.all(color: scheme.outline),
        ),
        padding: const EdgeInsets.symmetric(horizontal: 8, vertical: 4),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            for (var i = 0; i < r; i++)
              Padding(
                padding: const EdgeInsets.symmetric(vertical: 1),
                child: Row(
                  children: [
                    for (var j = 0; j < c; j++)
                      SizedBox(
                        // ستون‌به‌ستون: عنصر (i,j) در values[j*rows + i]
                        width: 72,
                        child: Text(
                          formatCell(values[j * rows + i]),
                          style: CdsTheme.monoStyle(
                            size: 12,
                            color: scheme.onSurface,
                          ),
                          overflow: TextOverflow.ellipsis,
                        ),
                      ),
                  ],
                ),
              ),
          ],
        ),
      ),
    );
  }
}

/// sparkline بردار — خط سادهٔ نرمال‌شده روی preview (سند ۰۶ §7.4).
class _Sparkline extends StatelessWidget {
  const _Sparkline({required this.values});

  final List<double> values;

  @override
  Widget build(BuildContext context) {
    final scheme = Theme.of(context).colorScheme;
    return Directionality(
      textDirection: TextDirection.ltr,
      child: Container(
        height: 28,
        width: double.infinity,
        decoration: BoxDecoration(
          color: scheme.surface,
          borderRadius: BorderRadius.circular(CdsDimens.radiusSmall),
          border: Border.all(color: scheme.outline),
        ),
        child: CustomPaint(
          painter: _SparklinePainter(
            values: values,
            color: scheme.primary,
          ),
        ),
      ),
    );
  }
}

class _SparklinePainter extends CustomPainter {
  const _SparklinePainter({required this.values, required this.color});

  final List<double> values;
  final Color color;

  @override
  void paint(Canvas canvas, Size size) {
    if (values.isEmpty) return;
    var lo = values.first;
    var hi = values.first;
    for (final v in values) {
      if (v < lo) lo = v;
      if (v > hi) hi = v;
    }
    final span = (hi - lo) <= 0 ? 1.0 : (hi - lo);
    final paint = Paint()
      ..color = color
      ..style = PaintingStyle.stroke
      ..strokeWidth = 1.5
      ..strokeCap = StrokeCap.round;
    final path = Path();
    for (var i = 0; i < values.length; i++) {
      final x = values.length == 1
          ? size.width / 2
          : size.width * i / (values.length - 1);
      final y = size.height - 3 - (size.height - 6) * (values[i] - lo) / span;
      i == 0 ? path.moveTo(x, y) : path.lineTo(x, y);
    }
    canvas.drawPath(path, paint);
  }

  @override
  bool shouldRepaint(covariant _SparklinePainter old) =>
      old.values.length != values.length || old.color != color;
}

/// شیت جزئیات — گرید مجازی؛ برای ماتریس‌های بزرگ‌تر از پنجرهٔ preview،
/// لیست مجازی همان پنجره با یادداشت صداقت (نمای کامل = گام بعدی P5).
class _DetailSheet extends StatelessWidget {
  const _DetailSheet({required this.variable});

  final VarSummary variable;

  @override
  Widget build(BuildContext context) {
    final scheme = Theme.of(context).colorScheme;
    final l10n = AppLocalizations.of(context)!;
    final rows = variable.shape.length >= 2 ? variable.shape[0] : 1;
    final cols = variable.shape.length >= 2 ? variable.shape[1] : 1;
    final numel = rows * cols;
    final preview = variable.preview;
    final hasNumeric = preview.isNotEmpty;
    final fitsGrid = hasNumeric && preview.length >= numel;

    return SafeArea(
      child: ConstrainedBox(
        constraints: BoxConstraints(
          maxHeight: MediaQuery.of(context).size.height * 0.7,
        ),
        child: Column(
          mainAxisSize: MainAxisSize.min,
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            Padding(
              padding: const EdgeInsets.fromLTRB(
                CdsDimens.gutterPortrait, 16, CdsDimens.gutterPortrait, 8,
              ),
              child: Column(
                crossAxisAlignment: CrossAxisAlignment.start,
                children: [
                  Directionality(
                    textDirection: TextDirection.ltr,
                    child: Text(
                      '${variable.name}  '
                      '$rows×$cols  ${variable.class_}',
                      style: CdsTheme.codeStyle(context),
                    ),
                  ),
                  const SizedBox(height: 4),
                  Text(
                    _classLabel(variable.class_, l10n),
                    style: Theme.of(context).textTheme.bodySmall?.copyWith(
                          color: scheme.onSurfaceVariant,
                        ),
                  ),
                ],
              ),
            ),
            const Divider(height: 1),
            Flexible(
              child: !hasNumeric
                  ? Padding(
                      padding: const EdgeInsets.all(
                        CdsDimens.gutterPortrait,
                      ),
                      child: Text(
                        l10n.varsNoPreviewNote,
                        style: Theme.of(context).textTheme.bodyMedium?.copyWith(
                              color: scheme.onSurfaceVariant,
                              height: 1.7,
                            ),
                      ),
                    )
                  : fitsGrid
                      ? _PreviewGrid(
                          values: preview,
                          rows: rows,
                          cols: cols,
                        )
                      : _PreviewWindow(
                          values: preview,
                          total: numel,
                        ),
            ),
          ],
        ),
      ),
    );
  }
}

/// گرید مجازی برای ماتریس‌های کامل‌شده در پنجرهٔ preview — ردیف‌ها lazy.
/// جزیرهٔ LTR همیشگی (سند ۰۶ §4)؛ عرض‌های ثابت سلول.
class _PreviewGrid extends StatelessWidget {
  const _PreviewGrid({
    required this.values,
    required this.rows,
    required this.cols,
  });

  final List<double> values;
  final int rows;
  final int cols;

  @override
  Widget build(BuildContext context) {
    final scheme = Theme.of(context).colorScheme;
    return Directionality(
      textDirection: TextDirection.ltr,
      child: SingleChildScrollView(
        // ماتریس پهن → اسکرول افقی داخل جزیره (هرگز کل صفحه)
        child: SingleChildScrollView(
          scrollDirection: Axis.horizontal,
          child: Container(
            constraints: BoxConstraints(
              minWidth: MediaQuery.of(context).size.width,
            ),
            padding: const EdgeInsets.all(12),
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                for (var i = 0; i < rows; i++)
                  Row(
                    children: [
                      for (var j = 0; j < cols; j++)
                        Container(
                          width: 76,
                          height: 26,
                          alignment: Alignment.centerLeft,
                          padding: const EdgeInsets.symmetric(horizontal: 6),
                          decoration: BoxDecoration(
                            border: Border(
                              right: BorderSide(
                                color: scheme.outline.withOpacity(0.4),
                                width: 0.5,
                              ),
                              bottom: BorderSide(
                                color: scheme.outline.withOpacity(0.4),
                                width: 0.5,
                              ),
                            ),
                          ),
                          child: Text(
                            formatCell(values[j * rows + i]),
                            style: CdsTheme.monoStyle(
                              size: 12,
                              color: scheme.onSurface,
                            ),
                            overflow: TextOverflow.ellipsis,
                          ),
                        ),
                    ],
                  ),
              ],
            ),
          ),
        ),
      ),
    );
  }
}

/// پنجرهٔ preview برای ماتریس‌های بزرگ — لیست مجازی مقادیر ستون‌به‌ستون
/// + یادداشت صداقت (نمای کامل با FFI بعدیِ P5).
class _PreviewWindow extends StatelessWidget {
  const _PreviewWindow({required this.values, required this.total});

  final List<double> values;
  final int total;

  @override
  Widget build(BuildContext context) {
    final scheme = Theme.of(context).colorScheme;
    final l10n = AppLocalizations.of(context)!;
    return Column(
      children: [
        Container(
          width: double.infinity,
          color: scheme.surfaceContainerHighest,
          padding: const EdgeInsets.symmetric(
            horizontal: CdsDimens.gutterPortrait,
            vertical: 6,
          ),
          child: Text(
            l10n.varsPreviewLimitedNote(values.length, total),
            style: Theme.of(context).textTheme.bodySmall?.copyWith(
                  color: scheme.onSurfaceVariant,
                ),
          ),
        ),
        Expanded(
          child: Directionality(
            textDirection: TextDirection.ltr,
            child: ListView.builder(
              padding: const EdgeInsets.symmetric(
                horizontal: CdsDimens.gutterPortrait,
                vertical: 4,
              ),
              // مجازی‌سازی: فقط ردیف‌های باز شوند ساخته می‌شوند
              itemCount: values.length,
              itemExtent: 26,
              itemBuilder: (context, i) => Row(
                children: [
                  SizedBox(
                    width: 48,
                    child: Text(
                      '$i',
                      style: CdsTheme.monoStyle(
                        size: 11,
                        color: scheme.onSurfaceVariant,
                      ),
                    ),
                  ),
                  Expanded(
                    child: Text(
                      formatCell(values[i]),
                      style: CdsTheme.monoStyle(
                        size: 12,
                        color: scheme.onSurface,
                      ),
                    ),
                  ),
                ],
              ),
            ),
          ),
        ),
      ],
    );
  }
}

/// حالت خالی — «خوش‌آمد عملی» سند ۰۶ بخش ۹؛ نه جدول خالی.
class _EmptyVarsState extends StatelessWidget {
  const _EmptyVarsState({required this.hasQuery});

  final bool hasQuery;

  @override
  Widget build(BuildContext context) {
    final scheme = Theme.of(context).colorScheme;
    final l10n = AppLocalizations.of(context)!;
    return Center(
      child: Padding(
        padding: const EdgeInsets.symmetric(
          horizontal: CdsDimens.gutterPortrait * 2,
        ),
        child: Column(
          mainAxisSize: MainAxisSize.min,
          children: [
            CraftIcon(
              CraftIcons.navVars,
              size: 40,
              color: scheme.onSurfaceVariant,
            ),
            const SizedBox(height: 10),
            Text(
              hasQuery ? l10n.varsNoMatchTitle : l10n.varsEmptyTitle,
              style: Theme.of(context)
                  .textTheme
                  .titleMedium
                  ?.copyWith(fontWeight: FontWeight.w700),
            ),
            const SizedBox(height: 6),
            Text(
              hasQuery ? l10n.varsSearchHint : l10n.varsEmptyHint,
              textAlign: TextAlign.center,
              style: Theme.of(context).textTheme.bodyMedium?.copyWith(
                    color: scheme.onSurfaceVariant,
                    height: 1.7,
                  ),
            ),
          ],
        ),
      ),
    );
  }
}

/// پیام عمومی (موتور در دسترس نیست و مشابه) — کارت ساده با آیکون info.
class _MessageState extends StatelessWidget {
  const _MessageState({required this.message});

  final String message;

  @override
  Widget build(BuildContext context) {
    final scheme = Theme.of(context).colorScheme;
    return Center(
      child: Padding(
        padding: const EdgeInsets.symmetric(
          horizontal: CdsDimens.gutterPortrait * 2,
        ),
        child: Row(
          mainAxisSize: MainAxisSize.min,
          children: [
            CraftIcon(
              CraftIcons.actionInfo,
              size: 22,
              color: scheme.onSurfaceVariant,
            ),
            const SizedBox(width: 10),
            Flexible(
              child: Text(
                message,
                style: Theme.of(context).textTheme.bodyMedium?.copyWith(
                      color: scheme.onSurfaceVariant,
                      height: 1.7,
                    ),
              ),
            ),
          ],
        ),
      ),
    );
  }
}
