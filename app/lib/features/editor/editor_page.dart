import 'package:flutter/material.dart';
import '../../state/plots_state.dart';
import 'package:flutter/services.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';

import '../../core/cds/cds_theme.dart';
import '../../core/cds/cds_tokens.dart';
import '../../core/icons/craft_icons.dart';
import '../../core/rust/engine_client.dart';
import '../../core/rust/engine_provider.dart';
import '../../core/fs/fs_service.dart';
import '../files/fs_errors.dart';
import '../../l10n/app_localizations.dart';
import '../console/console_widgets.dart';
import '../shell/app_shell.dart';
import 'matlab_highlight.dart';
import 'dart:convert' show utf8;

/// ادیتور پایه P1 (آیتم DoD #8 — سند ۰۹ §2):
/// - هایلایت سینتکس متلب (کلیدواژه/عدد/رشته/کامنت) با فونت مونو JetBrains
/// - دکمه Run: اجرای کل بافر روی موتور — تعریف‌های function فوراً ثبت و
///   فراخوانی‌پذیر می‌شوند (سمانتیک متلب §9)؛ گزاره‌های اسکریپت اجرا می‌شوند
/// - پنل خروجی با همان قرارداد کنسول (خط + کارت خطا + کپی)
/// - جزیره LTR همیشگی (سند ۰۶ بخش ۴ بند ۲) حتی در UI فارسی
class EditorPage extends ConsumerStatefulWidget {
  const EditorPage({super.key});

  @override
  ConsumerState<EditorPage> createState() => _EditorPageState();
}

/// یک سطر پنل خروجی ادیتور — مدل زبان‌خنثی.
sealed class EditorEntry {
  final String id;
  EditorEntry() : id = DateTime.now().microsecondsSinceEpoch.toString();
}

class TextEntry extends EditorEntry {
  TextEntry(this.text);
  final String text;
}

class ErrEntry extends EditorEntry {
  ErrEntry(this.error);
  final McError error;
}

class _EditorPageState extends ConsumerState<EditorPage> {
  late final MatlabCodeController _code;
  final _outputScroll = ScrollController();
  final _entries = <EditorEntry>[];
  bool _running = false;
  // وضعیت پیشرفت زنده (قرارداد v2 — ROADMAP 2.3)
  String? _stage;
  double? _progress;

  /// مسیر فایل بازشده از تب فایل‌ها — null یعنی بافر بدون فایل است
  /// (ذخیره = «ذخیره با نام»).
  String? _openPath;

  /// r11 — بافر تغییرناشده؟ فلگ dirty با نقطهٔ کنار مسیر و رنگ دکمهٔ
  /// سیو گفته می‌شود؛ پس از سیو موفق خاموش می‌شود. تغییرِ برنامه‌ایِ
  /// متن (بازکردن فایل) dirty نمی‌سازد — با _programmaticChange گارد.
  bool _dirty = false;
  bool _programmaticChange = false;

  @override
  void initState() {
    super.initState();
    _code = MatlabCodeController();
    // IndexedStack هر دو تب را زنده نگه می‌دارد (سند ۰۶ §5.1) — گوش دادن
    // به openFileNotifier امن است حتی وقتی تب فایل‌ها فعال است.
    openFileNotifier.addListener(_loadOpened);
    _code.addListener(_onCodeChanged);
  }

  @override
  void dispose() {
    openFileNotifier.removeListener(_loadOpened);
    _code.removeListener(_onCodeChanged);
    _code.dispose();
    _outputScroll.dispose();
    super.dispose();
  }

  void _onCodeChanged() {
    if (_programmaticChange || _dirty) return;
    setState(() => _dirty = true);
  }

  /// بازکردن فایل از تب فایل‌ها — خواندن از mc-fs و گذاشتن در بافر.
  Future<void> _loadOpened() async {
    final path = openFileNotifier.value;
    if (path == null || path == _openPath) return;
    final r = await ref.read(fsProvider).read(path);
    if (!mounted) return;
    if (r.error != null) {
      showFsError(context, r.error!);
      return;
    }
    _programmaticChange = true;
    setState(() {
      _openPath = path;
      _dirty = false;
      _code.text = r.text ?? '';
      _entries
        ..clear()
        ..add(TextEntry('>> $path'));
    });
    _programmaticChange = false;
  }

