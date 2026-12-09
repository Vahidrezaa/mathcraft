import 'dart:io' show Platform;

import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';

import '../../core/cds/cds_tokens.dart';
import '../../core/fs/fs_service.dart';
import '../../core/fs/manage_storage_permission.dart';
import '../../core/icons/craft_icons.dart';
import '../../l10n/app_localizations.dart';
import '../shell/app_shell.dart';
import '../../state/plots_state.dart';
import 'file_preview_page.dart';
import 'fs_errors.dart';

/// فایل‌منیجر داخلی (task61 — سند ۰۲ §۶):
/// - مرور مسیر منطقی (نسبی به ریشه کاربر) با breadcrumb جزیره LTR
/// - لمس پوشه = ورود؛ لمس فایل = بازکردن در ادیتور (openFileNotifier)
/// - r9 (بازطراحی انتخاب/کپی/جابه‌جایی): نگه‌داشتن = شروع انتخابِ چندگانه؛
///   نوار اکشن پایین (تغییرنام/مشخصات در انتخابِ تک‌موردی + کپی/جابه‌جایی/
///   حذف برای همه)؛ کپی/جابه‌جایی به‌جای تایپِ مسیر، حالت «انتخاب مقصد»
///   را باز می‌کند — کاربر آزادانه در درخت ناوبری می‌کند و در پوشهٔ
///   دلخواه «چسباندن اینجا» را می‌زند.
/// - همه‌ی عملیات از FsClient (قرارداد sandbox شده mc-fs)؛ هیچ fs خامی
///   در UI نیست و خطاها دوزبانه با fs_errors نشان داده می‌شوند.
class FilesPage extends ConsumerStatefulWidget {
  const FilesPage({super.key});

  @override
  ConsumerState<FilesPage> createState() => _FilesPageState();
}

class _FilesPageState extends ConsumerState<FilesPage> {
  String _dir = '';
  final _entries = <FsEntry>[];
  bool _truncated = false;
  String? _error;
  bool _loading = false;
  bool _firstLoad = true;

  /// r9 — حالت انتخاب چندگانه: کلید = e.path (یکتا در listing فعلی).
  /// خالی = حالت عادی. شروع با long-press روی یک مورد (همان مورد فوراً
  /// انتخاب می‌شود)؛ بعد لمس هر ردیف فقط تیک را برمی‌گرداند (نه open).
  final _selected = <String>{};

  /// r9 — حالت «انتخاب مقصد»: 'copy' | 'move' | null. کاربر آزادانه
  /// ناوبری می‌کند؛ نوار پایین دکمهٔ paste دارد. مقصد عملیات = _dir فعلی.
  /// انتخاب‌ها هنگام ناوبری حفظ می‌شوند (مسیرهای مطلق منطقی‌اند).
  String? _pickMode;


  @override
  void initState() {
    super.initState();
    _reload();
  }

  Future<void> _reload() async {
    setState(() => _loading = true);
    final r = await ref.read(fsProvider).list(_dir);
    if (!mounted) return;
    setState(() {
      _entries
        ..clear()
        ..addAll(r.listing.entries);
      _truncated = r.listing.truncated;
      _error = r.error;
      _loading = false;
    });
    // r8 — فقط اولین بار که listing با خطا خورد (ریشهٔ موتور با
    // files-اپِ پیش از مجوز مانده یا external هنوز فعال نیست):
    // کوشش فعال‌سازی + بارگذاری دوباره — نه نمایش خطای خشک. تکرار
    // نمی‌شود تا دوباره خطای واقعی رخ دهد (مثلاً پوشه پاک‌شده).
    if (r.error != null && _firstLoad) {
      _firstLoad = false;
      await ref.read(fsProvider).ensureExternalEnabled();
      if (!mounted) return;
      final r2 = await ref.read(fsProvider).list(_dir);
      setState(() {
        _entries
          ..clear()
          ..addAll(r2.listing.entries);
        _truncated = r2.listing.truncated;
        _error = r2.error;
        _loading = false;
      });
    }
  }

  /// یک عملیات نوشتنی: خطا → SnackBar دوزبانه؛ همیشه reload.
  Future<bool> _apply(FsOpResult r) async {
    final err = switch (r) {
      FsOpResult_Ok() => null,
      FsOpResult_Err(:final message) => message,
    };
    if (err != null && mounted) showFsError(context, err);
    await _reload();
    return err == null;
  }

