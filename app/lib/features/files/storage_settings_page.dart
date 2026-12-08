
import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';

import '../../core/cds/cds_tokens.dart';
import '../../core/fs/fs_service.dart';
import '../../core/fs/manage_storage_permission.dart';
import '../../core/icons/craft_icons.dart';
import '../../l10n/app_localizations.dart';
import 'fs_errors.dart';

/// صفحه تنظیمات ذخیره‌سازی (task61 — سند ۰۲ §۶):
/// - نمایش سه ریشه فعلی (کاربر/ورودی/خروجی)
/// - فیلد مطلق ریشه کاربر + Apply → initRoot (ریشه‌ها را هم بازنشانی می‌کند)
/// - فیلدهای ورودی/خروجی + Apply → setAuxRoot (باید داخل ریشه باشند)
/// اینجا فقط متن مطلق می‌پذیریم (بدون path_picker وابسته) چون کل I/O از
/// sandbox mc-fs می‌گذرد؛ مسیر بیرون ریشه = خطای MC:E7001 دوزبانه.
class StorageSettingsPage extends ConsumerStatefulWidget {
  const StorageSettingsPage({super.key});

  @override
  ConsumerState<StorageSettingsPage> createState() =>
      _StorageSettingsPageState();
}

class _StorageSettingsPageState extends ConsumerState<StorageSettingsPage> {
  List<String> _roots = const ['', '', '', ''];
  final _rootCtl = TextEditingController();
  final _inputCtl = TextEditingController();
  final _outputCtl = TextEditingController();
  bool _busy = false;
  bool _extReady = false;

  @override
  void initState() {
    super.initState();
    _load();
  }

  Future<void> _load() async {
    // r8 — بازکردن صفحهٔ تنظیمات خودش یک کاتالیزور فعال‌سازی است:
    // اگر مجوز بین‌راه داده شده، ریشه همین‌جا به‌روز می‌شود و ردیف‌های
    // زیر (external/ریشه کاربر) وضعیت واقعی را نشان می‌دهند.
    await ref.read(fsProvider).ensureExternalEnabled();
    List<String> r;
    var extReady = false;
    try {
      r = await ref.read(fsProvider).roots();
      extReady = await ref.read(fsProvider).externalReady();
    } catch (_) {
      // موتور بوت نشده — فیلد با پیش‌فرض پر می‌شود؛ Apply خودش پیام می‌دهد.
      r = const ['', '', '', ''];
    }
    if (r.length < 4) r = [...r, ...List.filled(4 - r.length, '')];
    if (!mounted) return;
    setState(() {
      _roots = r;
      _extReady = extReady;
    });
    _rootCtl.text = r[0].isEmpty ? defaultRootPath() : r[0];
    _inputCtl.text = r[1].isEmpty ? '' : r[1];
    _outputCtl.text = r[2].isEmpty ? '' : r[2];
  }

  Future<void> _applyRoot() async {
    setState(() => _busy = true);
    final r = await ref.read(fsProvider).initRoot(_rootCtl.text.trim());
    final err = switch (r) {
      FsOpResult_Ok() => null,
      FsOpResult_Err(:final message) => message,
    };
    if (!mounted) return;
    setState(() => _busy = false);
    if (err != null) {
      showFsError(context, err);
      return;
    }
    await _load();
    if (mounted) {
      ScaffoldMessenger.of(context).showSnackBar(
        SnackBar(content: Text(AppLocalizations.of(context)!.storageSaved)),
      );
    }
  }

  Future<void> _applyAux(String which, TextEditingController ctl) async {
    setState(() => _busy = true);
    final r = await ref.read(fsProvider).setAuxRoot(which, ctl.text.trim());
    final err = switch (r) {
      FsOpResult_Ok() => null,
      FsOpResult_Err(:final message) => message,
    };
    if (!mounted) return;
    setState(() => _busy = false);
    if (err != null) {
      showFsError(context, err);
      return;
    }
    await _load();
    if (mounted) {
      ScaffoldMessenger.of(context).showSnackBar(
        SnackBar(content: Text(AppLocalizations.of(context)!.storageSaved)),
      );
    }
  }

  /// r6 — دکمهٔ فعال‌سازی حافظهٔ اشتراکی: اول وضعیت مجوز All files
  /// access را می‌پرسد؛ اگر داده شده فقط retryExternal می‌کنیم (بدون
  /// ری‌استارت)، وگرنه request() صفحهٔ مخصوص «All files access» سیستم
  /// را باز می‌کند (نه صفحهٔ Permissions که در اندروید ۱۳+ خالی است).
  /// بعد از بازگشت کاربر دوباره چک می‌کنیم — کاربر ممکن است بدون
  /// برگراندن سوییچ برگشته باشد.
  Future<void> _enableSharedStorage() async {
    setState(() => _busy = true);
    final perm = ref.read(manageStoragePermissionProvider);
    var granted = await perm.isGranted();
    if (!granted) {
      await perm.request();
      // کاربر از صفحهٔ سیستم برگشته؛ دوباره وضعیت واقعی را می‌خوانیم.
      granted = await perm.isGranted();
    }
    if (!mounted) return;
    if (!granted) {
      setState(() => _busy = false);
      ScaffoldMessenger.of(context).showSnackBar(
        SnackBar(
            content: Text(AppLocalizations.of(context)!.storagePermDenied)),
      );
      return;
    }
    final r = await ref.read(fsProvider).ensureExternalEnabled();
    final err = switch (r) {
      FsOpResult_Ok() => null,
      FsOpResult_Err(:final message) => message,
    };
    if (!mounted) return;
    setState(() => _busy = false);
    if (err != null) {
      // مجوز داده نشد — پیام صادقانهٔ r6، بدون پاک‌کردن وضعیت صفحه.
      ScaffoldMessenger.of(context).showSnackBar(
        SnackBar(content: Text(AppLocalizations.of(context)!.storagePermDenied)),
      );
      return;
    }
    await _load();
    if (mounted) {
      ScaffoldMessenger.of(context).showSnackBar(
        SnackBar(content: Text(AppLocalizations.of(context)!.storageSaved)),
      );
    }
  }


