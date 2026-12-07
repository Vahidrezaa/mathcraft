import 'dart:io' show Platform;

import 'package:flutter/foundation.dart'
    show debugDefaultTargetPlatformOverride, kDebugMode;
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:permission_handler/permission_handler.dart';

/// r6 — مجوز «همهٔ فایل‌ها» (MANAGE_EXTERNAL_STORAGE) روی اندروید.
///
/// ریشهٔ مشکل r4: فقط یک متن راهنما داشتیم و کاربر را به
/// «تنظیمات ← برنامه‌ها ← مجوزها» می‌فرستادیم؛ اما در اندروید ۱۳+
/// READ (maxSdk 32) و WRITE (maxSdk 28) از آن صفحه حذف می‌شوند و
/// MANAGE_EXTERNAL_STORAGE اصلاً آنجا لیست نمی‌شود — سوییچ واقعی‌اش
/// «Special app access ← All files access» است و باید از درون اپ با
/// `Permission.manageExternalStorage.request()` باز شود (صفحهٔ مخصوص
/// خودش مستقیم باز می‌شود، بدون راهنمای دستی).
///
/// قرارداد جدا از FsClient تا تست‌ها Fake تزریق کنند (سند ۰۸ §۶ —
/// همان الگوی FsClient/EngineClient)؛ permission_handler واقعی فقط
/// روی اندروید معنا دارد و در تست‌های ویجت از fake می‌گذریم.
abstract class ManageStoragePermission {
  /// وضعیت فعلی: true = All files access داده شده.
  Future<bool> isGranted();

  /// درخواست از درون اپ: صفحهٔ All files access سیستم را باز می‌کند.
  /// خروجی true یعنی کاربر مجوز را داده است.
  Future<bool> request();
}

/// پیاده‌سازی واقعی روی permission_handler — فقط اندروید.
/// غیراندروید همیشه false (fail-soft، رفتار v0.6).
class RealManageStoragePermission implements ManageStoragePermission {
  @override
  Future<bool> isGranted() async {
    if (!Platform.isAndroid) return false;
    return Permission.manageExternalStorage.status.isGranted;
  }

  @override
  Future<bool> request() async {
    if (!Platform.isAndroid) return false;
    final st = await Permission.manageExternalStorage.request();
    return st.isGranted;
  }
}

/// provider — تست‌ها با overrideWithValue(fake) جایگزین می‌کنند.
final manageStoragePermissionProvider =
    Provider<ManageStoragePermission>((ref) {
  return RealManageStoragePermission();
});

/// تست‌پذیری بخش UI: بلاک «حافظهٔ اشتراکی» فقط روی اندروید رندر می‌شود
/// (Platform.isAndroid در تست ویجت روی host لینوکس false است). UI به‌جای
/// خواندن مستقیم Platform از این خواننده می‌گذرد؛ تست‌ها با
/// debugDefaultTargetPlatformOverride = TargetPlatform.android آن را
/// واقعی می‌کنند (الگوی استاندارد flutter_test).
bool isAndroidForUi() {
  if (kDebugMode && debugDefaultTargetPlatformOverride != null) {
    // در تست‌ها: TargetPlatform تعیین‌شده ملاک UI است.
    return debugDefaultTargetPlatformOverride!.name == 'android';
  }
  return Platform.isAndroid;
}