  /// ذخیره — مسیر باز داریم؟ همان؛ نه؟ «ذخیره با نام».
  Future<void> _save() async {
    if (_openPath == null) {
      await _saveAs();
      return;
    }
    final r = await ref.read(fsProvider).write(_openPath!, _code.text);
    final err = switch (r) {
      FsOpResult_Ok() => null,
      FsOpResult_Err(:final message) => message,
    };
    if (!mounted) return;
    if (err != null) {
      showFsError(context, err);
      return;
    }
    await _registerWithEngine(_openPath!);
    if (!mounted) return;
    setState(() => _dirty = false);
    ScaffoldMessenger.of(context).showSnackBar(
      SnackBar(content: Text(AppLocalizations.of(context)!.editorSaved)),
    );
  }

  Future<void> _saveAs() async {
    final l10n = AppLocalizations.of(context)!;
    final controller = TextEditingController(text: _openPath ?? '');
    final path = await showDialog<String>(
      context: context,
      builder: (ctx) => AlertDialog(
        title: Text(l10n.editorSave),
        content: TextField(
          controller: controller,
          autofocus: true,
          decoration: InputDecoration(helperText: l10n.editorSaveAsTitle),
        ),
        actions: [
          TextButton(
            onPressed: () => Navigator.pop(ctx),
            child: Text(l10n.filesCancel),
          ),
          FilledButton(
            onPressed: () => Navigator.pop(ctx, controller.text.trim()),
            child: Text(l10n.filesOk),
          ),
        ],
      ),
    );
    // کنترلر هم‌زمان با pop dispose نمی‌شود — انیمیشن خروج دیالوگ هنوز از
    // آن استفاده می‌کند (کرش used-after-disposed؛ یافتهٔ تست ویجت task61)
    if (path == null || path.isEmpty) return;
    // اسکریپت ادیتور همیشه .m است — پسوند جا افتاده می‌چسبد (قرارداد 3.7)
    var target = path;
    if (!target.toLowerCase().endsWith('.m')) target = '$target.m';
    final r = await ref.read(fsProvider).write(target, _code.text);
    final err = switch (r) {
      FsOpResult_Ok() => null,
      FsOpResult_Err(:final message) => message,
    };
    if (!mounted) return;
    if (err != null) {
      showFsError(context, err);
      return;
    }
    _programmaticChange = true;
    setState(() {
      _openPath = target;
      _dirty = false;
    });
    _programmaticChange = false;
    await _registerWithEngine(target);
    if (!mounted) return;
    ScaffoldMessenger.of(context).showSnackBar(
      SnackBar(content: Text(AppLocalizations.of(context)!.editorSaved)),
    );
  }

  Future<void> _run() async {
    final code = _code.text.trim();
    if (code.isEmpty || _running) return;
    setState(() {
      _running = true;
      _stage = null;
      _progress = null;
      _entries
        ..clear()
        ..add(TextEntry('>> run'));
    });
    HapticFeedback.lightImpact();

    try {
      // اجرای زندهٔ قرارداد v2 — همان مسیر کنسول (ROADMAP 2.3 task 3/4)
      final result = await collectLiveRun(
        ref.read(engineProvider).runScript(code),
        onProgress: (stage, percent) {
          if (mounted) {
            setState(() {
              _stage = stage;
              _progress = percent;
            });
          }
        },
        onCancelled: () {
          if (mounted) {
            setState(() {
              _stage = null;
              _progress = null;
            });
          }
        },
      );
      if (result == null) return; // جریان بدون Done — finally تمیز می‌کند
      // تسک ۵۹: push فوری شکل‌ها (plots + closedFigures) — تب نمودار
      // همان لحظهٔ Done به‌روز می‌شود و تازه‌ترین شکل را نشان می‌دهد.
      ref.read(plotsProvider.notifier).applyEvalResult(result);
      final fresh = <EditorEntry>[];
      for (final event in result.consoleEvents) {
        switch (event) {
          case ConsoleEvent_Print(:final text):
            if (text.isNotEmpty) fresh.add(TextEntry(text));
          case ConsoleEvent_Error(:final err):
            fresh.add(ErrEntry(err));
          case ConsoleEvent_Warning():
            break; // هشدارهای ساختاریافته در P2 (سند ۰۲ بخش ۳)
          case ConsoleEvent_ClearConsole():
            // `clc` (تسک ۶۰): خروجیِ پیش از آن در همین اجرا کنار گذاشته می‌شود
            fresh.clear();
        }
      }
      if (result.status == JobStatus.done) {
        HapticFeedback.mediumImpact();
      }
      if (!mounted) return;
      setState(() {
        _entries
          ..clear()
          ..addAll(fresh);
      });
    } catch (e) {
      // موتور بوت نشده (مثلاً بدون بیلد Rust) — پیام واضح، نه کرش (سند ۰۲ §3).
      if (!mounted) return;
      setState(() => _entries.add(TextEntry('engine unavailable: $e')));
    } finally {
      if (mounted) {
        setState(() {
          _running = false;
          _stage = null;
          _progress = null;
        });
      }
    }
  }

