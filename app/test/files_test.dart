import 'dart:typed_data';

import 'package:flutter/foundation.dart' show TargetPlatform, debugDefaultTargetPlatformOverride;
import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';

import 'package:mathcraft/app.dart';
import 'package:mathcraft/core/fs/fs_service.dart';
import 'package:mathcraft/core/icons/craft_icons.dart';
import 'package:mathcraft/core/fs/manage_storage_permission.dart';
import 'package:mathcraft/features/editor/editor_page.dart';
import 'package:mathcraft/features/files/files_page.dart';
import 'package:mathcraft/features/files/storage_settings_page.dart';
import 'package:mathcraft/src/rust/api.dart' as api;

/// کلاینت ساختگی فایل (سند ۰۸ §۶ — همان الگوی FakeEngineClient):
/// درخت درون‌حافظه با ریشه '' و عملیات واقعی روی Map — بدون libmathcraft.so.
class FakeFsClient implements FsClient {
  final dirs = <String>{''};
  final files = <String, String>{};

  /// r10 — نوشتن دودویی برای تست پیش‌نمایش تصویر: هم در files ثبت می‌شود
  /// (تا listing بیاید) و هم بایت خام برای readBytes.
  final binaries = <String, Uint8List>{};
  void writeBinary(String path, Uint8List bytes) {
    binaries[path] = bytes;
    files[path] = '';
    _ensureParent(path);
  }

  void _ensureParent(String path) {
    final i = path.lastIndexOf('/');
    final parent = i <= 0 ? '' : path.substring(0, i);
    dirs.add(parent);
  }

  api.FsEntry _entry(String path, String name) => api.FsEntry(
        name: name,
        path: path,
        isDir: dirs.contains(path),
        size: BigInt.from((files[path] ?? '').length),
        ext: name.contains('.') ? name.split('.').last : '',
        modified: BigInt.zero,
      );

  @override
  Future<api.FsListResult> list(String path) async {
    if (!dirs.contains(path)) {
      return api.FsListResult(
        listing: const api.FsListing(entries: [], truncated: false),
        error: "MC:E7002_FS_NOT_FOUND: directory '$path' not found",
      );
    }
    final entries = <api.FsEntry>[];
    final prefix = path.isEmpty ? '' : '$path/';
    for (final d in dirs) {
      if (d == path) continue;
      if (d.startsWith(prefix) && !d.substring(prefix.length).contains('/')) {
        entries.add(_entry(d, d.substring(prefix.length)));
      }
    }
    for (final f in files.keys) {
      if (f.startsWith(prefix) && !f.substring(prefix.length).contains('/')) {
        entries.add(_entry(f, f.substring(prefix.length)));
      }
    }
    entries.sort((a, b) => a.isDir == b.isDir
        ? a.name.compareTo(b.name)
        : (a.isDir ? -1 : 1));
    return api.FsListResult(
      listing: api.FsListing(entries: entries, truncated: false),
      error: null,
    );
  }

  @override
  Future<api.FsOpResult> mkdir(String path) async {
    if (files.containsKey(path)) return _err('E7004', 'exists');
    dirs.add(path);
    return _ok();
  }

  @override
  Future<api.FsOpResult> createFile(String path) async {
    if (dirs.contains(path) || files.containsKey(path)) {
      return _err('E7004', 'exists');
    }
    _ensureParent(path);
    files[path] = '';
    return _ok();
  }

  @override
  Future<api.FsOpResult> write(String path, String text) async {
    _ensureParent(path);
    files[path] = text;
    return _ok();
  }

  @override
  Future<api.FsReadResult> read(String path) async {
    final t = files[path];
    return api.FsReadResult(
      text: t,
      error: t == null ? 'MC:E7002_FS_NOT_FOUND: no file' : null,
    );
  }

  @override
  Future<api.FsReadBytesResult> readBytes(String path) async {
    if (binaries.containsKey(path)) {
      return api.FsReadBytesResult(bytes: binaries[path], error: null);
    }
    final t = files[path] ?? '';
    return api.FsReadBytesResult(
        bytes: t.isEmpty ? null : Uint8List.fromList(t.codeUnits),
        error: files.containsKey(path) ? null : "MC:E7002_FS_NOT_FOUND: file '$path' not found");
  }

  @override
  Future<api.FsOpResult> append(String path, String text) async {
    _ensureParent(path);
    files[path] = (files[path] ?? '') + text;
    return _ok();
  }

  @override
  Future<api.FsOpResult> delete(String path) async {
    dirs.removeWhere((d) => d == path || d.startsWith('$path/'));
    files.removeWhere((k, _) => k == path || k.startsWith('$path/'));
    return _ok();
  }

  @override
  Future<api.FsOpResult> move(String from, String to) async {
    if (!dirs.contains(from) && !files.containsKey(from)) {
      return _err('E7002', 'not found');
    }
    _ensureParent(to);
    dirs.remove(from);
    files[to] = files.remove(from) ?? '';
    return _ok();
  }

  @override
  Future<api.FsOpResult> copy(String from, String to) async {
    if (!files.containsKey(from)) return _err('E7002', 'not found');
    if (files.containsKey(to) || dirs.contains(to)) {
      return _err('E7004', 'exists');
    }
    _ensureParent(to);
    files[to] = files[from]!;
    return _ok();
  }

  @override
  Future<api.FsOpResult> initRoot(String root) async => _ok();

  @override
  Future<api.FsOpResult> setAuxRoot(String which, String path) async => _ok();

  @override
  Future<api.FsOpResult> initExternal(String external) async => _ok();

