import 'package:flutter/foundation.dart'
    show TargetPlatform, debugDefaultTargetPlatformOverride;
import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';

import 'package:mathcraft/app.dart';
import 'package:mathcraft/core/fs/fs_service.dart';
import 'package:mathcraft/core/fs/manage_storage_permission.dart';
import 'package:mathcraft/features/shell/app_shell.dart';
import 'package:mathcraft/src/rust/api.dart' as api;

/// r8 — تست‌های جریان مجوز «مثل فایل‌منیجرها»:
/// ۱) پاپ‌آپ استارتاپ فقط وقتی ریشهٔ external فعال نیست.
/// ۲) جواب «فعال‌سازی» → request + فعال‌سازی ریشه بدون ری‌استارت.
/// ۳) رد پاپ‌آپ → اپ با fallback files-اپ زنده می‌ماند؛ تب فایل‌ها
///    با خطا → دکمهٔ «فعال‌سازی حافظهٔ اشتراکی» در خودِ صفحه (r8).
/// ۴) hint نام پوشه/فایل جدا (my-projects / notes.m).

void main() {
  // الگوی r6 files_test: هر تست خودش override را می‌گذارد و «قبل از
  // پایان بدنه» به null برمی‌گرداند — در 3.24.5، teardownهای test_api
  // بعد از _verifyInvariants اجرا می‌شوند، پس reset باید داخل بدنه باشد.

  Widget appWith(FsClient fs, ManageStoragePermission perm) => ProviderScope(
        overrides: [
          fsProvider.overrideWithValue(fs),
          manageStoragePermissionProvider.overrideWithValue(perm),
        ],
        child: const MathCraftApp(),
      );

  testWidgets('startup permission popup appears once when external inactive',
      (tester) async {
    debugDefaultTargetPlatformOverride = TargetPlatform.android;
    final fs = _BootFakeFs();
    final perm = _FakePerm(onIsGranted: () async => false);
    await tester.pumpWidget(appWith(fs, perm));
    await tester.pumpAndSettle();

    // پاپ‌آپ استارتاپ (تنها بار) — عنوان دوزبانهٔ r8.
    expect(find.text('اجازهٔ دسترسی به حافظهٔ مشترک؟'), findsOneWidget);
    // بستن با «انصراف» — بدون کرش، اپ زنده.
    await tester.tap(find.text('انصراف'));
    await tester.pumpAndSettle();
    expect(find.byType(AppShell), findsOneWidget);
    expect(perm.requests, 0, reason: 'dismiss → no request fired');

    debugDefaultTargetPlatformOverride = null;
  });

  testWidgets('startup accept grants and activates without restart',
      (tester) async {
    debugDefaultTargetPlatformOverride = TargetPlatform.android;
    final fs = _BootFakeFs();
    var granted = false;
    final perm = _FakePerm(
      onIsGranted: () async => granted,
      onRequest: () async => granted = true,
    );
    await tester.pumpWidget(appWith(fs, perm));
    await tester.pumpAndSettle();

    await tester.tap(find.text('فعال‌سازی حافظهٔ اشتراکی').first);
    await tester.pumpAndSettle();

    expect(perm.requests, 1);
    expect(fs.ensureCalls, greaterThan(0),
        reason: 'ensureExternalEnabled after grant');
    expect(fs.externalReady(), completion(isTrue),
        reason: 'root moved w/o restart');

    debugDefaultTargetPlatformOverride = null;
  });

  testWidgets('files tab error pane offers enable-storage button (r8)',
      (tester) async {
    debugDefaultTargetPlatformOverride = TargetPlatform.android;
    final fs = _BrokenBootFakeFs();
    final perm = _FakePerm(onIsGranted: () async => false);
    await tester.pumpWidget(appWith(fs, perm));
    await tester.pumpAndSettle();
    // استارتاپ: پاپ‌آپ را رد می‌کنیم تا به خود صفحه برسیم.
    await tester.tap(find.text('انصراف'));
    await tester.pumpAndSettle();

    await tester.tap(find.text('فایل‌ها'));
    await tester.pumpAndSettle();

    // قاب خطای فعال: عنوان خطا + دکمهٔ فعال‌سازی در خودِ صفحهٔ فایل‌ها.
    expect(find.textContaining('خارج از ریشه‌های مجاز'), findsOneWidget);
    expect(find.text('فعال‌سازی حافظهٔ اشتراکی'), findsOneWidget);
    expect(find.text('تلاش دوباره'), findsOneWidget);

    debugDefaultTargetPlatformOverride = null;
  });

  testWidgets('new-folder dialog hint is folder-like; new-file keeps .m hint',
      (tester) async {
    debugDefaultTargetPlatformOverride = TargetPlatform.android;
    final fs = _BootFakeFs();
    await tester.pumpWidget(appWith(fs, _FakePerm(onIsGranted: () async => true)));
    await tester.pumpAndSettle();

    await tester.tap(find.text('فایل‌ها'));
    await tester.pumpAndSettle();

    // پوشهٔ جدید — hint پوشه‌ای (r8: قبلاً notes.m برای پوشه بود).
    await tester.tap(find.byTooltip('پوشه جدید'));
    await tester.pumpAndSettle();
    expect(find.text('مثلاً my-projects'), findsOneWidget);
    await tester.tap(find.text('انصراف'));
    await tester.pumpAndSettle();

    // فایل جدید — hint فایل.
    await tester.tap(find.byTooltip('فایل جدید'));
    await tester.pumpAndSettle();
    expect(find.text('مثلاً notes.m'), findsOneWidget);
    await tester.tap(find.text('انصراف'));
    await tester.pumpAndSettle();

    debugDefaultTargetPlatformOverride = null;
  });
}

