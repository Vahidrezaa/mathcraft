import 'dart:io';
import 'dart:typed_data';
import 'dart:ui' as ui;

import 'package:flutter/painting.dart';
import 'package:flutter/widgets.dart';
import 'package:path_provider/path_provider.dart';

import '../../core/io/mathcraft_dir.dart';
import '../../src/rust/api.dart' as api;
import 'package:share_plus/share_plus.dart';

import 'plot_render.dart';

/// خروجی PNG و اشتراک — سند ۰۶ §7.3 (نوار شناور: ذخیره PNG، اشتراک).
///
/// تسک ۵۹: خروجی دیگر اسکرین‌شات ویجت نیست — شکل **مستقل از ویجت** روی
/// بوم ۵۶۰×۴۲۰ (اندازهٔ پیش‌فرض figure متلب) با تم روشن و pixelRatio ۳
/// (۱۶۸۰×۱۲۶۰) رندر می‌شود؛ نتیجه در هر اندازهٔ صفحه یکسان و متلب‌مانند
/// است و chip/لایه‌های تعاملی/زووم کاربر وارد آن نمی‌شوند.
Future<ui.Image> renderFigureToImage(
  api.PlotSpec spec, {
  ui.Size size = kMatlabFigureSize,
  double pixelRatio = 3.0,
}) async {
  final recorder = ui.PictureRecorder();
  final canvas = Canvas(recorder)..scale(pixelRatio);
  paintFigureSpec(canvas, size, spec, brightness: ui.Brightness.light);
  final picture = recorder.endRecording();
  try {
    return await picture.toImage(
      (size.width * pixelRatio).round(),
      (size.height * pixelRatio).round(),
    );
  } finally {
    picture.dispose();
  }
}

Future<Uint8List> imageToPng(ui.Image image) async {
  final data = await image.toByteData(format: ui.ImageByteFormat.png);
  if (data == null) {
    throw StateError('png encoding failed');
  }
  return data.buffer.asUint8List();
}

/// ذخیره در پوشهٔ اسناد اپ (بدون مجوز storage؛ مسیر در SnackBar اعلام
/// می‌شود — اصل صداقت سند ۰۰).
Future<String> savePng(Uint8List png, String fileName) async {
  final dir = await getApplicationDocumentsDirectory();
  final file = File('${dir.path}/$fileName');
  await file.writeAsBytes(png, flush: true);
  return file.path;
}

/// اشتراک — از حافظه، بدون فایل موقت (XFile.fromData).
Future<void> sharePng(Uint8List png, String fileName) async {
  await Share.shareXFiles([
    XFile.fromData(
      png,
      mimeType: 'image/png',
      name: fileName,
    ),
  ]);
}

/// خروجی PDF برداری (گام 3.8 — سند ۰۴ §8): رندر همان شکل در **موتور**
/// (mc-plot::pdf) — نه اسکرین‌شات؛ ذخیره در سندباکس MathCraft (مثل
/// exportgraphics). شکل نبود = خطای صریح.
Future<String> exportFigurePdf(BigInt figureId, String fileName) async {
  final bytes = await api.exportFigurePdf(figureId: figureId);
  if (bytes.isEmpty) {
    throw StateError('figure $figureId not found for PDF export');
  }
  return MathCraftDir.writeOutput(fileName, bytes);
}