  @override
  void dispose() {
    _rootCtl.dispose();
    _inputCtl.dispose();
    _outputCtl.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    final l10n = AppLocalizations.of(context)!;
    final scheme = Theme.of(context).colorScheme;

    return Scaffold(
      appBar: AppBar(title: Text(l10n.storageTitle)),
      body: ListView(
        padding: const EdgeInsets.all(CdsDimens.gutterPortrait),
        children: [
          _RootRow(label: l10n.storageRoot, value: _roots[0]),
          _RootRow(label: l10n.storageInput, value: _roots[1]),
          _RootRow(label: l10n.storageOutput, value: _roots[2]),
          _RootRow(
            label: l10n.storageExternal,
            value: _roots[3].isEmpty
                ? (_extReady ? '—' : l10n.storageExternalOff)
                : _roots[3],
          ),
          const SizedBox(height: 16),
          TextField(
            controller: _rootCtl,
            decoration: InputDecoration(
              labelText: l10n.storageRootField,
              helperText: l10n.storageRootHelper,
              border: const OutlineInputBorder(),
            ),
          ),
          const SizedBox(height: 12),
          FilledButton.icon(
            onPressed: _busy ? null : _applyRoot,
            icon: CraftIcon(CraftIcons.actionSave, size: 18),
            label: Text(l10n.storageSave),
          ),
          const Divider(height: 32),
          TextField(
            controller: _inputCtl,
            decoration: InputDecoration(
              labelText: l10n.storageInputField,
              helperText: l10n.storageAuxHelper,
              border: const OutlineInputBorder(),
            ),
          ),
          const SizedBox(height: 8),
          TextField(
            controller: _outputCtl,
            decoration: InputDecoration(
              labelText: l10n.storageOutputField,
              helperText: l10n.storageAuxHelper,
              border: const OutlineInputBorder(),
            ),
          ),
          const SizedBox(height: 12),
          FilledButton.icon(
            onPressed: _busy
                ? null
                : () {
                    _applyAux('input', _inputCtl);
                    _applyAux('output', _outputCtl);
                  },
            icon: CraftIcon(CraftIcons.actionSave, size: 18),
            label: Text(l10n.storageSave),
          ),
          const SizedBox(height: 8),
          Text(
            l10n.storageSandboxNote,
            style: TextStyle(
              color: scheme.onSurfaceVariant,
              fontSize: 12,
              height: 1.7,
            ),
          ),
          if (isAndroidForUi()) ...[
            const SizedBox(height: 16),
            if (!_extReady) ...[
              // r6 — دکمهٔ فعال‌سازی: صفحهٔ All files access سیستم را از
              // درون اپ باز می‌کند (در اندروید ۱۳+ سوییچ در Permissions
              // نیست؛ در Special app access است و این مسیر درست است).
              FilledButton.tonalIcon(
                onPressed: _busy ? null : _enableSharedStorage,
                icon: CraftIcon(CraftIcons.actionSave, size: 18),
                label: Text(l10n.storageEnableExternal),
              ),
              const SizedBox(height: 8),
            ],
            Text(
              _extReady
                  ? l10n.storageExternalReadyNote
                  : l10n.storageExternalPermissionNote,
              style: TextStyle(
                color: _extReady
                    ? scheme.onSurfaceVariant
                    : Theme.of(context).colorScheme.error,
                fontSize: 12,
                height: 1.7,
              ),
            ),
          ],
        ],
      ),
    );
  }
}

/// ردیف نمایش ریشه فعلی — مقدار در جزیره LTR (مسیر مطلق).
class _RootRow extends StatelessWidget {
  const _RootRow({required this.label, required this.value});

  final String label;
  final String value;

  @override
  Widget build(BuildContext context) {
    final scheme = Theme.of(context).colorScheme;
    return Padding(
      padding: const EdgeInsets.symmetric(vertical: 4),
      child: Row(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          SizedBox(
            width: 110,
            child: Text(label),
          ),
          Expanded(
            child: Directionality(
              textDirection: TextDirection.ltr,
              child: Text(
                value.isEmpty ? '—' : value,
                style: TextStyle(
                  fontSize: 12,
                  color: value.isEmpty
                      ? scheme.onSurfaceVariant
                      : scheme.onSurface,
                ),
              ),
            ),
          ),
        ],
      ),
    );
  }
}