  Future<String?> _askName(String title, String initial) async {
    final l10n = AppLocalizations.of(context)!;
    final controller = TextEditingController(text: initial);
    // r8 — مثالِ تارِ فیلد از نوع مدخل جدا است (بازخورد کاربر):
    // «my-projects» برای پوشه، «notes.m» برای فایل — قبلاً notes.m برای
    // هر دو بود که برای نام پوشه گمراه‌کننده بود.
    final hint = title == l10n.filesNewFolder
        ? l10n.filesNameHintFolder
        : l10n.filesNameHintFile;
    final result = await showDialog<String>(
      context: context,
      builder: (ctx) => AlertDialog(
        title: Text(title),
        content: TextField(
          controller: controller,
          autofocus: true,
          decoration: InputDecoration(hintText: hint),
        ),
        actions: [
          TextButton(
            onPressed: () => Navigator.pop(ctx),
            child: Text(AppLocalizations.of(ctx)!.filesCancel),
          ),
          FilledButton(
            onPressed: () => Navigator.pop(ctx, controller.text.trim()),
            child: Text(AppLocalizations.of(ctx)!.filesOk),
          ),
        ],
      ),
    );
    // کنترلر هم‌زمان با pop dispose نمی‌شود — انیمیشن خروج دیالوگ هنوز از
    // آن استفاده می‌کند (کرش used-after-disposed؛ یافتهٔ تست ویجت task61)
    return result;
  }

  String _join(String parent, String name) =>
      parent.isEmpty ? name : '$parent/$name';

  String _parentOf(String path) {
    final i = path.lastIndexOf('/');
    return i <= 0 ? '' : path.substring(0, i);
  }

  Future<void> _create(bool dir) async {
    final l10n = AppLocalizations.of(context)!;
    final name =
        await _askName(dir ? l10n.filesNewFolder : l10n.filesNewFile, '');
    if (name == null || name.isEmpty) return;
    await _apply(dir
        ? await ref.read(fsProvider).mkdir(_join(_dir, name))
        : await ref.read(fsProvider).createFile(_join(_dir, name)));
  }

  /// فایل → ادیتور (محتوا با fsRead خوانده و push می‌شود؛ ادیتور گوش می‌دهد).
  Future<void> _openInEditor(FsEntry e) async {
    final r = await ref.read(fsProvider).read(e.path);
    if (!mounted) return;
    if (r.error != null) {
      showFsError(context, r.error!);
      return;
    }
    HapticFeedback.lightImpact();
    openFileNotifier.value = e.path;
    // r11 — پرش به تب ادیتور (کامنت قبلی «فقط محتوا» تجربهٔ ناقص بود:
    // کاربر فایل را لمس می‌کند تا «بازش» ببیند، نه اعلان بماند).
    // Shell به activeTabProvider گوش می‌دهد و IndexedStack را می‌چرخاند.
    ref.read(activeTabProvider.notifier).state = kEditorTabIndex;
    ScaffoldMessenger.of(context).showSnackBar(
      SnackBar(content: Text(AppLocalizations.of(context)!.filesOpened)),
    );
  }

  Future<void> _rename(FsEntry e) async {
    final l10n = AppLocalizations.of(context)!;
    final to = await _askName(l10n.filesRename, e.name);
    if (to == null || to.isEmpty || to == e.name) return;
    await _apply(
        await ref.read(fsProvider).move(e.path, _join(_parentOf(e.path), to)));
  }

  // r9 — کپی/جابه‌جایی بازطراحی شدند (رفع طراحی بدِ «مسیر را تایپ کنید»):
  // long-press → انتخاب چندگانه → دکمهٔ کپی/جابه‌جایی در نوار پایین →
  // حالت «انتخاب مقصد»: کاربر آزادانه در درخت ناوبری می‌کند (ورود به پوشه‌ها،
  // breadcrumb، خانه) و در پوشهٔ دلخواه «چسباندن اینجا» را می‌زند.
  // انتخاب‌ها در طول ناوبری حفظ می‌شوند؛ مقصد = پوشهٔ جاری _dir.
  void _startPick(String mode) {
    if (_selected.isEmpty) return;
    HapticFeedback.selectionClick();
    setState(() => _pickMode = mode);
  }

  Future<void> _pasteHere() async {
    final mode = _pickMode;
    if (mode == null || _selected.isEmpty) return;
    final fs = ref.read(fsProvider);
    final dest = _dir; // مقصد = پوشهٔ جاری
    final picks = _selected.toList();
    // r11 — مدیریت تداخل نام: paste روی نام موجود در مقصد دیگر خطای
    // E7004 خام نمی‌دهد؛ خودکار «نام (n)» می‌شود (رفتار فایل‌منیجرهای
    // استاندارد). move به همان پوشهٔ فعلی = بی‌عمل (قبلاً خطا می‌داد).
    final taken = <String>{for (final e in _entries) e.name};
    var failed = 0;
    var lastErr = '';
    for (final p in picks) {
      final base = _baseName(p);
      if (mode == 'move' && _parentOf(p) == dest && taken.contains(base)) {
        continue; // جابه‌جایی در جای خودش — نه خطا، نه کپی تکراری
      }
      final name = _uniqueDestName(base, taken);
      taken.add(name);
      final to = _join(dest, name);
      final r = mode == 'copy'
          ? await fs.copy(p, to)
          : await fs.move(p, to);
      if (r is FsOpResult_Err) {
        failed++;
        lastErr = r.message;
      }
    }
    // r9 — پایان جریان: هر دو حالت (انتخاب و pick) پاک می‌شوند و
    // همان پوشهٔ مقصد reload می‌شود (ما همان‌جاییم).
    setState(() {
      _selected.clear();
      _pickMode = null;
    });
    await _reload();
    if (mounted && failed > 0) showFsError(context, lastErr);
  }