  @override
  Future<api.FsOpResult> retryExternal() async => _ok();

  /// r8 — پایه: external غیرفعال (دکمهٔ فعال‌سازی در StoragePage می‌ماند؛
  /// رفتار «بوت اولِ بدون مجوز»). تست‌های قدیمی تب فایل/ادیتور آن را
  /// override نکرده بودند و صفحهٔ تنظیمات حالا ensureExternalEnabled
  /// می‌خواند که وضعیت واقعی را از externalReady می‌گیرد.
  @override
  Future<bool> externalReady() async => false;

  @override
  Future<api.FsOpResult> ensureExternalEnabled() async => _ok();

  @override
  Future<List<String>> roots() async => [
        '/fake/root',
        '/fake/root/inputs',
        '/fake/root/outputs',
        '/fake/shared'
      ];

  api.FsOpResult _ok() => api.FsOpResult_Ok();
  api.FsOpResult _err(String code, String msg) =>
      api.FsOpResult_Err(message: 'MC:$code: $msg');
}

Future<void> _pumpApp(WidgetTester tester, FsClient fs) async {
  await tester.pumpWidget(
    ProviderScope(
      overrides: [fsProvider.overrideWithValue(fs)],
      child: const MathCraftApp(),
    ),
  );
  await tester.pumpAndSettle();
  await tester.tap(find.text('فایل‌ها'));
  await tester.pumpAndSettle();
}

/// r8.3 — Fake با قرارداد display-path mc-fs واقعی: فرزندان ریشهٔ کاربر
/// با پیشوند «/» برمی‌گردند («/foo») و عملیات‌های بعدی همان رشته را
/// می‌گیرند. این همان چیزی است که روی دستگاه باگ r8.3 را نشان داد.
class DisplayPathFakeFs implements FsClient {
  final dirs = <String>{''};
  final files = <String, String>{};

  /// key منطقی (بدون /) → display مثل mc-fs: نسبی داخل root → «/…»
  String _displayOf(String logical) =>
      logical.isEmpty ? '/' : '/$logical';

  /// ورودی UI (شاید با /) → کلید منطقی نسبی
  String _key(String uiPath) {
    final t = uiPath.trim();
    if (t.startsWith('/') && t.length > 1) return t.substring(1);
    return t;
  }

  api.FsEntry _entry(String logical, String name) => api.FsEntry(
        name: name,
        path: _displayOf(logical),
        isDir: dirs.contains(logical),
        size: BigInt.from((files[logical] ?? '').length),
        ext: name.contains('.') ? name.split('.').last : '',
        modified: BigInt.zero,
      );

  @override
  Future<api.FsListResult> list(String path) async {
    final key = _key(path);
    if (!dirs.contains(key)) {
      return api.FsListResult(
        listing: const api.FsListing(entries: [], truncated: false),
        error: "MC:E7002_FS_NOT_FOUND: directory '$path' not found",
      );
    }
    final entries = <api.FsEntry>[];
    final prefix = key.isEmpty ? '' : '$key/';
    for (final d in dirs) {
      if (d == key) continue;
      if (d.startsWith(prefix) && !d.substring(prefix.length).contains('/')) {
        entries.add(_entry(d, d.substring(prefix.length)));
      }
    }
    for (final f in files.keys) {
      if (f.startsWith(prefix) && !f.substring(prefix.length).contains('/')) {
        entries.add(_entry(f, f.substring(prefix.length)));
      }
    }
    entries.sort((a, b) => a.isDir == b.isDir
        ? a.name.compareTo(b.name)
        : (a.isDir ? -1 : 1));
    return api.FsListResult(
      listing: api.FsListing(entries: entries, truncated: false),
      error: null,
    );
  }

  @override
  Future<api.FsOpResult> mkdir(String path) async {
    dirs.add(_key(path));
    return _ok();
  }

  @override
  Future<api.FsOpResult> createFile(String path) async {
    files[_key(path)] = '';
    return _ok();
  }

  @override
  Future<api.FsOpResult> write(String path, String text) async {
    files[_key(path)] = text;
    return _ok();
  }

  @override
  Future<api.FsReadResult> read(String path) async {
    final t = files[_key(path)];
    return api.FsReadResult(
      text: t,
      error: t == null ? 'MC:E7002_FS_NOT_FOUND: no file' : null,
    );
  }
  @override
  Future<api.FsReadBytesResult> readBytes(String path) async {
    final t = files[path] ?? '';
    return api.FsReadBytesResult(
        bytes: t.isEmpty ? null : Uint8List.fromList(t.codeUnits),
        error: files.containsKey(path) ? null : "MC:E7002_FS_NOT_FOUND: file '$path' not found");
  }

  @override
  Future<api.FsOpResult> append(String path, String text) async {
    final k = _key(path);
    files[k] = (files[k] ?? '') + text;
    return _ok();
  }

  @override
  Future<api.FsOpResult> delete(String path) async {
    final k = _key(path);
    dirs.removeWhere((d) => d == k || d.startsWith('$k/'));
    files.removeWhere((key, _) => key == k || key.startsWith('$k/'));
    return _ok();
  }

  @override
  Future<api.FsOpResult> move(String from, String to) async {
    final f = _key(from), t = _key(to);
    dirs.remove(f);
    files[t] = files.remove(f) ?? '';
    return _ok();
  }

  @override
  Future<api.FsOpResult> copy(String from, String to) async {
    files[_key(to)] = files[_key(from)] ?? '';
    return _ok();
  }

