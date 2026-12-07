import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';

import 'package:mathcraft/app.dart';
import 'package:mathcraft/core/fs/fs_service.dart';
import 'package:mathcraft/features/editor/editor_page.dart';
import 'package:mathcraft/features/files/files_page.dart';
import 'package:mathcraft/features/files/storage_settings_page.dart';
import 'package:mathcraft/src/rust/api.dart' as api;

/// کلاینت ساختگی فایل (سند ۰۸ §۶ — همان الگوی FakeEngineClient):
/// درخت درون‌حافظه با ریشه '' و عملیات واقعی روی Map — بدون libmathcraft.so.
class FakeFsClient implements FsClient {
  final dirs = <String>{''};
  final files = <String, String>{};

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
  Future<bool> externalReady() async => true;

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

void main() {
  setUp(() {
    openFileNotifier.value = null;
  });

  testWidgets('files tab lists entries and navigates folders', (tester) async {
    final fs = FakeFsClient()..mkdir('proj');
    await fs.write('proj/a.m', 'x = 1');
    await fs.write('b.txt', 'hi');
    await _pumpApp(tester, fs);

    expect(find.byType(FilesPage), findsOneWidget);
    expect(find.text('proj'), findsOneWidget);
    // در ریشه path==name است → عنوان ردیف + زیرنویس مسیر = دو Text هم‌متن
    expect(find.text('b.txt'), findsNWidgets(2));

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

  testWidgets('long-press opens action sheet with all operations',
      (tester) async {
    final fs = FakeFsClient()..mkdir('proj');
    await fs.write('proj/a.m', 'x = 1');
    await _pumpApp(tester, fs);

    await tester.tap(find.text('proj'));
    await tester.pumpAndSettle();
    await tester.longPress(find.text('a.m'));
    await tester.pumpAndSettle();

    // شیت در ارتفاع کم اسکرول می‌خورد — همهٔ آیتم‌ها در درخت هستند
    expect(find.text('تغییر نام'), findsOneWidget);
    expect(find.text('کپی'), findsOneWidget);
    expect(find.text('جابه‌جایی (مسیر را بنویسید)'), findsOneWidget);
    expect(find.text('مشخصات'), findsOneWidget);
    expect(find.text('حذف'), findsOneWidget);
  });

  testWidgets('delete asks for confirmation and removes entry',
      (tester) async {
    final fs = FakeFsClient()..mkdir('proj');
    await fs.write('proj/a.m', 'x = 1');
    await _pumpApp(tester, fs);

    await tester.tap(find.text('proj'));
    await tester.pumpAndSettle();
    await tester.longPress(find.text('a.m'));
    await tester.pumpAndSettle();
    final deleteItem = find.text('حذف').last;
    await tester.scrollUntilVisible(
      deleteItem,
      120,
      scrollable: find.byType(Scrollable).last,
    );
    await tester.pumpAndSettle();
    await tester.tap(deleteItem);
    await tester.pumpAndSettle();
    // دیالوگ تأیید
    expect(find.text('«a.m» حذف شود؟'), findsOneWidget);
    await tester.tap(find.text('حذف').last);
    await tester.pumpAndSettle();

    expect(fs.files.containsKey('proj/a.m'), isFalse);
    expect(find.text('a.m'), findsNothing);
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
}