  /// r11 — نام یکتا در مقصد: اگر base آزاد است خودش؛ وگرنه «stem (n)ext»
  /// (مثل فایل‌منیجرهای دسکتاپ). نقطهٔ ابتدای نام (مثلاً .bashrc) ext
  /// حساب نمی‌شود.
  String _uniqueDestName(String base, Set<String> taken) {
    if (!taken.contains(base)) return base;
    final dot = base.lastIndexOf('.');
    final stem = dot > 0 ? base.substring(0, dot) : base;
    final ext = dot > 0 ? base.substring(dot) : '';
    for (var n = 1;; n++) {
      final cand = '$stem ($n)$ext';
      if (!taken.contains(cand)) return cand;
    }
  }

  // r11 — هویت بصری نوع فایل (سبک CDS: فقط آیکون‌های ست خودمان):
  // پوشه → navFiles؛ .m → کد؛ csv/tsv/tab → جدول؛ تصویر → تصویر؛
  // بقیه → سند عمومی. رنگ: پوشه primary، تصویر tertiary، بقیه خنثی.
  static const _imageExts = <String>{
    'png', 'jpg', 'jpeg', 'gif', 'webp', 'bmp',
  };

  CraftIconData _iconFor(FsEntry e) {
    if (e.isDir) return CraftIcons.navFiles;
    switch (e.ext.toLowerCase()) {
      case 'm':
        return CraftIcons.fileCode;
      case 'csv':
      case 'tsv':
      case 'tab':
        return CraftIcons.fileTable;
      default:
        return _imageExts.contains(e.ext.toLowerCase())
            ? CraftIcons.fileImage
            : CraftIcons.actionNewFile;
    }
  }

  Color _iconColorFor(FsEntry e, ColorScheme scheme) {
    if (e.isDir) return scheme.primary;
    if (_imageExts.contains(e.ext.toLowerCase())) return scheme.tertiary;
    return scheme.onSurfaceVariant;
  }

  /// زیرنویس فایل: «۱.۲ KB · ۲۰۲۶-۱۲-۰۸ ۱۴:۳۳» — اعداد LTR (دادهٔ فنی).
  String _fileMeta(FsEntry e) =>
      '${_fmtSize(e.size.toInt())} · ${_fmtDate(e.modified.toInt())}';

  static String _fmtSize(int bytes) {
    if (bytes < 1024) return '$bytes B';
    if (bytes < 1024 * 1024) {
      return '${(bytes / 1024).toStringAsFixed(1)} KB';
    }
    return '${(bytes / (1024 * 1024)).toStringAsFixed(1)} MB';
  }

  static String _fmtDate(int epochSec) {
    if (epochSec == 0) return '—';
    final d = DateTime.fromMillisecondsSinceEpoch(epochSec * 1000);
    String two(int v) => v.toString().padLeft(2, '0');
    return '${d.year}-${two(d.month)}-${two(d.day)} '
        '${two(d.hour)}:${two(d.minute)}';
  }

  String _baseName(String path) {
    final i = path.lastIndexOf('/');
    return i < 0 ? path : path.substring(i + 1);
  }

  /// r9 — خروج کامل از انتخاب (دکمهٔ انصراف/پاک‌کردن تیک‌ها): هم تیک‌ها
  /// و هم حالت pick می‌شوید — صفحه به حالت عادی برمی‌گردد.
  void _exitSelection() {
    setState(() {
      _selected.clear();
      _pickMode = null;
    });
  }

  Future<void> _deleteSelected() async {
    final l10n = AppLocalizations.of(context)!;
    if (_selected.isEmpty) return;
    final sure = await showDialog<bool>(
      context: context,
      builder: (ctx) => AlertDialog(
        title: Text(l10n.filesDeleteTitle),
        content: Text(l10n.filesDeleteConfirm(_selected.length.toString())),
        actions: [
          TextButton(
            onPressed: () => Navigator.pop(ctx, false),
            child: Text(AppLocalizations.of(ctx)!.filesCancel),
          ),
          FilledButton(
            onPressed: () => Navigator.pop(ctx, true),
            style: ButtonStyle(
              backgroundColor: WidgetStatePropertyAll(
                Theme.of(ctx).colorScheme.error,
              ),
            ),
            child: Text(AppLocalizations.of(ctx)!.filesDeleteTitle),
          ),
        ],
      ),
    );
    if (sure != true) return;
    final fs = ref.read(fsProvider);
    var failed = 0;
    var lastErr = '';
    for (final p in _selected.toList()) {
      final r = await fs.delete(p);
      if (r is FsOpResult_Err) {
        failed++;
        lastErr = r.message;
      }
    }
    setState(_selected.clear);
    await _reload();
    if (mounted && failed > 0) showFsError(context, lastErr);
  }