  @override
  Future<api.FsOpResult> initRoot(String root) async => _ok();

  @override
  Future<api.FsOpResult> setAuxRoot(String which, String path) async => _ok();

  @override
  Future<api.FsOpResult> initExternal(String external) async =>
      _err('E7008', 'not supported');

  @override
  Future<bool> externalReady() async => false;

  @override
  Future<api.FsOpResult> retryExternal() async => _err('E7008', 'x');

  @override
  Future<api.FsOpResult> ensureExternalEnabled() async => _err('E7008', 'x');

  @override
  Future<List<String>> roots() async => const <String>[];

  api.FsOpResult _ok() => api.FsOpResult_Ok();

  api.FsOpResult _err(String code, String why) =>
      api.FsOpResult_Err(message: 'MC:$code: $why');
}

void main() {
  setUp(() {
    openFileNotifier.value = null;
  });

  // r8.3 — بازتولید باگ دستگاه: Fake قبلی path فرزندان را «foo» می‌داد
  // ولی mc-fs واقعی display path را «/foo» (پیشوند /) برمی‌گرداند. UI
  // همین رشته را برای ورود به پوشه/mkdir می‌فرستد و RustFsClient باید
  // آن را به نسبی تبدیل کند — این تست با DisplayPathFakeFs همان قرارداد
  // واقعی را می‌سازد تا باگ دیگر برگردد.
  testWidgets('r8.3: display-path folders (leading /) navigate and mkdir',
      (tester) async {
    final fs = DisplayPathFakeFs()..mkdir('foo');
    await _pumpApp(tester, fs);

    expect(find.text('foo'), findsOneWidget);

    // ورود به پوشه — UI مسیر «/foo» را list می‌فرستد
    await tester.tap(find.text('foo'));
    await tester.pumpAndSettle();
    // پوشهٔ خالی — breadcrumb هنوز «foo» را نشان می‌دهد
    expect(find.text('foo'), findsOneWidget);

    // ساخت پوشهٔ جدید داخلش — UI مسیر «/foo/new» را mkdir می‌فرستد
    await tester.tap(find.byTooltip('پوشه جدید'));
    await tester.pumpAndSettle();
    await tester.enterText(
        find.byType(TextField).last, 'bar');
    await tester.tap(find.text('باشه'));
    await tester.pumpAndSettle();
    expect(find.text('bar'), findsOneWidget,
        reason: 'mkdir with display path /foo/bar must succeed');
  });

  testWidgets('files tab lists entries and navigates folders', (tester) async {
    final fs = FakeFsClient()..mkdir('proj');
    await fs.write('proj/a.m', 'x = 1');
    await fs.write('b.txt', 'hi');
    await _pumpApp(tester, fs);

    expect(find.byType(FilesPage), findsOneWidget);
    expect(find.text('proj'), findsOneWidget);
    // r11 — زیرنویس دیگر مسیر نیست (حجم/تاریخ است) → فقط عنوان ردیف
    expect(find.text('b.txt'), findsOneWidget);

    await tester.tap(find.text('proj'));
    await tester.pumpAndSettle();
    expect(find.text('a.m'), findsOneWidget);
    // breadcrumb مسیر فعلی را نشان می‌دهد (جزیره LTR) — ردیف proj دیگر نیست
    expect(find.text('proj'), findsOneWidget);
  });

  testWidgets('tapping a file opens it in the editor', (tester) async {
    final fs = FakeFsClient()..mkdir('proj');
    await fs.write('proj/a.m', 'x = 1');
    await _pumpApp(tester, fs);

    await tester.tap(find.text('proj'));
    await tester.pumpAndSettle();
    await tester.tap(find.text('a.m'));
    await tester.pumpAndSettle();

    // به تب ادیتور برو — بافر باید محتوای فایل را داشته باشد
    await tester.tap(find.text('ادیتور'));
    await tester.pumpAndSettle();
    final codeField = find.descendant(
      of: find.byType(EditorPage),
      matching: find.byType(TextField),
    );
    expect(find.textContaining('>> proj/a.m'), findsOneWidget);
    expect(
      tester.widget<TextField>(codeField).controller!.text,
      'x = 1',
    );
  });

  testWidgets('editor save writes back through FsClient', (tester) async {
    final fs = FakeFsClient()..mkdir('proj');
    await fs.write('proj/a.m', 'x = 1');
    await _pumpApp(tester, fs);

    await tester.tap(find.text('proj'));
    await tester.pumpAndSettle();
    await tester.tap(find.text('a.m'));
    await tester.pumpAndSettle();
    // اسنک‌بار «باز شد» صفحهٔ فایل‌ها زنده است — ScaffoldMessenger اسنک‌بار
    // بعدی را صف می‌کند؛ ساعت مجازی را جلو می‌بریم تا اولی خارج شود.
    await tester.pump(const Duration(seconds: 5));
    await tester.pumpAndSettle();
    await tester.tap(find.text('ادیتور'));
    await tester.pumpAndSettle();

    final codeField = find.descendant(
      of: find.byType(EditorPage),
      matching: find.byType(TextField),
    );
    await tester.enterText(codeField, 'x = 42');
    await tester.tap(find.byTooltip('ذخیرهٔ .m در پوشهٔ MathCraft'));
    await tester.pumpAndSettle();

    expect(fs.files['proj/a.m'], 'x = 42');
    expect(find.text('فایل ذخیره شد'), findsOneWidget);
  });

  // r9 — long-press دیگر شیت نیست: شروع مالتی‌سلكت + نوار اکشن پایین.
  testWidgets('r9: long-press starts multi-select with bottom action bar',
      (tester) async {
    final fs = FakeFsClient()..mkdir('proj');
    await fs.write('proj/a.m', 'x = 1');
    await fs.write('proj/b.m', 'y = 2');
    await _pumpApp(tester, fs);

    await tester.tap(find.text('proj'));
    await tester.pumpAndSettle();
    await tester.longPress(find.text('a.m'));
    await tester.pumpAndSettle();

    // نوار پایین ظاهر شده: شمارنده + اکشن‌های تک‌انتخابی
    expect(find.text('1 مورد انتخاب شده'), findsOneWidget);
    expect(find.text('تغییر نام'), findsOneWidget);
    expect(find.text('مشخصات'), findsOneWidget);
    expect(find.text('کپی'), findsOneWidget);
    expect(find.text('جابه‌جایی'), findsOneWidget);
    expect(find.text('حذف'), findsOneWidget);

    // لمس دومی آن را هم تیک می‌زند — لمس دیگر open نیست
    await tester.tap(find.text('b.m'));
    await tester.pumpAndSettle();
    expect(find.text('2 مورد انتخاب شده'), findsOneWidget);
  });

  // r10 — انتخاب همه از نوار
  testWidgets('r10: select-all ticks every entry in current folder',
      (tester) async {
    final fs = FakeFsClient()..mkdir('proj');
    await fs.write('proj/a.m', 'x = 1');
    await fs.write('proj/b.m', 'y = 2');
    await fs.write('proj/c.m', 'z = 3');
    await _pumpApp(tester, fs);

    await tester.tap(find.text('proj'));
    await tester.pumpAndSettle();
    await tester.longPress(find.text('a.m'));
    await tester.pumpAndSettle();
    await tester.tap(find.text('انتخاب همه'));
    await tester.pumpAndSettle();
    expect(find.text('3 مورد انتخاب شده'), findsOneWidget);
  });

  // r10 — ساخت پوشه در حین حالت paste: کلیپ‌بورد می‌ماند، پوشه ساخته
  // می‌شود، کاربر واردش می‌شود و paste در همان پوشهٔ نو می‌نشیند.
  testWidgets('r10: new folder during paste mode keeps clipboard',
      (tester) async {
    final fs = FakeFsClient()..mkdir('proj');
    await fs.write('proj/a.m', 'x = 1');
    await _pumpApp(tester, fs);

    await tester.tap(find.text('proj'));
    await tester.pumpAndSettle();
    await tester.longPress(find.text('a.m'));
    await tester.pumpAndSettle();
    await tester.tap(find.text('کپی'));
    await tester.pumpAndSettle();

    // در حالت pick، دکمهٔ پوشهٔ جدید در نوار هست؛ toolbar هم دکمهٔ
    // هم‌نام دارد — دکمهٔ نوار باید درست تپ شود. find.descendant در
    // قاب SafeArea پایین (نوار) انتخاب می‌کنیم تا ابهام برود.
    final barBtn = find.descendant(
      of: find.byWidgetPredicate((w) => w is SafeArea),
      matching: find.text('پوشه جدید'),
    );
    await tester.tap(barBtn.last);
    await tester.pumpAndSettle();
    await tester.enterText(find.byType(TextField), 'dest');
    await tester.pumpAndSettle();
    await tester.tap(find.text('باشه'));
    await tester.pumpAndSettle();

    // پوشهٔ نو زیر proj ساخته شد (در proj هستیم) و کلیپ‌بورد فعال ماند
    expect(fs.dirs.contains('proj/dest'), isTrue);
    expect(find.text('1 مورد انتخاب شده'), findsOneWidget);

    // ورود به پوشهٔ نو (لمس پوشه در pick = ورود) و paste همان‌جا
    await tester.tap(find.text('dest'));
    await tester.pumpAndSettle();
    await tester.tap(find.text('چسباندن اینجا'));
    await tester.pumpAndSettle();
    expect(fs.files['proj/dest/a.m'], 'x = 1');
  });

  // r10 — پیش‌نمایش متنی با شماره‌گذاری خط
  testWidgets('r10: text preview shows numbered lines', (tester) async {
    final fs = FakeFsClient()..mkdir('proj');
    await fs.write('proj/notes.txt', 'alpha\nbeta');
    await _pumpApp(tester, fs);

    await tester.tap(find.text('proj'));
    await tester.pumpAndSettle();
    await tester.longPress(find.text('notes.txt'));
    await tester.pumpAndSettle();
    await tester.tap(find.text('پیش‌نمایش'));
    await tester.pumpAndSettle();
    await tester.pump(const Duration(milliseconds: 100));

    // نام فایل در نوار برنامه + خط‌های شماره‌دار
    expect(find.text('notes.txt'), findsWidgets);
    expect(find.text('alpha'), findsOneWidget);
    expect(find.text('beta'), findsOneWidget);
    expect(find.text('1'), findsOneWidget);
    expect(find.text('2'), findsOneWidget);
  });

  // r10 — پیش‌نمایش CSV به جدول با سربرگ
  testWidgets('r10: csv preview renders table with header row',
      (tester) async {
    final fs = FakeFsClient()..mkdir('proj');
    await fs.write('proj/data.csv', 'x,y\n1,2\n3,4');
    await _pumpApp(tester, fs);

    await tester.tap(find.text('proj'));
    await tester.pumpAndSettle();
    await tester.longPress(find.text('data.csv'));
    await tester.pumpAndSettle();
    await tester.tap(find.text('پیش‌نمایش'));
    await tester.pumpAndSettle();
    await tester.pump(const Duration(milliseconds: 100));

    expect(find.byType(DataTable), findsOneWidget);
    expect(find.text('2 ردیف × 2 ستون'), findsOneWidget);
    // سلول‌های جدول (سربرگ + دو ردیف)
    expect(find.text('1'), findsWidgets);
    expect(find.text('4'), findsOneWidget);
  });

  // r10 — پیش‌نمایش تصویر از بایت خام fsReadBytes
  testWidgets('r10: image preview decodes bytes', (tester) async {
    final fs = FakeFsClient()..mkdir('proj');
    // PNG ۱×۱ شفاف (بایت‌های واقعی — Image.memory باید دیکد کند)
    final png = Uint8List.fromList([
      0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A, 0, 0, 0, 0x0D, 0x49,
      0x48, 0x44, 0x52, 0, 0, 0, 1, 0, 0, 0, 1, 8, 6, 0, 0, 0, 0x1F, 0x15,
      0xC4, 0x89, 0, 0, 0, 0x0A, 0x49, 0x44, 0x41, 0x54, 0x78, 0x9C, 0x63,
      0, 1, 0, 0, 5, 0, 1, 0x0D, 0x0A, 0x2D, 0xB4, 0, 0, 0, 0, 0x49, 0x45,
      0x4E, 0x44, 0xAE, 0x42, 0x60, 0x82,
    ]);
    fs.writeBinary('proj/pic.png', png);
    await _pumpApp(tester, fs);

    await tester.tap(find.text('proj'));
    await tester.pumpAndSettle();
    await tester.longPress(find.text('pic.png'));
    await tester.pumpAndSettle();
    await tester.tap(find.text('پیش‌نمایش'));
    await tester.pumpAndSettle();
    await tester.pump(const Duration(milliseconds: 200));

    expect(find.byType(Image), findsOneWidget);
    // r11 — پانوشت حجم (۶۷ بایت PNG آزمایشی)
    expect(find.textContaining('67 B'), findsOneWidget);
  });

  // r11 — لمس فایل = پرش به تب ادیتور (فقط محتوا در پس‌زمینه نمی‌ماند)
  testWidgets('r11: tapping a file jumps to the editor tab', (tester) async {
    final fs = FakeFsClient()..mkdir('proj');
    await fs.write('proj/a.m', 'x = 1');
    await _pumpApp(tester, fs);

    await tester.tap(find.text('proj'));
    await tester.pumpAndSettle();
    await tester.tap(find.text('a.m'));
    await tester.pumpAndSettle();

    // مسیر در سربرگ ادیتور دیده می‌شود (تب فعال شده) و لیست فایل‌ها نیست
    expect(find.text('proj/a.m'), findsOneWidget);
    expect(find.text('a.m'), findsNothing);
  });

  // r11 — «ویرایش در ادیتور» از پیش‌نمایش
  testWidgets('r11: preview edit action opens the file in the editor',
      (tester) async {
    final fs = FakeFsClient()..mkdir('proj');
    await fs.write('proj/notes.txt', 'alpha\nbeta');
    await _pumpApp(tester, fs);

    await tester.tap(find.text('proj'));
    await tester.pumpAndSettle();
    await tester.longPress(find.text('notes.txt'));
    await tester.pumpAndSettle();
    await tester.tap(find.text('پیش‌نمایش'));
    await tester.pumpAndSettle();
    await tester.pump(const Duration(milliseconds: 100));

    await tester.tap(find.byTooltip('ویرایش در ادیتور'));
    await tester.pumpAndSettle();

    // پیش‌نمایش بسته شد و ادیتور با همان فایل باز است
    expect(find.text('notes.txt'), findsNothing);
    expect(find.text('proj/notes.txt'), findsOneWidget);
    // محتوای ادیتور یک TextField با متن کامل چندخطی است
    expect(find.textContaining('alpha'), findsOneWidget);
  });

  // r11 — آیکون نوع فایل (تصویر/کد/جدول) در لیست
  testWidgets('r11: list shows type-aware icons', (tester) async {
    final fs = FakeFsClient()..mkdir('proj');
    final png = Uint8List.fromList([
      0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A, 0, 0, 0, 0x0D, 0x49,
      0x48, 0x44, 0x52, 0, 0, 0, 1, 0, 0, 0, 1, 8, 6, 0, 0, 0, 0x1F, 0x15,
      0xC4, 0x89, 0, 0, 0, 0x0A, 0x49, 0x44, 0x41, 0x54, 0x78, 0x9C, 0x63,
      0, 1, 0, 0, 5, 0, 1, 0x0D, 0x0A, 0x2D, 0xB4, 0, 0, 0, 0, 0x49, 0x45,
      0x4E, 0x44, 0xAE, 0x42, 0x60, 0x82,
    ]);
    fs.writeBinary('proj/pic.png', png);
    await fs.write('proj/a.m', 'x = 1');
    await fs.write('proj/data.csv', 'x,y\n1,2');
    await _pumpApp(tester, fs);

    await tester.tap(find.text('proj'));
    await tester.pumpAndSettle();

    bool hasIcon(CraftIconData d) => find
        .byWidgetPredicate((w) => w is CraftIcon && w.icon == d)
        .evaluate()
        .isNotEmpty;
    expect(hasIcon(CraftIcons.fileImage), isTrue);
    expect(hasIcon(CraftIcons.fileCode), isTrue);
    expect(hasIcon(CraftIcons.fileTable), isTrue);
  });

  // r11 — زیرنویس حجم فایل (به‌جای تکرار مسیر)
  testWidgets('r11: file rows show size subtitle', (tester) async {
    final fs = FakeFsClient()..mkdir('proj');
    await fs.write('proj/a.m', 'x = 1'); // ۵ بایت
    await _pumpApp(tester, fs);

    await tester.tap(find.text('proj'));
    await tester.pumpAndSettle();
    expect(find.textContaining('5 B'), findsOneWidget);
    // مسیر تکرار نمی‌شود (از breadcrumb پیداست)
    expect(find.text('proj/a.m'), findsNothing);
  });

  // r11 — paste روی نام موجود: خودکار «(۱)» — نه خطای E7004 خام
  testWidgets('r11: paste onto existing name auto-renames', (tester) async {
    final fs = FakeFsClient()..mkdir('proj');
    await fs.write('proj/a.m', 'x = 1');
    await _pumpApp(tester, fs);

    await tester.tap(find.text('proj'));
    await tester.pumpAndSettle();
    await tester.longPress(find.text('a.m'));
    await tester.pumpAndSettle();
    await tester.tap(find.text('کپی'));
    await tester.pumpAndSettle();
    await tester.tap(find.text('چسباندن اینجا'));
    await tester.pumpAndSettle();

    expect(fs.files['proj/a.m'], 'x = 1');
    expect(fs.files['proj/a (1).m'], 'x = 1');
    // بدون اسنک‌بار خطا (پیام fs خطا هدر می‌رود اگر خطا بود)
    expect(find.textContaining('MC:E'), findsNothing);
  });

  // r11 — move در همان پوشه = بی‌عمل (قبلاً خطای E7004 می‌داد)
  testWidgets('r11: move into the same folder is a no-op', (tester) async {
    final fs = FakeFsClient()..mkdir('proj');
    await fs.write('proj/a.m', 'x = 1');
    await _pumpApp(tester, fs);

    await tester.tap(find.text('proj'));
    await tester.pumpAndSettle();
    await tester.longPress(find.text('a.m'));
    await tester.pumpAndSettle();
    await tester.tap(find.text('جابه‌جایی'));
    await tester.pumpAndSettle();
    await tester.tap(find.text('چسباندن اینجا'));
    await tester.pumpAndSettle();

    expect(fs.files.containsKey('proj/a.m'), isTrue);
    expect(fs.files.containsKey('proj/a (1).m'), isFalse);
    expect(find.textContaining('MC:E'), findsNothing);
  });

  // r11 — ادیتور: نقطهٔ ذخیره‌نشده پس از تایپ، خاموش پس از سیو
  testWidgets('r11: editor shows dirty dot until saved', (tester) async {
    final fs = FakeFsClient()..mkdir('proj');
    await fs.write('proj/a.m', 'x = 1');
    await _pumpApp(tester, fs);

    await tester.tap(find.text('proj'));
    await tester.pumpAndSettle();
    await tester.tap(find.text('a.m'));
    await tester.pumpAndSettle();
    expect(find.textContaining('●'), findsNothing);

    await tester.enterText(find.byType(TextField), 'y = 2');
    await tester.pumpAndSettle();
    expect(find.textContaining('●'), findsOneWidget);

    await tester.tap(find.byTooltip('ذخیرهٔ .m در پوشهٔ MathCraft'));
    await tester.pumpAndSettle();
    expect(find.textContaining('●'), findsNothing);
    expect(fs.files['proj/a.m'], 'y = 2');
  });

  // r11 — سقف ۵۰۰ ردیف جدول CSV با اعلان
  testWidgets('r11: csv preview caps rendered rows', (tester) async {
    final fs = FakeFsClient()..mkdir('proj');
    final buf = StringBuffer('x,y');
    for (var i = 0; i < 600; i++) {
      buf.write('\n$i,${i * 2}');
    }
    await fs.write('proj/big.csv', buf.toString());
    await _pumpApp(tester, fs);

    await tester.tap(find.text('proj'));
    await tester.pumpAndSettle();
    await tester.longPress(find.text('big.csv'));
    await tester.pumpAndSettle();
    await tester.tap(find.text('پیش‌نمایش'));
    await tester.pumpAndSettle();
    await tester.pump(const Duration(milliseconds: 100));

    expect(find.text('600 ردیف × 2 ستون'), findsOneWidget);
    expect(find.textContaining('ردیف دیگر'), findsOneWidget);
    // ردیف ۵۰۱ (یعنی سلول '501') بریده شده — در جدول نیست
    expect(find.text('501'), findsNothing);
  });

  testWidgets('delete asks for confirmation and removes selected entries',
      (tester) async {
    final fs = FakeFsClient()..mkdir('proj');
    await fs.write('proj/a.m', 'x = 1');
    await fs.write('proj/b.m', 'y = 2');
    await _pumpApp(tester, fs);

    await tester.tap(find.text('proj'));
    await tester.pumpAndSettle();
    await tester.longPress(find.text('a.m'));
    await tester.pumpAndSettle();
    await tester.tap(find.text('b.m'));
    await tester.pumpAndSettle();

    await tester.tap(find.text('حذف'));
    await tester.pumpAndSettle();
    // دیالوگ تأیید (چندگانه — عدد)
    expect(find.text('«2» حذف شود؟'), findsOneWidget);
    await tester.tap(find.text('حذف').last);
    await tester.pumpAndSettle();

    expect(fs.files.containsKey('proj/a.m'), isFalse);
    expect(fs.files.containsKey('proj/b.m'), isFalse);
    // نوار انتخاب بعد از حذف برداشته می‌شود
    expect(find.text('2 مورد انتخاب شده'), findsNothing);
  });

  // r9 — جریان کامل paste: انتخاب → کپی → ناوبری آزاد به مقصد → paste
  testWidgets('r9: copy then free-navigate then paste at destination',
      (tester) async {
    final fs = FakeFsClient()
      ..mkdir('proj')
      ..mkdir('dest');
    await fs.write('proj/a.m', 'x = 1');
    await _pumpApp(tester, fs);

    await tester.tap(find.text('proj'));
    await tester.pumpAndSettle();
    await tester.longPress(find.text('a.m'));
    await tester.pumpAndSettle();

    // کپی → حالت «انتخاب مقصد» باز می‌شود (بدون تایپ مسیر!)
    await tester.tap(find.text('کپی'));
    await tester.pumpAndSettle();
    expect(find.text('کپی — مقصد را انتخاب کنید'), findsOneWidget);
    expect(find.text('چسباندن اینجا'), findsOneWidget);

    // ناوبری آزاد: بازگشت به ریشه با خانه، ورود به dest
    await tester.tap(find.text('خانه'));
    await tester.pumpAndSettle();
    await tester.tap(find.text('dest'));
    await tester.pumpAndSettle();

    // انتخاب‌ها در طول ناوبری حفظ شده‌اند (۱ انتخاب)
    expect(find.text('1 مورد انتخاب شده'), findsOneWidget);

    await tester.tap(find.text('چسباندن اینجا'));
    await tester.pumpAndSettle();
    expect(fs.files['dest/a.m'], 'x = 1');
    // مبدا دست‌نخورده (کپی نه جابه‌جایی)
    expect(fs.files['proj/a.m'], 'x = 1');
    // حالت‌ها پاک شده‌اند — نوار رفت
    expect(find.text('چسباندن اینجا'), findsNothing);
  });

  testWidgets('r9: move to another folder via free navigation',
      (tester) async {
    final fs = FakeFsClient()
      ..mkdir('proj')
      ..mkdir('dest');
    await fs.write('proj/a.m', 'x = 1');
    await _pumpApp(tester, fs);

    await tester.tap(find.text('proj'));
    await tester.pumpAndSettle();
    await tester.longPress(find.text('a.m'));
    await tester.pumpAndSettle();
    await tester.tap(find.text('جابه‌جایی'));
    await tester.pumpAndSettle();
    expect(find.text('جابه‌جایی — مقصد را انتخاب کنید'), findsOneWidget);

    await tester.tap(find.text('خانه'));
    await tester.pumpAndSettle();
    await tester.tap(find.text('dest'));
    await tester.pumpAndSettle();
    await tester.tap(find.text('چسباندن اینجا'));
    await tester.pumpAndSettle();

    expect(fs.files['dest/a.m'], 'x = 1');
    // جابه‌جایی — مبدا خالی شد
    expect(fs.files.containsKey('proj/a.m'), isFalse);
  });

  testWidgets('storage settings page shows roots and opens', (tester) async {
    final fs = FakeFsClient();
    await tester.pumpWidget(
      ProviderScope(
        overrides: [fsProvider.overrideWithValue(fs)],
        child: const MathCraftApp(),
      ),
    );
    await tester.pumpAndSettle();

    await tester.tap(find.byTooltip('تنظیمات ذخیره‌سازی'));
    await tester.pumpAndSettle();
    expect(find.byType(StorageSettingsPage), findsOneWidget);
    expect(find.text('ریشه کاربر'), findsWidgets);
    // هر ریشه دو بار دیده می‌شود: ردیف نمایش + محتوای فیلد ویرایش
    expect(find.text('/fake/root'), findsNWidgets(2));
    expect(find.text('/fake/root/inputs'), findsNWidgets(2));
    expect(find.text('/fake/root/outputs'), findsNWidgets(2));
  });
  testWidgets('storage settings shows shared-storage row on 4-root contract',
      (tester) async {
    final fs = FakeFsClient();
    await tester.pumpWidget(
      ProviderScope(
        overrides: [fsProvider.overrideWithValue(fs)],
        child: const MathCraftApp(),
      ),
    );
    await tester.pumpAndSettle();

    await tester.tap(find.byTooltip('تنظیمات ذخیره‌سازی'));
    await tester.pumpAndSettle();
    // r4 — ردیف حافظهٔ اشتراکی با مسیر external (عضو چهارم قرارداد)
    expect(find.text('حافظهٔ اشتراکی'), findsOneWidget);
    expect(find.text('/fake/shared'), findsOneWidget);
  });

  // r6 — جریان کامل دکمهٔ فعال‌سازی حافظهٔ اشتراکی با Fake مجوز:
  // دکمه → request صفحهٔ All files access → retryExternal → ریشهٔ جدید.
  // (رفتار اندرویدی صفحه، در تست ویجت با Fake شبیه‌سازی می‌شود؛ خود
  // permission_handler فقط روی دستگاه واقعی معنا دارد — سند ۰۸ §۶.)
  group('r6 shared-storage permission flow', () {
    Widget appWith(FsClient fs, ManageStoragePermission perm) =>
        ProviderScope(
          overrides: [
            fsProvider.overrideWithValue(fs),
            manageStoragePermissionProvider.overrideWithValue(perm),
          ],
          child: const MathCraftApp(),
        );

    testWidgets('enable button retries external after grant', (tester) async {
      debugDefaultTargetPlatformOverride = TargetPlatform.android;
      final fs = _ExternalFakeFs();
      var granted = false;
      final perm = _FakePerm(
        onIsGranted: () async => granted,
        onRequest: () async {
          granted = true;
          // کاربر مجوز را در صفحهٔ سیستم داد — حالا فعال‌سازی واقعی
          // می‌شود (شبیه gate: probe فقط بعد از grant موفق است).
          fs.gateGranted = true;
          return true;
        },
      );
      await tester.pumpWidget(appWith(fs, perm));
      await tester.pumpAndSettle();

      // r8 — پاپ‌آپ استارتاپ مجوز (اندرویدِ شبیه‌سازی‌شده + external
      // خاموش) باز می‌شود؛ رد می‌کنیم تا تست مسیر r6 را بگیرد.
      await tester.tap(find.text('انصراف'));
      await tester.pumpAndSettle();

      await tester.tap(find.byTooltip('تنظیمات ذخیره‌سازی'));
      await tester.pumpAndSettle();

      // دکمه در انتهای ListView است — اسکرول تا نمایان شود.
      await tester.scrollUntilVisible(
        find.text('فعال‌سازی حافظهٔ اشتراکی'),
        200,
        scrollable: find.byType(Scrollable).first,
      );
      await tester.tap(find.text('فعال‌سازی حافظهٔ اشتراکی'));
      await tester.pumpAndSettle();
      expect(fs.ensured, isTrue,
          reason: 'r8: enable button activates via ensureExternalEnabled');
      expect(fs.rootInited, isNotNull,
          reason: 'user root re-inited after grant (path is '
              'platform-dependent: /storage/emulated/0/MathCraft on '
              'Android, \$HOME/MathCraft under the linux test host)');
      expect(find.text('ذخیره‌سازی به‌روز شد'), findsOneWidget);
      debugDefaultTargetPlatformOverride = null;
    });

    testWidgets('denied permission keeps app storage + snackbar',
        (tester) async {
      debugDefaultTargetPlatformOverride = TargetPlatform.android;
      final fs = _ExternalFakeFs();
      final perm = _FakePerm(
        onIsGranted: () async => false,
        onRequest: () async => false,
      );
      await tester.pumpWidget(appWith(fs, perm));
      await tester.pumpAndSettle();

      // r8 — پاپ‌آپ استارتاپ مجوز (اندرویدِ شبیه‌سازی‌شده + external
      // خاموش) باز می‌شود؛ رد می‌کنیم تا تست مسیر r6 را بگیرد.
      await tester.tap(find.text('انصراف'));
      await tester.pumpAndSettle();

      await tester.tap(find.byTooltip('تنظیمات ذخیره‌سازی'));
      await tester.pumpAndSettle();

      await tester.scrollUntilVisible(
        find.text('فعال‌سازی حافظهٔ اشتراکی'),
        200,
        scrollable: find.byType(Scrollable).first,
      );
      await tester.tap(find.text('فعال‌سازی حافظهٔ اشتراکی'));
      await tester.pumpAndSettle();
      expect(fs.ensured, isTrue,
          reason: 'r8: activation attempted but is a no-op without grant');
      expect(fs.rootInited, isNull,
          reason: 'denied → user root NOT re-inited (app storage stays)');
      expect(
          find.text(
              'دسترسی «همهٔ فایل‌ها» داده نشد — پروژه‌ها در حافظهٔ اپ می‌مانند.'),
          findsOneWidget);
      debugDefaultTargetPlatformOverride = null;
    });
  });
}

