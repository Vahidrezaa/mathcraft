import 'package:flutter/material.dart';

import '../../l10n/app_localizations.dart';

/// نمایش دوزبانه خطاهای fs (کاتالوگ MC:E7001..E7007 — سند ۰۳ §۱۴):
/// رشته خام mc-fs مثل «MC:E7002_FS_NOT_FOUND: directory 'x' not found»
/// به «عنوانِ زبان فعال + جزئیات فنی» تجزیه می‌شود؛ جزئیات همان پیام
/// خام می‌ماند (فقط LTR جزیره، مثل پیام خطای موتور — سند ۰۶ §7.1).

/// عنوانِ ساختاریافته برای کد؛ ناشناخته = جزئیات خام کامل.
String fsErrorTitle(BuildContext context, String raw) {
  final l10n = AppLocalizations.of(context)!;
  final code = RegExp(r'MC:E(\d{4})').firstMatch(raw)?.group(1);
  return switch (code) {
    '7001' => l10n.fsErrSandbox,
    '7002' => l10n.fsErrNotFound,
    '7003' => l10n.fsErrNotDir,
    '7004' => l10n.fsErrExists,
    '7005' => l10n.fsErrInvalidPath,
    '7006' => l10n.fsErrTooLarge,
    '7007' => l10n.fsErrIo,
    _ => l10n.fsErrIo,
  };
}

/// بخش جزئیات پیام خام (بعد از «MC:E7002_…:») — برای نمایش تک‌خطی.
String fsErrorDetail(String raw) {
  final idx = raw.indexOf(': ');
  return idx < 0 ? raw : raw.substring(idx + 2);
}

/// SnackBar استاندارد خطای fs — همه‌ی صفحات فایل از این استفاده می‌کنند.
void showFsError(BuildContext context, String raw) {
  final scheme = Theme.of(context).colorScheme;
  ScaffoldMessenger.of(context).showSnackBar(
    SnackBar(
      backgroundColor: scheme.errorContainer,
      content: Text(
        '${fsErrorTitle(context, raw)} — ${fsErrorDetail(raw)}',
        style: TextStyle(color: scheme.onErrorContainer),
      ),
    ),
  );
}