  Future<void> _properties(FsEntry e) async {
    final l10n = AppLocalizations.of(context)!;
    final kb = (e.size.toInt() / 1024).toStringAsFixed(1);
    await showDialog<void>(
      context: context,
      builder: (ctx) => AlertDialog(
        title: Text(e.name),
        content: Column(
          mainAxisSize: MainAxisSize.min,
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            Text('${l10n.filesPropPath}:'),
            Text(e.path),
            const SizedBox(height: 8),
            Text(
              '${l10n.filesPropType}: ${e.isDir ? l10n.filesPropFolder : (e.ext.isEmpty ? l10n.filesPropFile : e.ext)}',
            ),
            if (!e.isDir) ...[
              const SizedBox(height: 8),
              Text('${l10n.filesPropSize}: $kb KB'),
            ],
          ],
        ),
        actions: [
          TextButton(
            onPressed: () => Navigator.pop(ctx),
            child: Text(AppLocalizations.of(ctx)!.filesOk),
          ),
        ],
      ),
    );
  }

  Future<void> _openFolder(FsEntry e) async {
    HapticFeedback.selectionClick();
    setState(() {
      _dir = e.path;
      _entries.clear();
    });
    await _reload();
  }  /// r8 — از درون خودِ صفحهٔ فایل‌ها: پاپ‌آپ مجوز + فعال‌سازی بدون
  /// ری‌استارت (همان جریان دکمهٔ تنظیمات ذخیره‌سازی؛ دیگر کاربر مجبور
  /// نیست آنجا برود). idempotent — دکمه چند بار هم بی‌ضرر است.
  Future<void> _requestPermission() async {
    final perm = ref.read(manageStoragePermissionProvider);
    if (!await perm.isGranted()) {
      await perm.request();
    }
    await _apply(await ref.read(fsProvider).ensureExternalEnabled());
  }

  void _goHome() {
    setState(() {
      _dir = '';
      _entries.clear();
    });
    _reload();
  }

  @override
  Widget build(BuildContext context) {
    final scheme = Theme.of(context).colorScheme;
    final l10n = AppLocalizations.of(context)!;

    return Column(
      children: [
        // نوار مسیر + ساخت پوشه/فایل — breadcrumb جزیره LTR است (مسیرها
        // همیشه LTR، سند ۰۶ §4.2) ولی دکمه‌ها با جهت UI می‌مانند.
        SafeArea(
          bottom: false,
          child: Container(
            decoration: BoxDecoration(
              color: scheme.surface,
              border: Border(bottom: BorderSide(color: scheme.outline)),
            ),
            child: Row(
              children: [
                Expanded(
                  child: Directionality(
                    textDirection: TextDirection.ltr,
                    child: SingleChildScrollView(
                      scrollDirection: Axis.horizontal,
                      reverse: true,
                      padding: const EdgeInsets.symmetric(
                        horizontal: CdsDimens.gutterPortrait / 2,
                      ),
                      child: Row(
                        children: [
                          _Crumb(label: l10n.filesHome, onTap: _goHome),
                          for (var i = 0; i < _segments().length; i++)
                            Row(
                              children: [
                                Text(
                                  ' / ',
                                  style: TextStyle(
                                    color: scheme.onSurfaceVariant,
                                    fontSize: 12,
                                  ),
                                ),
                                _Crumb(
                                  label: _segments()[i],
                                  onTap: () => _jumpTo(i),
                                ),
                              ],
                            ),
                        ],
                      ),
                    ),
                  ),
                ),
                _ToolbarButton(
                  icon: CraftIcons.actionNewFolder,
                  tooltip: l10n.filesNewFolder,
                  onTap: () => _create(true),
                ),
                const SizedBox(width: 8),
                _ToolbarButton(
                  icon: CraftIcons.actionNewFile,
                  tooltip: l10n.filesNewFile,
                  onTap: () => _create(false),
                ),
                const SizedBox(width: 8),
              ],
            ),
          ),
        ),
        Expanded(
          child: _loading
              ? const Center(child: CircularProgressIndicator())
              : _error != null
                  ? _ErrorPane(
                      error: _error!,
                      onRetry: () => _reload(),
                      onPermission: isAndroidForUi() ? _requestPermission : null,
                    )
                  : _entries.isEmpty
                      ? _EmptyState(
                          onNewFolder: () => _create(true),
                          onNewFile: () => _create(false),
                        )
                      : ListView.builder(
                          itemCount: _entries.length + (_truncated ? 1 : 0),
                          itemBuilder: (context, i) {
                            if (_truncated && i == _entries.length) {
                              return Padding(
                                padding: const EdgeInsets.all(12),
                                child: Text(
                                  l10n.filesTruncated,
                                  textAlign: TextAlign.center,
                                  style: TextStyle(
                                    color: scheme.onSurfaceVariant,
                                  ),
                                ),
                              );
                            }
                            final e = _entries[i];
                            final picked = _selected.contains(e.path);
                            // r9 — در حالت انتخاب، لمس = تیک (نه open)؛ ولی
                            // در حالت «انتخاب مقصد» (pickMode) پوشه‌ها همچنان
                            // با لمس باز می‌شوند — ناوبریِ آزاد کاربر تا
                            // مقصد (خواستهٔ صریح r9)؛ فایل‌ها تیک می‌خورند.
                            final inSelect = _selected.isNotEmpty;
                            return ListTile(
                              leading: inSelect
                                  ? _SelectTick(
                                      on: picked,
                                      dim: e.isDir ? scheme.primary : null,
                                    )
                                  : CraftIcon(
                                      _iconFor(e),
                                      size: 22,
                                      color: _iconColorFor(e, scheme),
                                    ),
                              title: Text(e.name),
                              // r11 — زیرنویس کارآمد به‌جای تکرار مسیر
                              // (مسیر از breadcrumb پیداست): حجم + تاریخ
                              // ویرایش (مدخل FsEntry همان DTO موتور).
                              subtitle: e.isDir
                                  ? null
                                  : Directionality(
                                      textDirection: TextDirection.ltr,
                                      child: Text(
                                        _fileMeta(e),
                                        maxLines: 1,
                                        overflow: TextOverflow.ellipsis,
                                        style: TextStyle(
                                          fontSize: 11,
                                          color: scheme.onSurfaceVariant,
                                        ),
                                      ),
                                    ),
                              tileColor: picked
                                  ? scheme.secondaryContainer
                                  : null,
                              onTap: (inSelect && (_pickMode == null || !e.isDir))
                                  ? () => _toggle(e.path)
                                  : (e.isDir
                                      ? () => _openFolder(e)
                                      : () => _openInEditor(e)),
                              onLongPress: inSelect
                                  ? () => _toggle(e.path)
                                  : () => _beginSelect(e.path),
                            );
                          },
                        ),
        ),
        // r9 — نوار پایین: در حالت انتخاب چندگانه، اکشن‌ها؛ در حالت
        // «انتخاب مقصد» (کپی/جابه‌جایی)، دکمهٔ paste + انصراف. در حالت
        // عادی هیچ نوار نیست (جای صفحه خالی نمی‌ماند). ردیف «تک‌انتخابی»
        // دسترسی به تغییرنام/مشخصات/پیش‌نمایش برای یک مدخل را می‌دهد.
        if (_selected.isNotEmpty)
          _SelectionBar(
            count: _selected.length,
            pickMode: _pickMode,
            onCopy: () => _startPick('copy'),
            onMove: () => _startPick('move'),
            onDelete: _deleteSelected,
            onClear: _exitSelection,
            onPaste: _pasteHere,
            onNewFolder: _pickMode != null ? () => _create(true) : null,
            singleEntry: _selected.length == 1 ? _singleSelected() : null,
            onRename: _renameSelected,
            onProperties: _propertiesSelected,
            onPreview: _previewSelected,
            onSelectAll: _selectAll,
          ),
      ],
    );
  }

  /// r9 — شروع انتخاب چندگانه: long-press روی یک مورد (حالت عادی) همان
  /// را تیک می‌زند و نوار اکشن پایین باز می‌شود (haptic متوسط).
  void _beginSelect(String path) {
    HapticFeedback.mediumImpact();
    setState(() => _selected.add(path));
  }

  void _toggle(String path) {
    HapticFeedback.selectionClick();
    setState(() {
      if (!_selected.remove(path)) {
        _selected.add(path);
      }
      if (_selected.isEmpty) _pickMode = null;
    });
  }

  /// r9 — مدخلِ تک‌انتخابِ فعلی (برای تغییر نام/مشخصات در نوار).
  FsEntry? _singleSelected() {
    if (_selected.length != 1) return null;
    for (final e in _entries) {
      if (e.path == _selected.first) return e;
    }
    return null;
  }

  Future<void> _renameSelected() async {
    final e = _singleSelected();
    if (e != null) await _rename(e);
  }

  Future<void> _propertiesSelected() async {
    final e = _singleSelected();
    if (e != null) await _properties(e);
  }

  /// r10 — پیش‌نمایش فقط‌خواندنی (متن/CSV/تصویر/هگز) بدون ورود به ادیتور.
  Future<void> _previewSelected() async {
    final e = _singleSelected();
    if (e == null) return;
    setState(_exitSelection);
    await Navigator.of(context).push(
      MaterialPageRoute<void>(
        builder: (_) => FilePreviewPage(entry: e),
      ),
    );
  }

  /// r10 — انتخاب همهٔ مدخل‌های پوشهٔ جاری (فقط در حالت انتخاب؛
  /// capped به همان ۵۰۰ مدخلِ نمایش‌داده‌شده — _entries).
  void _selectAll() {
    if (_entries.isEmpty) return;
    HapticFeedback.selectionClick();
    setState(() => _selected.addAll(_entries.map((e) => e.path)));
  }

  List<String> _segments() => _dir.isEmpty ? const [] : _dir.split('/');

  /// پرش breadcrumb به سطح i (۰ = نخستین پوشه زیر ریشه).
  void _jumpTo(int index) {
    setState(() {
      _dir = _segments().sublist(0, index + 1).join('/');
      _entries.clear();
    });
    _reload();
  }
}

