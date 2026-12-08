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
        FsReadBytesResult,
        FsReadResult;

/// قرارداد سرویس فایل task61 — UI هرگز مستقیم کد generated را صدا نمی‌زند
/// (همان الگوی EngineClient سند ۰۸ بخش ۶؛ تست‌ها با Fake).
abstract class FsClient {
  Future<api.FsListResult> list(String path);
  Future<api.FsOpResult> mkdir(String path);
  Future<api.FsOpResult> createFile(String path);
  Future<api.FsOpResult> write(String path, String text);
  Future<api.FsReadResult> read(String path);

  /// r10 — خواندن بایت خام برای پیش‌نمایش دودویی (تصویر و …).
  /// پیش‌فرض Err تا Fakeهای تست بدون تغییر کامپایل بمانند؛
  /// RustFsClient واقعی override می‌کند (الگوی initExternal).
  Future<api.FsReadBytesResult> readBytes(String path) async =>
      api.FsReadBytesResult(
          bytes: null,
          error: 'MC:E7007_FS_IO: binary read not supported by this client');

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

  /// r8 — کوششِ «external را فعال کن و ریشهٔ کاربر را ببر»: اگر external
  /// هنوز فعال نیست، probe را تازه اجرا می‌کند (fsInitExternal) و در صورت
  /// موفقیت initRoot با مسیر پیش‌فرض. idempotent و بی‌ضرر در فراخوانی
  /// مکرر — هر کاتالیزور (استارتاپ، برگشت از صفحهٔ مجوز، بازکردن تب
  /// فایل‌ها/تنظیمات) صریحاً می‌تواند بدون شرط قبلی‌اش صدا بزند؛ اگر
  /// از قبل فعال است فوراً Ok (بدون probe دوباره). Fakeهای تست با
  /// override ساده شبیه‌سازی می‌کنند (همان الگوی retryExternal).
  Future<api.FsOpResult> ensureExternalEnabled() async =>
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

  /// r8.3 — مسیرهای «مطلقِ-منطقی» UI را به نسبیِ mc-fs تبدیل می‌کند.
  ///
  /// mc-fs فرزندان ریشهٔ کاربر را با to_display_path به‌صورت «/foo»
  /// (پیشوند /) برمی‌گرداند. UI همین رشته را در عملیات بعدی می‌فرستد
  /// (ورود به پوشه، mkdir/create داخل آن) و resolve_in_roots چون با /
  /// شروع می‌شود آن را مسیر فیزیکی مطلق می‌گیرد → E7001 «بیرون از
  /// ریشه‌های مجاز» — دقیقاً رفتاری که روی دستگاه دیدیم: خودِ MathCraft
  /// لیست می‌شود ولی هر زیرپوشه/پوشهٔ جدید داخلش رد می‌شد.
  ///
  /// این تبدیل فقط در مرز UI (RustFsClient) انجام می‌شود؛ موتور
  /// (readtext/writetext) مستقیم از Rust می‌گذرد و سمانتیک مطلقش —
  /// E7001 برای مسیرهای فیزیکی واقعی مثل /etc/passwd — دست‌نخورده
  /// می‌ماند (تست‌های mc-fs این را می‌پوشانند). «ext/…» هم دست‌نخورده
  /// است چون با «ext» شروع می‌شود نه «/».
  String _uiPathToFfs(String path) {
    final t = path.trim();
    if (t.length >= 2 && t.startsWith('/') && !t.startsWith('//')) {
      return t.substring(1); // «/foo/new» → «foo/new» (نسبی به root)
    }
    return path;
  }

