import 'dart:typed_data';
import 'dart:async';

import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:flutter_rust_bridge/flutter_rust_bridge.dart' as frb;

import 'package:mathcraft/app.dart';
import 'package:mathcraft/core/rust/engine_client.dart';
import 'package:mathcraft/core/rust/engine_provider.dart';
import 'package:mathcraft/src/rust/api.dart' show PlotFigure;

/// موتور ساختگی برای `clc` (تسک ۶۰): هر اجرا با رویدادهای از پیش تعیین‌شده
/// به Done می‌رسد — تست ترتیب دقیق رویدادها را کنترل می‌کند.
class _ScriptedEngine implements EngineClient {
  late StreamController<ScriptEvent> _controller;

  /// هر اجرا جریان تازهٔ تک‌مشترکی می‌گیرد (قرارداد v2: یک stream به ازای هر run).
  @override
  Stream<ScriptEvent> runScript(String code) {
    _controller = StreamController<ScriptEvent>();
    return _controller.stream;
  }

  /// پایان اجرای جاری با رویدادهای `events` (مسیر Done قرارداد v2).
  void finish(List<ConsoleEvent> events) {
    _controller.add(
      ScriptEvent_Done(
        result: EvalResult(
          closedFigures: frb.Uint64List(0),
          jobId: BigInt.one,
          consoleEvents: events,
          plots: const [],
          workspaceDelta: WorkspaceDelta(changed: const []),
          status: JobStatus.done,
          durationMs: BigInt.from(1),
          filesWritten: const [],
        ),
      ),
    );
  }

  @override
  Future<EvalResult> evaluateLine(String code) async =>
      throw UnimplementedError();

  @override
  Future<bool> cancelActive() async => false;

  @override
  Future<List<PlotFigure>> getPlots() async => const [];

  @override
  Future<List<VarSummary>> workspaceVars() async => const [];

  @override
  Future<int> clearWorkspace() async => 0;

  @override
  Future<void> vfsRegister(String name, Uint8List bytes) async {}
}

Future<void> _run(
  WidgetTester tester,
  _ScriptedEngine engine,
  String code,
  List<ConsoleEvent> events,
) async {
  await tester.enterText(find.byType(TextField), code);
  await tester.tap(find.byTooltip('اجرا'));
  await tester.pump(); // collectLiveRun مشترک می‌شود
  engine.finish(events);
  await tester.pumpAndSettle();
}

const _oldOutput = 'ans =\n     2\n';
const _fresh = 'fresh\n';
const _more = 'more\n';

void main() {
  testWidgets('clc: تاریخچه و خروجیِ پیش از آن پاک می‌شود، بعد از آن می‌ماند',
      (tester) async {
    final engine = _ScriptedEngine();
    await tester.pumpWidget(
      ProviderScope(
        overrides: [engineProvider.overrideWithValue(engine)],
        child: const MathCraftApp(),
      ),
    );
    await tester.pumpAndSettle();

    // اجرای ۱: خروجی معمولی در تاریخچه می‌نشیند
    await _run(tester, engine, '1+1', const [
      ConsoleEvent_Print(text: _oldOutput),
    ]);
    expect(find.text('1+1'), findsOneWidget);
    expect(find.text(_oldOutput), findsOneWidget);

    // اجرای ۲: خروجیِ قبل از clc و کل تاریخچه می‌روند؛ فقط بعد از clc می‌ماند
    await _run(tester, engine, "disp('old'); clc; disp('fresh')", const [
      ConsoleEvent_Print(text: 'old\n'),
      ConsoleEvent_ClearConsole(),
      ConsoleEvent_Print(text: _fresh),
    ]);
    expect(find.text(_fresh), findsOneWidget);
    expect(find.text('old\n'), findsNothing);
    expect(find.text(_oldOutput), findsNothing);
    expect(find.text('1+1'), findsNothing);
    // خط فرمانِ خودِ clc هم پاک شده (رفتار متلب: پنجرهٔ فرمان کاملاً خالی)
    expect(find.text("disp('old'); clc; disp('fresh')"), findsNothing);

    // اجرای ۳: بدون clc تاریخچه حفظ می‌شود
    await _run(tester, engine, "disp('more')", const [
      ConsoleEvent_Print(text: _more),
    ]);
    expect(find.text(_fresh), findsOneWidget);
    expect(find.text(_more), findsOneWidget);
  });

  testWidgets('clc و سپس خطا: کنسول خالی است و فقط خطا دیده می‌شود',
      (tester) async {
    final engine = _ScriptedEngine();
    await tester.pumpWidget(
      ProviderScope(
        overrides: [engineProvider.overrideWithValue(engine)],
        child: const MathCraftApp(),
      ),
    );
    await tester.pumpAndSettle();

    await _run(tester, engine, 'x = 1', const [
      ConsoleEvent_Print(text: 'x =\n     1\n'),
    ]);
    expect(find.text('x =\n     1\n'), findsOneWidget);

    await _run(tester, engine, 'clc; undefined_fn()', [
      const ConsoleEvent_ClearConsole(),
      ConsoleEvent_Error(
        err: McError(
          id: 'MC:E1001_UNDEFINED_VARIABLE',
          line: 1,
          col: 5,
          messageEn: "undefined variable 'undefined_fn'",
          messageFa: 'متغیر تعریف‌نشده «undefined_fn»',
        ),
      ),
    ]);
    expect(find.text('x =\n     1\n'), findsNothing);
    // کارت خطا پیام زبان فعال (فارسی) را نشان می‌دهد
    expect(find.text('متغیر تعریف‌نشده «undefined_fn»'), findsOneWidget);
  });
}
