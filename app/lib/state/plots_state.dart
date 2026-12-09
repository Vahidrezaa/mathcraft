import 'package:flutter_riverpod/flutter_riverpod.dart';

import '../core/rust/engine_provider.dart';
import '../src/rust/api.dart' as api;

/// تب فعال پوسته — نمودار با فعال‌شدن تب، فهرست شکل‌ها را pull می‌کند
/// (مدل pull سند ۰۲ §7؛ push در EvalResult.plots برای به‌روزرسانی فوری).
final activeTabProvider = StateProvider<int>((ref) => 0);

/// اندیس ثابت تب ادیتور در پوسته (کنسول=۰، ادیتور=۱، فایل‌ها=۲، ...) —
/// r11: فایل‌منیجر/پیش‌نمایش با تنظیم activeTabProvider به این مقدار
/// به ادیتور پرش می‌کنند؛ shell گوش می‌دهد و IndexedStack را می‌چرخاند.
const int kEditorTabIndex = 1;

/// وضعیت شکل‌ها — pull از موتور؛ ترتیب = ترتیب ساخت.
///
/// خطای pull را نگه می‌داریم تا UI حالت واقعی نشان دهد (اصل صداقت) —
/// مثلاً وقتی libmathcraft.so بارگذاری نشده (تست‌ها/دسکتاپ).
class PlotsState {
  const PlotsState({
    required this.figures,
    required this.error,
  });

  final List<api.PlotFigure> figures;
  final Object? error;

  static const empty = PlotsState(figures: [], error: null);

  /// id شکل تازه‌ترین (بیشترین `touchSeq` موتور) — همان که متلب «جاری»
  /// می‌داند و صفحه پیش‌فرض نشان می‌دهد (رفع عیب «شکل قدیمی می‌ماند»).
  BigInt? get latestFigureId {
    if (figures.isEmpty) return null;
    var best = figures.first;
    for (final f in figures) {
      if (f.touchSeq > best.touchSeq) best = f;
    }
    return best.figureId;
  }
}

class PlotsNotifier extends Notifier<PlotsState> {
  @override
  PlotsState build() => PlotsState.empty;

  /// pull کامل از موتور — در فعال‌شدن تب نمودار.
  Future<void> refresh() async {
    try {
      final figures = await ref.read(engineProvider).getPlots();
      state = PlotsState(figures: figures, error: null);
    } catch (e) {
      // موتور در دسترس نیست (دسکتاپ/تست) — حالت خالی با پیام، نه کرش
      state = PlotsState(figures: state.figures, error: e);
    }
  }

  /// push محلی نتیجهٔ یک اجرا — بدون رفت‌وبرگشت FFI (EvalResult.plots و
  /// `closedFigures` از `close`/`close all`).
  void applyResult(
    List<api.PlotFigure> plots, {
    List<BigInt> closedFigures = const [],
  }) {
    if (plots.isEmpty && closedFigures.isEmpty) return;
    final merged = {...state.figures};
    for (final id in closedFigures) {
      merged.removeWhere((f) => f.figureId == id);
    }
    for (final p in plots) {
      merged.removeWhere((f) => f.figureId == p.figureId);
      merged.add(p);
    }
    final ordered = merged.toList()
      ..sort((a, b) => a.figureId.compareTo(b.figureId));
    state = PlotsState(figures: ordered, error: null);
  }

  /// push از نتیجهٔ یک اجرا — `EvalResult.plots` + `closedFigures`
  /// (همان لحظهٔ Done، پیش از آنکه کاربر تب نمودار را ببیند).
  void applyEvalResult(api.EvalResult result) => applyResult(
        result.plots,
        closedFigures: result.closedFigures.toList(),
      );
}

final plotsProvider =
    NotifierProvider<PlotsNotifier, PlotsState>(PlotsNotifier.new);