  Future<void> ensureInitialized() async {
    if (_initialized) return;
    try {
      await RustLib.init();
      // r8 — ترتیب درست بوت: اول ریشه (هر جا قابل نوشتن است؛ روی
      // اندروید بدون مجوز همان files اپ می‌شود — fallback واقعی v0.6)،
      // بعد probe حافظهٔ اشتراکی (init_external خودش «root مقداردهی
      // نشده» را در mc-fs چک می‌کند — قبل از init_root همیشه E7001
      // می‌گرفت و external هرگز ثبت نمی‌شد). با این ترتیب، در هر بوتِ
      // بدون-مجوز fallback files-اپ قطعی فعال است و external فقط با
      // مجوزِ واقعی ثبت می‌شود؛ فعال‌سازی بعدی از ensureExternalEnabled.
      await api.fsInitRoot(root: defaultRootPath());
      final ext = defaultExternalRootPath();
      if (ext.isNotEmpty) {
        final r = await api.fsInitExternal(external_: ext);
        if (r case api.FsOpResult_Err()) {
          _initError = r.message;
        }
      }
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
    return api.fsList(path: _uiPathToFfs(path));
  }

  @override
  Future<api.FsOpResult> mkdir(String path) async {
    await ensureInitialized();
    if (!_initialized) return api.FsOpResult_Err(message: _initError!);
    return api.fsMkdir(path: _uiPathToFfs(path));
  }

  @override
  Future<api.FsOpResult> createFile(String path) async {
    await ensureInitialized();
    if (!_initialized) return api.FsOpResult_Err(message: _initError!);
    return api.fsCreateFile(path: _uiPathToFfs(path));
  }

  @override
  Future<api.FsOpResult> write(String path, String text) async {
    await ensureInitialized();
    if (!_initialized) return api.FsOpResult_Err(message: _initError!);
    return api.fsWrite(path: _uiPathToFfs(path), text: text);
  }

  @override
  Future<api.FsReadResult> read(String path) async {
    await ensureInitialized();
    if (!_initialized) {
      return api.FsReadResult(text: null, error: _initError);
    }
    return api.fsRead(path: _uiPathToFfs(path));
  }

  @override
  Future<api.FsReadBytesResult> readBytes(String path) async {
    await ensureInitialized();
    if (!_initialized) {
      return api.FsReadBytesResult(bytes: null, error: _initError);
    }
    return api.fsReadBytes(path: _uiPathToFfs(path));
  }

  @override
  Future<api.FsOpResult> append(String path, String text) async {
    await ensureInitialized();
    if (!_initialized) return api.FsOpResult_Err(message: _initError!);
    return api.fsAppend(path: _uiPathToFfs(path), text: text);
  }

  @override
  Future<api.FsOpResult> delete(String path) async {
    await ensureInitialized();
    if (!_initialized) return api.FsOpResult_Err(message: _initError!);
    return api.fsDelete(path: _uiPathToFfs(path));
  }

  @override
  Future<api.FsOpResult> move(String from, String to) async {
    await ensureInitialized();
    if (!_initialized) return api.FsOpResult_Err(message: _initError!);
    return api.fsMove(from: _uiPathToFfs(from), to: _uiPathToFfs(to));
  }

  @override
  Future<api.FsOpResult> copy(String from, String to) async {
    await ensureInitialized();
    if (!_initialized) return api.FsOpResult_Err(message: _initError!);
    return api.fsCopy(from: _uiPathToFfs(from), to: _uiPathToFfs(to));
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

  /// r8 — کاتالیزورهای UI این را بدون شرط صدا می‌زنند (استارتاپ، برگشت
  /// از صفحهٔ مجوز سیستم، بازکردن تب فایل‌ها/تنظیمات ذخیره‌سازی، دکمهٔ
  /// فعال‌سازی): اگر external از قبل فعال است فقط initRoot را تازه
  /// می‌کند (ریشهٔ منطقی قطعی)؛ وگرنه probe تازه می‌رود — مجوزِ تازه‌داده‌شده
  /// همین‌جها بدون ری‌استارت اثر می‌کند. جریان هر عملیات از این می‌گذرد
  /// چون همه ensureInitialized دارند — probe فقط در همین گره تازه می‌شود.
  @override
  Future<api.FsOpResult> ensureExternalEnabled() async {
    await ensureInitialized();
    if (!_initialized) return api.FsOpResult_Err(message: _initError!);
    final ext = defaultExternalRootPath();
    if (ext.isEmpty) {
      // غیراندروید — «فعال نیست و لازم هم نیست»: Ok تا گیرنده‌ها نپرسند.
      return api.fsInitRoot(root: defaultRootPath());
    }
    final ready = await api.fsExternalReady();
    if (!ready) {
      final r = await api.fsInitExternal(external_: ext);
      if (r case api.FsOpResult_Err()) {
        // مجوز هنوز داده نشده — وضعیت صادقانه (بدون کرش) به گیرنده.
        return r;
      }
    }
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