/// Fake مجوز r6/r8 — شمارش فراخوانی برای ادعای «تنها یک بار».
class _FakePerm implements ManageStoragePermission {
  _FakePerm({required this.onIsGranted, this.onRequest});
  final Future<bool> Function() onIsGranted;
  final Future<bool> Function()? onRequest;
  int requests = 0;

  @override
  Future<bool> isGranted() => onIsGranted();

  @override
  Future<bool> request() async {
    requests++;
    return onRequest?.call() ?? false;
  }
}

/// Fake بوتِ سالم — external خاموش اول است؛ ensureExternalEnabled فعالش
/// می‌کند (شبیه «مجوز تازه‌داده‌شده در صفحهٔ سیستم»).
class _BootFakeFs extends _FakeBase {
  bool _externalReady = false;

  @override
  Future<bool> externalReady() async => _externalReady;

  @override
  Future<api.FsOpResult> ensureExternalEnabled() async {
    ensureCalls++;
    _externalReady = true;
    return api.FsOpResult_Ok();
  }
}

/// Fake بوتِ شکسته — list همیشه خطای sandbox می‌دهد (شبیه حالتی که
/// ریشهٔ موتور جفت‌وجوش مهاجرت‌نشده است و ensureExternalEnabled هم
/// حلش نمی‌کند، مثلاً مجوز هنوز داده نشده). قاب خطای فعال باید دکمهٔ
/// «فعال‌سازی حافظهٔ اشتراکی» و «تلاش دوباره» نشان دهد.
class _BrokenBootFakeFs extends _BootFakeFs {
  @override
  Future<api.FsListResult> list(String path) async {
    lists++;
    return api.FsListResult(
      listing: const api.FsListing(entries: [], truncated: false),
      error: 'MC:E7001_FS_OUT_OF_ROOTS: boot before permission',
    );
  }
}

class _FakeBase implements FsClient {
  int ensureCalls = 0;
  int lists = 0;

  @override
  Future<api.FsListResult> list(String path) async => api.FsListResult(
        listing: const api.FsListing(entries: [], truncated: false),
        error: null,
      );

  @override
  Future<api.FsOpResult> mkdir(String path) async => _ok;

  @override
  Future<api.FsOpResult> createFile(String path) async => _ok;

  @override
  Future<api.FsOpResult> write(String path, String text) async => _ok;

  @override
  Future<api.FsReadResult> read(String path) async =>
      api.FsReadResult(text: null, error: null);

  @override
  Future<api.FsReadBytesResult> readBytes(String path) async =>
      api.FsReadBytesResult(bytes: null, error: null);

  @override
  Future<api.FsOpResult> append(String path, String text) async => _ok;

  @override
  Future<api.FsOpResult> delete(String path) async => _ok;

  @override
  Future<api.FsOpResult> move(String from, String to) async => _ok;

  @override
  Future<api.FsOpResult> copy(String from, String to) async => _ok;

  @override
  Future<api.FsOpResult> initRoot(String root) async => _ok;

  @override
  Future<api.FsOpResult> setAuxRoot(String which, String path) async => _ok;

  @override
  Future<api.FsOpResult> initExternal(String external) async => _ok;

  @override
  Future<bool> externalReady() async => false;

  @override
  Future<api.FsOpResult> retryExternal() async => _ok;

  @override
  Future<api.FsOpResult> ensureExternalEnabled() async => _ok;

  @override
  Future<List<String>> roots() async =>
      ['/storage/emulated/0/MathCraft', 'i', 'o', '/storage/emulated/0'];

  static final _ok = api.FsOpResult_Ok();
}