/// r9 — نوار پایین حالت انتخاب چندگانه. دو چهره دارد:
/// - حالت عادیِ انتخاب: تعداد + کپی/جابه‌جایی/حذف + پاک‌کردن انتخاب.
/// - حالت «انتخاب مقصد» (pickMode): پیام راهنما + «چسباندن اینجا»
///   (عملیات واقعی) + انصراف. جریان paste: کاربر آزادانه ناوبری
///   می‌کند و در پوشهٔ دلخواه paste را می‌زند.
class _SelectionBar extends StatelessWidget {
  const _SelectionBar({
    required this.count,
    required this.pickMode,
    required this.onCopy,
    required this.onMove,
    required this.onDelete,
    required this.onClear,
    required this.onPaste,
    this.onNewFolder,
    this.singleEntry,
    this.onRename,
    this.onProperties,
    this.onPreview,
    this.onSelectAll,
  });

  final int count;
  final String? pickMode;
  final VoidCallback onCopy;
  final VoidCallback onMove;
  final VoidCallback onDelete;
  final VoidCallback onClear;
  final VoidCallback onPaste;

  /// r10 — ساخت پوشهٔ جدید در حین حالت paste (کلیپ‌بورد باز می‌ماند؛
  /// کاربر پوشه می‌سازد، واردش می‌شود، بعد paste).
  final VoidCallback? onNewFolder;
  final FsEntry? singleEntry;
  final VoidCallback? onRename;
  final VoidCallback? onProperties;

