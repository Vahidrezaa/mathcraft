import 'dart:typed_data';
import 'dart:convert' show utf8;

import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:flutter_rust_bridge/flutter_rust_bridge.dart' as frb;
import 'package:mathcraft/app.dart';
import 'package:mathcraft/core/fs/fs_service.dart';
import 'package:mathcraft/core/rust/engine_client.dart';
import 'package:mathcraft/core/rust/engine_provider.dart';
import 'package:mathcraft/src/rust/api.dart' as api;

/// تست‌های ذخیره/بازکردن اسکریپت ادیتور — بازنویسی برای قرارداد task61:
/// ذخیره از فاساد sandbox شده mc-fs می‌گذرد (fs منبع حقیقت) و همان مسیر
/// با نام پایه در VFS موتور ثبت می‌شود تا `run('name.m')` کنسول کار کند
/// (D-39). بازکردن فقط از تب فایل‌ها می‌آید (openFileNotifier).
///
/// طراحی (درس هنگِ پیشین): dart:io واقعی داخل fake-async کامل نمی‌شود؛
/// پس درز FsClient با کلاینت حافظه‌ای فیک می‌گیرد — بدون IO و بدون .so
/// (سند ۰۸ §۶ — الگوی FakeEngineClient).

class FakeFsClient implements FsClient {
  final files = <String, String>{};

  @override
  Future<api.FsListResult> list(String path) async => api.FsListResult(
        listing: const api.FsListing(entries: [], truncated: false),
        error: null,
      );

  @override
  Future<api.FsOpResult> mkdir(String path) async => _ok();

  @override
  Future<api.FsOpResult> createFile(String path) async => _ok();

  @override
  Future<api.FsOpResult> write(String path, String text) async {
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
    final t = files[path] ?? '';
    return api.FsReadBytesResult(
        bytes: t.isEmpty ? null : Uint8List.fromList(t.codeUnits),
        error: files.containsKey(path) ? null : "MC:E7002_FS_NOT_FOUND: file '$path' not found");
  }

  @override
  Future<api.FsOpResult> append(String path, String text) async {
    files[path] = (files[path] ?? '') + text;
    return _ok();
  }

  @override
  Future<api.FsOpResult> delete(String path) async => _ok();

  @override
  Future<api.FsOpResult> move(String from, String to) async => _ok();

  @override
  Future<api.FsOpResult> copy(String from, String to) async => _ok();

  @override
  Future<api.FsOpResult> initRoot(String root) async => _ok();

  @override
  Future<api.FsOpResult> setAuxRoot(String which, String path) async => _ok();

  @override
  Future<api.FsOpResult> initExternal(String external) async => _ok();

  @override
  Future<api.FsOpResult> retryExternal() async => _ok();

  @override
  Future<bool> externalReady() async => false;

  @override
  Future<api.FsOpResult> ensureExternalEnabled() async => _ok();

  @override
  Future<List<String>> roots() async => const [];

  api.FsOpResult _ok() => api.FsOpResult_Ok();
}

class _RecordingEngine implements EngineClient {
  final calls = <(String, Uint8List)>[];

  // گام 5.1 — بازرس متغیرها: Fakeهای قدیمی workspace خالی می‌دهند
  @override
  Future<List<VarSummary>> workspaceVars() async => const [];

  @override
  Future<int> clearWorkspace() async => 0;

  @override
  Future<EvalResult> evaluateLine(String code) async => _result(code);

  @override
  Stream<ScriptEvent> runScript(String code) async* {
    yield ScriptEvent_Done(result: _result(code));
  }

  EvalResult _result(String code) => EvalResult(
        closedFigures: frb.Uint64List(0),
        jobId: BigInt.from(1),
        consoleEvents: const [],
        plots: const [],
        workspaceDelta: WorkspaceDelta(changed: const []),
        filesWritten: const [],
        status: JobStatus.done,
        durationMs: BigInt.from(1),
      );

  @override
  Future<List<api.PlotFigure>> getPlots() async => const [];

  @override
  Future<bool> cancelActive() async => false;

  @override
  Future<void> vfsRegister(String name, Uint8List bytes) async {
    calls.add((name, bytes));
  }
}