/// Fake مجوز r6 — شمارش فراخوانی‌ها برای ادعاهای تست.
class _FakePerm implements ManageStoragePermission {
  _FakePerm({required this.onIsGranted, required this.onRequest});
  final Future<bool> Function() onIsGranted;
  final Future<bool> Function() onRequest;
  int requests = 0;

  @override
  Future<bool> isGranted() => onIsGranted();

  @override
  Future<bool> request() async {
    requests++;
    return onRequest();
  }
}

/// Fake با external آماده و ریشهٔ قابل انتقال برای جریان r6.
class _ExternalFakeFs extends FakeFsClient {
  _ExternalFakeFs();
  bool _externalReady = false;
  bool retried = false;
  bool ensured = false;
  String? rootInited;

  /// r8 — تا وقتی فعال‌سازی نشده false (دکمه در صفحه می‌ماند)؛
  /// بعد از grant/ensureExternalEnabled true می‌شود (خروجی _load).
  @override
  Future<bool> externalReady() async => _externalReady;

  @override
  Future<api.FsOpResult> retryExternal() async {
    retried = true;
    rootInited = defaultRootPath();
    _externalReady = true;
    return _ok();
  }

  /// r8 — دکمهٔ فعال‌سازی حالا از این می‌گذرد (idempotent-gate)؛ رفتار
  /// مشابه: فعال‌سازی + انتقال ریشهٔ منطقی. «فعال‌سازی» فقط وقتی واقعی
  /// می‌شود که مجوز هم داده شده باشد — شبیه‌سازی gate: بدون grant،
  /// کوشش بی‌اثر می‌ماند (ریشهٔ files-اپ؛ snackbar انکار).
  bool gateGranted = false;
  @override
  Future<api.FsOpResult> ensureExternalEnabled() async {
    ensured = true;
    if (!gateGranted) return _ok(); // بدون مجوز: وضعیت بی‌تغییر
    rootInited = defaultRootPath();
    _externalReady = true;
    return _ok();
  }

  @override
  Future<List<String>> roots() async =>
      ['/storage/emulated/0/MathCraft', 'i', 'o', '/storage/emulated/0'];
}