  /// r10 — پیش‌نمایش فقط‌خواندنی تک‌موردی (متن/CSV/تصویر/هگز).
  final VoidCallback? onPreview;

  /// r10 — انتخاب همهٔ مدخل‌های پوشهٔ جاری.
  final VoidCallback? onSelectAll;

  @override
  Widget build(BuildContext context) {
    final scheme = Theme.of(context).colorScheme;
    final l10n = AppLocalizations.of(context)!;
    final isMove = pickMode == 'move';
    return SafeArea(
      top: false,
      child: Container(
        decoration: BoxDecoration(
          color: scheme.surface,
          border: Border(top: BorderSide(color: scheme.outline)),
        ),
        padding: const EdgeInsets.symmetric(
          horizontal: CdsDimens.gutterPortrait / 2,
          vertical: 8,
        ),
        child: Column(
          mainAxisSize: MainAxisSize.min,
          children: [
            if (pickMode != null)
              Padding(
                padding: const EdgeInsets.only(bottom: 8),
                child: Text(
                  isMove ? l10n.filesMoveModeTitle : l10n.filesCopyModeTitle,
                  style: Theme.of(context).textTheme.bodyMedium?.copyWith(
                        color: scheme.onSurfaceVariant,
                      ),
                ),
              ),
            // r10 — ردیف سرنوار: شمارنده + «انتخاب همه» (فقط حالت انتخاب).
            Row(
              children: [
                Expanded(
                  child: Text(
                    l10n.filesSelectCount(count),
                    style: pickMode == null
                        ? Theme.of(context).textTheme.bodyMedium
                        : Theme.of(context)
                            .textTheme
                            .bodyMedium
                            ?.copyWith(color: scheme.onSurfaceVariant),
                  ),
                ),
                if (pickMode == null && onSelectAll != null)
                  _BarAction(
                    icon: CraftIcons.actionRefresh,
                    label: l10n.filesSelectAll,
                    onTap: onSelectAll!,
                  ),
              ],
            ),
            // r10 — ردیف اکشن‌ها با Wrap: در عرض کم موبایل می‌شکند و
            // سرریز نمی‌کند (تک‌ردیفی قبلی با ۵+ دکمه بازشدن می‌داد).
            const SizedBox(height: 8),
            Wrap(
              alignment: WrapAlignment.end,
              spacing: 8,
              runSpacing: 8,
              children: [
                if (pickMode == null) ...[
                  if (singleEntry != null) ...[
                    _BarAction(
                      icon: CraftIcons.actionRename,
                      label: l10n.filesRename,
                      onTap: onRename ?? () {},
                    ),
                    _BarAction(
                      icon: CraftIcons.actionInfo,
                      label: l10n.filesProperties,
                      onTap: onProperties ?? () {},
                    ),
                    if (onPreview != null)
                      _BarAction(
                        icon: CraftIcons.actionHistory,
                        label: l10n.filesPreview,
                        onTap: onPreview!,
                      ),
                  ],
                  _BarAction(
                    icon: CraftIcons.actionCopy,
                    label: l10n.filesCopy,
                    onTap: onCopy,
                  ),
                  _BarAction(
                    icon: CraftIcons.actionMove,
                    label: l10n.filesMove,
                    onTap: onMove,
                  ),
                  _BarAction(
                    icon: CraftIcons.actionDelete,
                    label: l10n.filesDeleteTitle,
                    color: scheme.error,
                    onTap: onDelete,
                  ),
                  _BarAction(
                    icon: CraftIcons.actionClear,
                    label: l10n.filesCancel,
                    onTap: onClear,
                  ),
                ],
                if (pickMode != null) ...[
                  // r10 — ساخت پوشه در حین paste: کلیپ‌بورد نگه داشته
                  // می‌شود؛ پوشه ساخته می‌شود، کاربر واردش می‌شود، paste.
                  if (onNewFolder != null)
                    _BarAction(
                      icon: CraftIcons.actionNewFolder,
                      label: l10n.filesNewFolder,
                      onTap: onNewFolder!,
                    ),
                  FilledButton.icon(
                    onPressed: onPaste,
                    icon: CraftIcon(
                      CraftIcons.actionShare,
                      size: 18,
                      color: scheme.onPrimaryContainer,
                    ),
                    label: Text(l10n.filesPaste),
                  ),
                  _BarAction(
                    icon: CraftIcons.actionClear,
                    label: l10n.filesPasteCancel,
                    onTap: onClear,
                  ),
                ],
              ],
            ),
          ],
        ),
      ),
    );
  }
}

