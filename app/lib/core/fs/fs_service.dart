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
}

/// مسیر پیش‌فرض ریشه کاربر — بدون path_provider (وابستگی صفر، سند ۰۲ §۸):
///
/// - اندروید/iOS: embedder دارت متغیر TMPDIR را روی cache اپ ست می‌کند
///   (…/&lt;pkg&gt;/cache). cache و files هم‌سطح‌اند، پس «والدِ tmp/files» =
///   files اپ — بدون کانال پلتفرم و بدون حدس package name.
///   اگر TMPDIR رفتار متفاوتی داشت، کاربر از صفحه تنظیمات ذخیره‌سازی
///   مسیر مطلق می‌دهد (قرارداد mc-fs همیشه مسیر مطلق می‌پذیرد).
/// - دسکتاپ: HOME/MathCraft؛ تست‌ها override با FsClient جعلی.
String defaultRootPath() {
  if (Platform.isAndroid || Platform.isIOS) {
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