void main() {
  late FakeFsClient fs;
  late _RecordingEngine engine;

  setUp(() {
    fs = FakeFsClient();
    engine = _RecordingEngine();
    openFileNotifier.value = null;
  });

  tearDown(() {
    openFileNotifier.value = null;
  });

  Future<void> pumpApp(WidgetTester tester) async {
    await tester.pumpWidget(
      ProviderScope(
        overrides: [
          engineProvider.overrideWithValue(engine),
          fsProvider.overrideWithValue(fs),
        ],
        child: const MathCraftApp(),
      ),
    );
    await tester.pumpAndSettle();
    await tester.tap(find.text('ادیتور'));
    await tester.pumpAndSettle();
  }

  TextField codeField(WidgetTester tester) =>
      tester.widget<TextField>(find.byType(TextField).first);

  testWidgets('save writes .m to sandbox and registers with the engine',
      (tester) async {
    await pumpApp(tester);
    await tester.enterText(find.byType(TextField).first, 'q = 5;');

    await tester.tap(find.byTooltip('ذخیرهٔ .m در پوشهٔ MathCraft'));
    await tester.pumpAndSettle();
    // دیالوگ ذخیره با نام — قرارداد task61 (مسیر داخل ریشهٔ کاربر)
    expect(find.text('ذخیره'), findsOneWidget);

    await tester.enterText(
      find.descendant(
          of: find.byType(AlertDialog), matching: find.byType(TextField)),
      'notes.m',
    );
    await tester.tap(find.text('باشه'));
    await tester.pumpAndSettle();

    // fs منبع حقیقت + ثبت VFS موتور با نام پایه و همان بایت‌ها (D-39)
    expect(fs.files['notes.m'], 'q = 5;');
    expect(engine.calls, hasLength(1));
    expect(engine.calls[0].$1, 'notes.m');
    expect(engine.calls[0].$2, Uint8List.fromList(utf8.encode('q = 5;')));
    expect(find.textContaining('ذخیره شد'), findsOneWidget);
  });

  testWidgets('save appends .m extension when missing', (tester) async {
    await pumpApp(tester);
    await tester.enterText(find.byType(TextField).first, 'y = 2');

    await tester.tap(find.byTooltip('ذخیرهٔ .m در پوشهٔ MathCraft'));
    await tester.pumpAndSettle();
    await tester.enterText(
      find.descendant(
          of: find.byType(AlertDialog), matching: find.byType(TextField)),
      'myscript',
    );
    await tester.tap(find.text('باشه'));
    await tester.pumpAndSettle();

    expect(fs.files.containsKey('myscript'), isFalse);
    expect(fs.files['myscript.m'], 'y = 2');
    expect(engine.calls[0].$1, 'myscript.m');
  });

  testWidgets('open loads an existing sandbox script into the editor',
      (tester) async {
    await pumpApp(tester);
    await fs.write('proj/a.m', 'x = 1');

    // بازکردن = push از تب فایل‌ها روی openFileNotifier (بدون await بین تب‌ها)
    openFileNotifier.value = 'proj/a.m';
    await tester.pumpAndSettle();

    expect(find.textContaining('>> proj/a.m'), findsOneWidget);
    expect(codeField(tester).controller!.text, 'x = 1');

    // ذخیره بعدی روی همان مسیر باز می‌نویسد و در موتور هم ثبت می‌شود
    await tester.tap(find.byTooltip('ذخیرهٔ .m در پوشهٔ MathCraft'));
    await tester.pumpAndSettle();
    expect(fs.files['proj/a.m'], 'x = 1');
    expect(engine.calls.map((c) => c.$1), contains('a.m'));
  });

  testWidgets('open with empty sandbox explains itself honestly',
      (tester) async {
    await pumpApp(tester);

    openFileNotifier.value = 'missing.m';
    await tester.pumpAndSettle();

    // fail-soft: پیام ساختاریافتهٔ fs، نه کرش (عنوان دوزبانه + جزئیات)
    expect(find.textContaining('مسیر پیدا نشد'), findsOneWidget);
    expect(codeField(tester).controller!.text, isEmpty);
  });
}