/// r9 — دکمهٔ متنی-آیکونی نوار پایین (فشرده برای موبایل).
class _BarAction extends StatelessWidget {
  const _BarAction({
    required this.icon,
    required this.label,
    required this.onTap,
    this.color,
  });

  final CraftIconData icon;
  final String label;
  final VoidCallback onTap;
  final Color? color;

  @override
  Widget build(BuildContext context) {
    final scheme = Theme.of(context).colorScheme;
    return CdsPressable(
      onTap: onTap,
      child: Container(
        padding: const EdgeInsets.symmetric(horizontal: 10, vertical: 8),
        decoration: BoxDecoration(
          color: scheme.surfaceContainerHighest,
          borderRadius: BorderRadius.circular(CdsDimens.radiusSmall),
          border: Border.all(color: scheme.outline),
        ),
        child: Row(
          mainAxisSize: MainAxisSize.min,
          children: [
            CraftIcon(icon, size: 16, color: color ?? scheme.primary),
            const SizedBox(width: 6),
            Text(label, style: TextStyle(color: color, fontSize: 13)),
          ],
        ),
      ),
    );
  }
}

/// r9 — تیک انتخاب ردیف (جای آیکون leading در حالت انتخاب).
class _SelectTick extends StatelessWidget {
  const _SelectTick({required this.on, this.dim});

  final bool on;
  final Color? dim;

  @override
  Widget build(BuildContext context) {
    final scheme = Theme.of(context).colorScheme;
    return Container(
      width: 24,
      height: 24,
      decoration: BoxDecoration(
        color: on ? scheme.primary : scheme.surfaceContainerHighest,
        border: Border.all(color: scheme.outline),
        borderRadius: BorderRadius.circular(6),
      ),
      child: on
          ? CraftIcon(
              CraftIcons.actionInfo,
              size: 14,
              color: scheme.onPrimary,
            )
          : null,
    );
  }
}

/// دکمه مربعی ۴۰dp نوار ابزار — همان الگوی دکمه‌های کنسول/ادیتور (CDS).
class _ToolbarButton extends StatelessWidget {  const _ToolbarButton({
    required this.icon,
    required this.tooltip,
    required this.onTap,
  });

  final CraftIconData icon;
  final String tooltip;
  final VoidCallback onTap;

  @override
  Widget build(BuildContext context) {
    final scheme = Theme.of(context).colorScheme;
    return CdsPressable(
      onTap: onTap,
      child: Tooltip(
        message: tooltip,
        child: Container(
          width: 40,
          height: 40,
          decoration: BoxDecoration(
            color: scheme.surfaceContainerHighest,
            borderRadius: BorderRadius.circular(CdsDimens.radiusSmall),
            border: Border.all(color: scheme.outline),
          ),
          child: CraftIcon(icon, color: scheme.onSurfaceVariant),
        ),
      ),
    );
  }
}

/// حالت خالی «خوش‌آمد عملی» (سند ۰۶ §9) — دکمه‌های واقعی می‌سازند.
/// r8 — قاب خطای فعال: عنوان دوزبانه + جزئیات فنی + «تلاش دوباره»؛
/// روی اندروید و برای خطاهای sandbox/external دکمهٔ «دادن مجوز و تلاش
/// دوباره» هم هست (جریانِ بدون-ری‌استارت) — به‌جای متن قرمز خشک.
class _ErrorPane extends StatelessWidget {
  const _ErrorPane({
    required this.error,
    required this.onRetry,
    this.onPermission,
  });

  final String error;
  final VoidCallback onRetry;
  final VoidCallback? onPermission;

