import 'dart:typed_data';

import 'package:flutter/material.dart';
import 'package:flutter_localizations/flutter_localizations.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:flutter_rust_bridge/flutter_rust_bridge.dart' as frb;

import 'package:mathcraft/core/rust/engine_client.dart';
import 'package:mathcraft/core/rust/engine_provider.dart';
import 'package:mathcraft/features/vars/vars_page.dart';
import 'package:mathcraft/l10n/app_localizations.dart';
import 'package:mathcraft/src/rust/api.dart' show PlotFigure;
import 'package:mathcraft/state/plots_state.dart';

/// موتور ساختگی بازرس — فقط قراردادهای گام 5.1؛ بقیهٔ اعضا بی‌اثر.
class _InspectorFake implements EngineClient {
  _InspectorFake(this._vars);

  List<VarSummary> _vars;
  int clearCalls = 0;
  int workspaceVarsCalls = 0;
  bool failVars = false;

  void setVars(List<VarSummary> v) => _vars = v;

  // گام 5.1 — بازرس متغیرها
  @override
  Future<List<VarSummary>> workspaceVars() async {
    workspaceVarsCalls++;
    if (failVars) throw StateError('engine not booted');
    return _vars;
  }

  @override
  Future<int> clearWorkspace() async {
    clearCalls++;
    _vars = const [];
    return _vars.length;
  }

  @override
  Future<void> vfsRegister(String name, Uint8List bytes) async {}

  @override
  Future<EvalResult> evaluateLine(String code) async => _emptyResult();

  @override
  Stream<ScriptEvent> runScript(String code) async* {
    yield ScriptEvent_Done(result: _emptyResult());
  }

  @override
  Future<List<PlotFigure>> getPlots() async => const [];

  @override
  Future<bool> cancelActive() async => false;
}

EvalResult _emptyResult() => EvalResult(
  closedFigures: frb.Uint64List(0),
      jobId: BigInt.from(1),
      consoleEvents: const [],
      plots: const [],
      workspaceDelta: WorkspaceDelta(changed: const []),
      status: JobStatus.done,
      durationMs: BigInt.from(1),
      filesWritten: const [],
    );

VarSummary _mat({
  required String name,
  required int rows,
  required int cols,
  List<double>? values,
  String cls = 'double',
}) =>
    VarSummary(
      name: name,
      class_: cls,
      shape: Uint32List.fromList([rows, cols]),
      preview: Float64List.fromList(
        values ??
            List.generate(rows * cols, (i) => i + 0.5 + (i % 7 == 0 ? 0.1 : 0)),
      ),
    );

Future<ProviderContainer> _pumpPage(
  WidgetTester tester, {
  _InspectorFake? fake,
  Locale locale = const Locale('fa'),
}) async {
  final f = fake ?? _InspectorFake(const []);
  late ProviderContainer container;
  await tester.pumpWidget(
    ProviderScope(
      overrides: [engineProvider.overrideWithValue(f)],
      child: MaterialApp(
        localizationsDelegates: const [
          AppLocalizations.delegate,
          GlobalMaterialLocalizations.delegate,
          GlobalWidgetsLocalizations.delegate,
          GlobalCupertinoLocalizations.delegate,
        ],
        supportedLocales: const [Locale('fa'), Locale('en')],
        locale: locale,
        home: const Scaffold(body: VarsPage()),
      ),
    ),
  );
  container = ProviderScope.containerOf(
    tester.element(find.byType(VarsPage)),
  );
  await tester.pumpAndSettle();
  return container;
}