  /// دکمهٔ Stop پنل خروجی — لغو job فعال (سند ۰۲ §4؛ ROADMAP 2.3 task 4).
  Future<void> _stop() async {
    await ref.read(engineProvider).cancelActive();
  }

  /// ثبت در VFS موتور — `run('name.m')` در کنسول همان را می‌یابد (D-39).
  /// fs منبع حقیقت است؛ موتور در دسترس نیست؟ ذخیره معتبر می‌ماند و ثبت
  /// بعدی هنگام run خودکار می‌آید — استثنا به UI نشت نمی‌کند.
  Future<void> _registerWithEngine(String path) async {
    try {
      await ref.read(engineProvider).vfsRegister(
            path.split('/').last,
            Uint8List.fromList(utf8.encode(_code.text)),
          );
    } catch (_) {
      // بدون موتور هم فایل روی ریشه ذخیره شده است (fs مستقل از FRB)
    }
  }

  String _copyTextOf(EditorEntry e) => switch (e) {
        TextEntry(:final text) => text,
        ErrEntry(:final error) => error.messageEn,
      };

  Future<void> _copyToClipboard(String text) async {
    await Clipboard.setData(ClipboardData(text: text));
    if (!mounted) return;
    final l10n = AppLocalizations.of(context)!;
    ScaffoldMessenger.of(context).showSnackBar(
      SnackBar(content: Text(l10n.copiedToClipboard)),
    );
  }