  @override
  Widget build(BuildContext context) {
    final scheme = Theme.of(context).colorScheme;
    final l10n = AppLocalizations.of(context)!;
    final code = RegExp(r'MC:E(\d{4})').firstMatch(error)?.group(1);
    final permissionable =
        code == '7001' || code == '7007' || error.contains('E7008');
    return Center(
      child: Padding(
        padding: const EdgeInsets.all(CdsDimens.gutterPortrait),
        child: Column(
          mainAxisSize: MainAxisSize.min,
          children: [
            CraftIcon(
              CraftIcons.navFiles,
              size: 48,
              color: scheme.error,
            ),
            const SizedBox(height: 12),
            Text(
              fsErrorTitle(context, error),
              style: Theme.of(context)
                  .textTheme
                  .titleMedium
                  ?.copyWith(color: scheme.error),
              textAlign: TextAlign.center,
            ),
            const SizedBox(height: 4),
            Directionality(
              textDirection: TextDirection.ltr,
              child: Text(
                fsErrorDetail(error),
                style: TextStyle(
                  color: scheme.onSurfaceVariant,
                  fontSize: 12,
                  height: 1.7,
                ),
                textAlign: TextAlign.center,
              ),
            ),
            const SizedBox(height: 16),
            Row(
              mainAxisAlignment: MainAxisAlignment.center,
              children: [
                _EmptyButton(
                  icon: CraftIcons.actionRename,
                  label: l10n.filesRetry,
                  onTap: onRetry,
                ),
                if (onPermission != null && permissionable) ...[
                  const SizedBox(width: 12),
                  _EmptyButton(
                    icon: CraftIcons.actionSave,
                    label: l10n.storageEnableExternal,
                    onTap: onPermission!,
                  ),
                ],
              ],
            ),
          ],
        ),
      ),
    );
  }
}

class _EmptyState extends StatelessWidget {
  const _EmptyState({required this.onNewFolder, required this.onNewFile});

  final VoidCallback onNewFolder;
  final VoidCallback onNewFile;

  @override
  Widget build(BuildContext context) {
    final scheme = Theme.of(context).colorScheme;
    final l10n = AppLocalizations.of(context)!;
    return Center(
      child: Column(
        mainAxisSize: MainAxisSize.min,
        children: [
          CraftIcon(
            CraftIcons.navFiles,
            size: 48,
            color: scheme.onSurfaceVariant,
          ),
          const SizedBox(height: 12),
          Text(
            l10n.filesEmpty,
            style: Theme.of(context)
                .textTheme
                .bodyMedium
                ?.copyWith(color: scheme.onSurfaceVariant, height: 1.7),
            textAlign: TextAlign.center,
          ),
          // r4 — روی اندروید مسیر ریشه برای کاربر شفاف است (پوشهٔ MathCraft
          // در حافظهٔ اشتراکی دستگاه — در فایل‌منیجرهای دیگر هم دیده می‌شود).
          if (Platform.isAndroid) ...[
            const SizedBox(height: 4),
            Directionality(
              textDirection: TextDirection.ltr,
              child: Text(
                '${defaultExternalRootPath()}/MathCraft',
                style: Theme.of(context).textTheme.bodySmall?.copyWith(
                      color: scheme.onSurfaceVariant,
                      fontSize: 11,
                    ),
                textAlign: TextAlign.center,
              ),
            ),
          ],
          const SizedBox(height: 16),
          Row(
            mainAxisAlignment: MainAxisAlignment.center,
            children: [
              _EmptyButton(
                icon: CraftIcons.actionNewFolder,
                label: l10n.filesNewFolder,
                onTap: onNewFolder,
              ),
              const SizedBox(width: 12),
              _EmptyButton(
                icon: CraftIcons.actionNewFile,
                label: l10n.filesNewFile,
                onTap: onNewFile,
              ),
            ],
          ),
        ],
      ),
    );
  }
}

class _EmptyButton extends StatelessWidget {
  const _EmptyButton({
    required this.icon,
    required this.label,
    required this.onTap,
  });

  final CraftIconData icon;
  final String label;
  final VoidCallback onTap;

  @override
  Widget build(BuildContext context) {
    final scheme = Theme.of(context).colorScheme;
    return CdsPressable(
      onTap: onTap,
      child: Container(
        padding: const EdgeInsets.symmetric(horizontal: 14, vertical: 10),
        decoration: BoxDecoration(
          color: scheme.surfaceContainerHighest,
          borderRadius: BorderRadius.circular(CdsDimens.radiusSmall),
          border: Border.all(color: scheme.outline),
        ),
        child: Row(
          mainAxisSize: MainAxisSize.min,
          children: [
            CraftIcon(icon, size: 18, color: scheme.primary),
            const SizedBox(width: 8),
            Text(label),
          ],
        ),
      ),
    );
  }
}

/// یک segment breadcrumb — متن با رنگ accent.
class _Crumb extends StatelessWidget {
  const _Crumb({required this.label, required this.onTap});

  final String label;
  final VoidCallback onTap;

  @override
  Widget build(BuildContext context) {
    return InkWell(
      onTap: onTap,
      child: Padding(
        padding: const EdgeInsets.symmetric(horizontal: 4, vertical: 8),
        child: Text(
          label,
          style: TextStyle(color: Theme.of(context).colorScheme.primary),
        ),
      ),
    );
  }
}
