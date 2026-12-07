import 'dart:io';

import 'package:flutter/foundation.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';

import '../../src/rust/api.dart' as api;
import '../../src/rust/frb_generated.dart' show RustLib;

export '../../src/rust/api.dart'
    show
        FsEntry,
        FsListing,
        FsListResult,
        FsOpResult,
        FsOpResult_Ok,
        FsOpResult_Err,
        FsReadResult;

/// قرارداد سرویس فایل task61 — UI هرگز مستقیم کد generated را صدا نمی‌زند
/// (همان الگوی EngineClient سند ۰۸ بخش ۶؛ تست‌ها با Fake).
abstract class FsClient {
  Future<api.FsListResult> list(String path);
  Future<api.FsOpResult> mkdir(String path);
  Future<api.FsOpResult> createFile(String path);
  Future<api.FsOpResult> write(String path, String text);
  Future<api.FsReadResult> read(String path);
  Future<api.FsOpResult> append(String path, String text);
  Future<api.FsOpResult> delete(String path);
  Future<api.FsOpResult> move(String from, String to);
  Future<api.FsOpResult> copy(String from, String to);
  Future<api.FsOpResult> initRoot(String root);
  Future<api.FsOpResult> setAuxRoot(String which, String path);
  Future<List<String>> roots();

  /// r4 — فعال‌سازی حافظهٔ اشتراکی دستگاه (اندروید: /storage/emulated/0).
  /// پیش‌فرض no-op تا Fakeهای تست بدون تغییر کامپایل بمانند؛ UI همیشه
  /// از RustFsClient واقعی می‌گذرد (همان الگوی vfsRegister در EngineClient).
  Future<api.FsOpResult> initExternal(String external) async =>
      api.FsOpResult_Err(
          message: 'MC:E7008_FS_EXTERNAL_UNAVAILABLE: not supported');

  /// r4 — ریشهٔ external فعال است؟ (پیش‌فرض: خیر).
  Future<bool> externalReady() async => false;

  /// r6 — بعد از دادن مجوز All files access از درون اپ: تلاش دوبارهٔ
  /// فعال‌سازی external و انتقال ریشه کاربر به /storage/emulated/0/MathCraft
  /// (بدون ری‌استارت اپ). پیش‌فرض no-op Err تا Fakeهای تست دست‌نخورده
  /// بمانند؛ RustFsClient واقعی‌اش را override می‌کند.
  Future<api.FsOpResult> retryExternal() async =>
      api.FsOpResult_Err(
          message: 'MC:E7008_FS_EXTERNAL_UNAVAILABLE: not supported');
}

/// ریشهٔ حافظهٔ اشتراکی دستگاه — r4:
/// - اندروید: `/storage/emulated/0` (حافظهٔ داخلیِ در دسترس آسان؛
///   پوشهٔ MathCraft زیرش ساخته می‌شود — فایل‌منیجرهای دیگر می‌بینند،
///   بروزرسانی/حذف اپ داده را نمی‌برد).
/// - پلتفرم‌های دیگر: تهی (external فقط روی اندروید معنا دارد).
String defaultExternalRootPath() {
  if (Platform.isAndroid) return '/storage/emulated/0';
  return '';
}

/// مسیر پیش‌فرض پروژه — r4: اگر اندروید، MathCraft مستقیم در حافظهٔ
/// اشتراکی (که با مجوز All files access قابل نوشتن است)؛ fallback همان
/// files اپ. UI بعد از initExternal موفق این را به‌عنوان root کاربر
/// init می‌کند (initRoot) تا مسیرهای نسبی هم همان‌جا resolve شوند.
String defaultRootPath() {
  if (Platform.isAndroid) {
    return '${defaultExternalRootPath()}/MathCraft';
  }
  if (Platform.isIOS) {
    final tmp = Directory.systemTemp.absolute.path;
    final parent = Directory(tmp).parent.path;
    return '$parent/files/MathCraft';
  }
  final home =
      Platform.environment['HOME'] ?? Directory.systemTemp.absolute.path;
  return '$home/MathCraft';
}

/// کلاینت واقعی روی mc-ffi — ریشه در اولین عملیات مقداردهی می‌شود.
/// **fail-soft**: اگر کتابخانهٔ موتور در دسترس نیست (تست ویجت بدون .so،
/// یا خطای بارگذاری)، استثنا به UI نشت نمی‌کند — هر عملیات همان قرارداد
/// خطای ساختاریافتهٔ fs (MC:E7007) را برمی‌گرداند و UI پیام «ریشه تنظیم
/// نشده» نشان می‌دهد (سند ۰۸ §۶؛ الگوی EngineClient).
class RustFsClient implements FsClient {
  bool _initialized = false;
  String? _initError;