void main() {
  testWidgets('cards render name, shape and localized class', (tester) async {
    await _pumpPage(
      tester,
      fake: _InspectorFake([
        _mat(name: 'A', rows: 3, cols: 3),
        _mat(name: 'msg', rows: 1, cols: 5, values: const [], cls: 'char'),
        _mat(name: 'T', rows: 1, cols: 1, values: const [], cls: 'struct'),
      ]),
    );

    expect(find.text('A'), findsOneWidget);
    expect(find.text('3×3'), findsOneWidget);
    // پیش‌فرض فارسی — برچسب کلاس‌ها
    expect(find.text('double'), findsOneWidget);
    expect(find.text('char'), findsOneWidget);
    expect(find.text('struct'), findsOneWidget);
  });

  testWidgets('name filter narrows the list', (tester) async {
    await _pumpPage(
      tester,
      fake: _InspectorFake([
        _mat(name: 'alpha', rows: 1, cols: 1),
        _mat(name: 'beta', rows: 1, cols: 1),
      ]),
    );

    await tester.enterText(find.byType(TextField), 'alp');
    await tester.pumpAndSettle();

    expect(find.text('alpha'), findsOneWidget);
    expect(find.text('beta'), findsNothing);
  });

  testWidgets('empty workspace shows the practical welcome state',
      (tester) async {
    await _pumpPage(tester);

    expect(find.text('هنوز متغیری نیست'), findsOneWidget);
    expect(find.textContaining('A = 2*ones(3)'), findsOneWidget);
  });

  testWidgets('engine unavailable renders a clear message, not a crash',
      (tester) async {
    final fake = _InspectorFake(const [])..failVars = true;
    await _pumpPage(tester, fake: fake);

    expect(find.textContaining('موتور هنوز روشن نشده'), findsOneWidget);
  });

  testWidgets('detail sheet shows formatted grid for a small matrix',
      (tester) async {
    await _pumpPage(
      tester,
      fake: _InspectorFake([
        _mat(
          name: 'A',
          rows: 2,
          cols: 2,
          values: const [3.14159265, 2.5, 100000.0, 0.000025],
        ),
      ]),
    );

    await tester.tap(find.text('A'));
    await tester.pumpAndSettle();

    // formatCell: صحیح = فرم صحیح؛ اعشاری = ۵ رقم معنادار؛ بیرون بازه = علمی
    // (همین مقدارها هم در جدول کوچک کارت و هم در گرید شیت دیده می‌شوند ×2)
    expect(find.text('3.1416'), findsNWidgets(2));
    expect(find.text('2.5'), findsNWidgets(2));
    expect(find.text('100000'), findsNWidgets(2));
    expect(find.text('2.500e-5'), findsNWidgets(2));
  });

  testWidgets('big matrix falls back to a virtualized preview window',
      (tester) async {
    final preview = List.generate(256, (i) => i.toDouble());
    await _pumpPage(
      tester,
      fake: _InspectorFake([
        _mat(
          name: 'big',
          rows: 10000,
          cols: 10000,
          values: preview,
        ),
      ]),
    );

    await tester.tap(find.text('big'));
    await tester.pumpAndSettle();

    // یادداشت صداقت + اندیس اول مرئی (کارت هم شکل 10000×10000 را دارد)
    expect(find.textContaining('نمایش 256'), findsOneWidget);
    expect(find.text('0'), findsWidgets);

    // مجازی‌سازی: فقط اندیس‌های باز-شده ساخته می‌شوند؛ اسکرول به میانهٔ پنجره
    // (itemExtent=26 → درگ 3000px ≈ اندیس 115؛ ردیف‌های 115..133 مرئی)
    await tester.drag(find.byType(ListView).last, const Offset(0, -3000));
    await tester.pumpAndSettle();
    expect(find.text('120'), findsWidgets);
  });

  testWidgets('clear asks for confirmation and reports the count',
      (tester) async {
    final fake = _InspectorFake([
      _mat(name: 'A', rows: 1, cols: 1),
      _mat(name: 'B', rows: 1, cols: 1),
    ]);
    await _pumpPage(tester, fake: fake);

    await tester.tap(find.byTooltip('پاک‌سازی فضای کار'));
    await tester.pumpAndSettle();

    expect(find.text('همهٔ متغیرها پاک شوند؟'), findsOneWidget);
    await tester.tap(find.text('پاک شود'));
    await tester.pumpAndSettle();

    expect(fake.clearCalls, 1);
    expect(find.textContaining('متغیر پاک شد'), findsOneWidget);
    // پس از پاک‌سازی، حالت خالی عملی برمی‌گردد
    expect(find.text('هنوز متغیری نیست'), findsOneWidget);
  });

  testWidgets('a vector row gets a sparkline painter', (tester) async {
    await _pumpPage(
      tester,
      fake: _InspectorFake([
        _mat(name: 'v', rows: 1, cols: 8),
      ]),
    );

    expect(find.byType(CustomPaint), findsWidgets);
  });

  testWidgets('activating the tab re-pulls the workspace (pull model)',
      (tester) async {
    final fake = _InspectorFake(const []);
    final container = await _pumpPage(tester, fake: fake);
    final before = fake.workspaceVarsCalls;

    container.read(activeTabProvider.notifier).state = VarsPage.varsTabIndex;
    await tester.pumpAndSettle();

    expect(fake.workspaceVarsCalls, greaterThan(before));
  });

  testWidgets('English locale renders English chrome', (tester) async {
    await _pumpPage(
      tester,
      locale: const Locale('en'),
      fake: _InspectorFake([_mat(name: 'A', rows: 2, cols: 2)]),
    );

    expect(find.text('Filter by name'), findsOneWidget);
    expect(find.text('double'), findsOneWidget);
  });
}