  @override
  Widget build(BuildContext context) {
    final scheme = Theme.of(context).colorScheme;
    final l10n = AppLocalizations.of(context)!;

    return Column(
      children: [
        // نوار ابزار — Run accent بزرگ (هم‌خوان با کنسول، سند ۰۶ §6)
        SafeArea(
          bottom: false,
          child: Container(
            decoration: BoxDecoration(
              color: scheme.surface,
              border: Border(bottom: BorderSide(color: scheme.outline)),
            ),
            child: Padding(
              padding: const EdgeInsets.symmetric(
                horizontal: CdsDimens.gutterPortrait,
                vertical: 8,
              ),
              child: Row(
                children: [
                  Expanded(
                    child: _openPath == null
                        ? Text(
                            l10n.editorOutputTitle,
                            style: Theme.of(context)
                                .textTheme
                                .labelMedium
                                ?.copyWith(
                                  color: scheme.onSurfaceVariant,
                                ),
                          )
                        : Column(
                            crossAxisAlignment: CrossAxisAlignment.start,
                            children: [
                              Text(
                                l10n.editorOutputTitle,
                                style: Theme.of(context)
                                    .textTheme
                                    .labelMedium
                                    ?.copyWith(
                                      color: scheme.onSurfaceVariant,
                                    ),
                              ),
                              Directionality(
                                textDirection: TextDirection.ltr,
                                // r11 — نقطهٔ ذخیره‌نشده کنار مسیر: فلش
                                // بلافاصله پس از تایپ، خاموش پس از سیو.
                                child: Text(
                                  _dirty ? '● $_openPath' : _openPath!,
                                  maxLines: 1,
                                  overflow: TextOverflow.ellipsis,
                                  style: Theme.of(context)
                                      .textTheme
                                      .labelSmall
                                      ?.copyWith(
                                        color: scheme.primary,
                                        fontWeight: _dirty
                                            ? FontWeight.w600
                                            : null,
                                      ),
                                ),
                              ),
                            ],
                          ),
                  ),
                  CdsPressable(
                    onTap: _save,
                    child: Tooltip(
                      message: l10n.editorSaveTooltip,
                      child: Container(
                        width: 40,
                        height: 40,
                        decoration: BoxDecoration(
                          // r11 — dirty: قاب با رنگ primary تا فاصلهٔ
                          // «تغییردار/ذخیره‌شده» از دور هم دیده شود.
                          color: scheme.surfaceContainerHighest,
                          borderRadius:
                              BorderRadius.circular(CdsDimens.radiusSmall),
                          border: Border.all(
                            color: _dirty
                                ? scheme.primary
                                : scheme.outline,
                          ),
                        ),
                        child: CraftIcon(
                          CraftIcons.actionSave,
                          color: _dirty
                              ? scheme.primary
                              : scheme.onSurfaceVariant,
                        ),
                      ),
                    ),
                  ),
                  const SizedBox(width: 10),
                  CdsPressable(
                    onTap: () {
                      _code.clear();
                      setState(_entries.clear);
                    },
                    child: Tooltip(
                      message: l10n.editorClearTooltip,
                      child: Container(
                        width: 40,
                        height: 40,
                        decoration: BoxDecoration(
                          color: scheme.surfaceContainerHighest,
                          borderRadius:
                              BorderRadius.circular(CdsDimens.radiusSmall),
                          border: Border.all(color: scheme.outline),
                        ),
                        child: CraftIcon(
                          CraftIcons.actionClear,
                          color: scheme.onSurfaceVariant,
                        ),
                      ),
                    ),
                  ),
                  const SizedBox(width: 10),
                  CdsPressable(
                    onTap: _running ? _stop : _run,
                    child: Tooltip(
                      message: _running ? l10n.stopTooltip : l10n.runTooltip,
                      child: Container(
                        width: 44,
                        height: 44,
                        decoration: BoxDecoration(
                          color: _running ? scheme.error : scheme.primary,
                          borderRadius:
                              BorderRadius.circular(CdsDimens.radiusSmall),
                        ),
                        child: _running
                            ? CraftIcon(
                                CraftIcons.actionStop,
                                color: scheme.onError,
                              )
                            : CraftIcon(
                                CraftIcons.actionRun,
                                color: scheme.onPrimary,
                              ),
                      ),
                    ),
                  ),
                ],
              ),
            ),
          ),
        ),
        // نوار پیشرفت زنده (قرارداد v2) — فقط حین اجرا؛ مرحلهٔ فعال هم نمایش
        if (_running) ...[
          if (_stage != null)
            Padding(
              padding: const EdgeInsets.symmetric(
                horizontal: CdsDimens.gutterPortrait,
                vertical: 4,
              ),
              child: Align(
                alignment: Alignment.centerLeft,
                child: Text(
                  _stage!,
                  style: CdsTheme.monoStyle(color: scheme.onSurfaceVariant),
                ),
              ),
            ),
          LinearProgressIndicator(
            value: _progress,
            minHeight: 2,
            backgroundColor: scheme.surfaceContainerHighest,
            valueColor: AlwaysStoppedAnimation(scheme.primary),
          ),
        ],
        // ناحیه کد — جزیره LTR همیشگی
        Expanded(
          flex: 3,
          child: Container(
            width: double.infinity,
            color: scheme.surface,
            child: Directionality(
              textDirection: TextDirection.ltr,
              child: Padding(
                padding: const EdgeInsets.symmetric(
                  horizontal: CdsDimens.gutterPortrait,
                  vertical: 10,
                ),
                child: TextField(
                  controller: _code,
                  maxLines: null,
                  expands: true,
                  textAlignVertical: TextAlignVertical.top,
                  keyboardType: TextInputType.multiline,
                  style: CdsTheme.codeStyle(context),
                  cursorColor: scheme.primary,
                  decoration: InputDecoration(
                    hintText: l10n.editorHint,
                    hintStyle: CdsTheme.codeStyle(
                      context,
                      color: scheme.onSurfaceVariant,
                    ),
                    border: InputBorder.none,
                  ),
                ),
              ),
            ),
          ),
        ),
        // پنل خروجی — همان قرارداد بصری کنسول
        Expanded(
          flex: 2,
          child: Container(
            width: double.infinity,
            color: scheme.surfaceContainerLowest,
            child: Directionality(
              textDirection: TextDirection.ltr,
              child: _entries.isEmpty
                  ? Padding(
                      padding: const EdgeInsets.all(CdsDimens.gutterPortrait),
                      child: Text(
                        l10n.editorEmptyOutput,
                        style: CdsTheme.codeStyle(
                          context,
                          color: scheme.onSurfaceVariant,
                        ),
                      ),
                    )
                  // FB-2: انتخاب تم‌دار بخشی از خروجی + کپی همان بخش؛
                  // کپی کل خط با دکمه/long-press خط باقی می‌ماند.
                  : SelectionArea(
                      child: ListView.builder(
                        controller: _outputScroll,
                        padding: const EdgeInsets.symmetric(
                          horizontal: CdsDimens.gutterPortrait,
                          vertical: 10,
                        ),
                        itemCount: _entries.length,
                        itemBuilder: (context, i) {
                          final entry = _entries[i];
                          return switch (entry) {
                            TextEntry e => Text(
                                e.text,
                                style: CdsTheme.codeStyle(
                                  context,
                                  color: scheme.onSurface,
                                ),
                              ),
                            ErrEntry e => ErrorCard(
                                error: e.error,
                                onCopy: () =>
                                    _copyToClipboard(_copyTextOf(e)),
                              ),
                          };
                        },
                      ),
                    ),
            ),
          ),
        ),
      ],
    );
  }
}