  Future<void> ensureInitialized() async {
    if (_initialized) return;
    try {
      await RustLib.init();
      // r4 — روی اندروید اول حافظهٔ اشتراکی فعال می‌شود (probe نوشتن)؛
      // اگر مجوز All files access نبود، fail-soft: ریشهٔ files اپ
      // (رفتار v0.6 قبلی) می‌ماند و UI پیام/دکمهٔ مجوز نشان می‌دهد.
      final ext = defaultExternalRootPath();
      if (ext.isNotEmpty) {
        final r = await api.fsInitExternal(external_: ext);
        if (r case api.FsOpResult_Err()) {
          _initError = r.message;
        }
      }
      await api.fsInitRoot(root: defaultRootPath());
      _initialized = true;
      _initError = null;
    } catch (e) {
      _initError = 'MC:E7007_FS_IO: engine library unavailable (${e.runtimeType})';
    }
  }

  api.FsListing get _emptyListing =>
      api.FsListing(entries: const [], truncated: false);

  @override
  Future<api.FsListResult> list(String path) async {
    await ensureInitialized();
    if (!_initialized) {
      return api.FsListResult(listing: _emptyListing, error: _initError);
    }
    return api.fsList(path: path);
  }

  @override
  Future<api.FsOpResult> mkdir(String path) async {
    await ensureInitialized();
    if (!_initialized) return api.FsOpResult_Err(message: _initError!);
    return api.fsMkdir(path: path);
  }

  @override
  Future<api.FsOpResult> createFile(String path) async {
    await ensureInitialized();
    if (!_initialized) return api.FsOpResult_Err(message: _initError!);
    return api.fsCreateFile(path: path);
  }

  @override
  Future<api.FsOpResult> write(String path, String text) async {
    await ensureInitialized();
    if (!_initialized) return api.FsOpResult_Err(message: _initError!);
    return api.fsWrite(path: path, text: text);
  }

  @override
  Future<api.FsReadResult> read(String path) async {
    await ensureInitialized();
    if (!_initialized) {
      return api.FsReadResult(text: null, error: _initError);
    }
    return api.fsRead(path: path);
  }

  @override
  Future<api.FsOpResult> append(String path, String text) async {
    await ensureInitialized();
    if (!_initialized) return api.FsOpResult_Err(message: _initError!);
    return api.fsAppend(path: path, text: text);
  }

  @override
  Future<api.FsOpResult> delete(String path) async {
    await ensureInitialized();
    if (!_initialized) return api.FsOpResult_Err(message: _initError!);
    return api.fsDelete(path: path);
  }

  @override
  Future<api.FsOpResult> move(String from, String to) async {
    await ensureInitialized();
    if (!_initialized) return api.FsOpResult_Err(message: _initError!);
    return api.fsMove(from: from, to: to);
  }

  @override
  Future<api.FsOpResult> copy(String from, String to) async {
    await ensureInitialized();
    if (!_initialized) return api.FsOpResult_Err(message: _initError!);
    return api.fsCopy(from: from, to: to);
  }

  @override
  Future<api.FsOpResult> initRoot(String root) async {
    await ensureInitialized();
    if (!_initialized) return api.FsOpResult_Err(message: _initError!);
    return api.fsInitRoot(root: root);
  }

  @override
  Future<api.FsOpResult> setAuxRoot(String which, String path) async {
    await ensureInitialized();
    if (!_initialized) return api.FsOpResult_Err(message: _initError!);
    return api.fsSetAuxRoot(which: which, path: path);
  }

  @override
  Future<api.FsOpResult> initExternal(String external) async {
    await ensureInitialized();
    if (!_initialized) return api.FsOpResult_Err(message: _initError!);
    return api.fsInitExternal(external_: external);
  }

  @override
  Future<bool> externalReady() async {
    await ensureInitialized();
    if (!_initialized) return false;
    return api.fsExternalReady();
  }

  /// r6 — بعد از دادن مجوز از درون اپ: initExternal دوباره (probe
  /// نوشتن در /storage/emulated/0) و در صورت موفقیت initRoot به
  /// /storage/emulated/0/MathCraft — همه بدون ری‌استارت اپ.
  @override
  Future<api.FsOpResult> retryExternal() async {
    await ensureInitialized();
    if (!_initialized) return api.FsOpResult_Err(message: _initError!);
    final ext = defaultExternalRootPath();
    if (ext.isEmpty) {
      return api.FsOpResult_Err(
          message: 'MC:E7008_FS_EXTERNAL_UNAVAILABLE: not android');
    }
    final r = await api.fsInitExternal(external_: ext);
    if (r case api.FsOpResult_Err()) return r;
    return api.fsInitRoot(root: defaultRootPath());
  }

  @override
  Future<List<String>> roots() async {
    await ensureInitialized();
    if (!_initialized) return const <String>[];
    return api.fsRoots();
  }
}

/// سرویس فعال — در تست‌ها با FakeFsClient override می‌شود (سند ۰۸ §۶).
final fsProvider = Provider<FsClient>((ref) => RustFsClient());

/// درخواست «بازکردن در ادیتور» — FilesPage push می‌کند، EditorPage گوش
/// می‌دهد (بدون زنجیره await بین تب‌ها؛ IndexedStack هر دو را زنده نگه
/// می‌دارد، سند ۰۶ §5.1).
final openFileNotifier = ValueNotifier<String?>(null);
