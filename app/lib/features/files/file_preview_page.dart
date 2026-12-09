import 'dart:typed_data';

import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';

import '../../core/cds/cds_tokens.dart';
import '../../core/fs/fs_service.dart';
import '../../core/icons/craft_icons.dart';
import '../../l10n/app_localizations.dart';
import '../../state/plots_state.dart';
import 'fs_errors.dart';

/// r10 — پیش‌نمایش فایل (فقط‌خواندنی، بدون ورود به ادیتور):
/// - متن/کد (.m/.txt/.md/…) → کادر monospace با شماره‌گذاری تا سقف
///   ۲۰۰۰ خط + راهنمای برش خواندن (سقف ۲MB موتور fs)
/// - CSV/TSV (.csv/.tsv/.tab) → جدول با سربرگ از ردیف اول + شمارش
///   ردیف/ستون؛ ستون‌ها LTR (دادهٔ عددی/متنی فنی)
/// - تصویر (.png/.jpg/.jpeg/.gif/.webp/.bmp) → Image.memory از
///   بایت خام fsReadBytes (بدون فایل‌سیستم خام)
/// - دودویی بزرگ/ناشناخته → پیام واضح + سرآین hex کوچک (۶۴ بایت)
/// خطاها دوزبانه با fs_errors؛ ملاحظهٔ سقف ۲MB با پیام اکشن‌پذیر.
class FilePreviewPage extends ConsumerStatefulWidget {
  const FilePreviewPage({super.key, required this.entry});

  final FsEntry entry;

  @override
  ConsumerState<FilePreviewPage> createState() => _FilePreviewPageState();
}

class _FilePreviewPageState extends ConsumerState<FilePreviewPage> {
  String? _text;
  Uint8List? _bytes;
  String? _error;
  bool _loading = true;

  static const _textExts = <String>[
    'm', 'txt', 'md', 'json', 'yaml', 'yml', 'toml', 'ini', 'cfg', 'log', 'csv',
    'tsv', 'tab', 'xml', 'html', 'css', 'js', 'ts', 'sh', 'py',
  ];
  static const _imageExts = <String>[
    'png', 'jpg', 'jpeg', 'gif', 'webp', 'bmp',
  ];

  bool get _isCsv {
    final e = widget.entry.ext.toLowerCase();
    return e == 'csv' || e == 'tsv' || e == 'tab';
  }

  bool get _isImage => _imageExts.contains(widget.entry.ext.toLowerCase());

  @override
  void initState() {
    super.initState();
    _load();
  }

  Future<void> _load() async {
    final fs = ref.read(fsProvider);
    final e = widget.entry;
    if (_isImage) {
      final r = await fs.readBytes(e.path);
      if (!mounted) return;
      setState(() {
        _loading = false;
        _bytes = r.bytes;
        _error = r.error;
      });
      return;
    }
    if (!_textExts.contains(e.ext.toLowerCase())) {
      // نوع ناشناخته — همچنان بایت خام می‌خوانیم تا سرآین hex بدهیم
      final r = await fs.readBytes(e.path);
      if (!mounted) return;
      setState(() {
        _loading = false;
        _bytes = r.bytes;
        _error = r.error;
      });
      return;
    }
    final r = await fs.read(e.path);
    if (!mounted) return;
    setState(() {
      _loading = false;
      _text = r.text;
      _error = r.error;
    });
  }

  @override
  Widget build(BuildContext context) {
    final e = widget.entry;
    final l10n = AppLocalizations.of(context)!;
    return Scaffold(
      appBar: AppBar(
        title: Text(e.name),
        actions: [
          // r11 — پرش به ادیتور برای متن‌های قابل ویرایش (شامل csv —
          // ویرایش متنی جدول مجاز است)؛ تصویر/دودویی ویرایش ندارند.
          if (_textExts.contains(e.ext.toLowerCase()))
            IconButton(
              tooltip: l10n.filesPreviewEdit,
              onPressed: _openInEditor,
              icon: const CraftIcon(CraftIcons.navEditor),
            ),
          IconButton(
            tooltip: l10n.filesRetry,
            onPressed: () {
              setState(() {
                _loading = true;
                _error = null;
                _text = null;
                _bytes = null;
              });
              _load();
            },
            icon: const CraftIcon(CraftIcons.actionRefresh),
          ),
        ],
      ),
      body: _loading
          ? const Center(child: CircularProgressIndicator())
          : _error != null
              ? _ErrorBody(error: _error!, onRetry: _load)
              : _body(context),
    );
  }

  /// r11 — «ویرایش در ادیتور»: بافر ادیتور را با همین مسیر پر می‌کند و
  /// با پرش تب (activeTabProvider) پیش‌نمایش را می‌بندد — همان مسیر
  /// رسمی openFileNotifier که فایل‌منیجر استفاده می‌کند؛ بدون مسیر موازی.
  void _openInEditor() {
    openFileNotifier.value = widget.entry.path;
    ref.read(activeTabProvider.notifier).state = kEditorTabIndex;
    Navigator.of(context).pop();
  }

  Widget _body(BuildContext context) {
    final l10n = AppLocalizations.of(context)!;
    if (_isImage) return _imageBody(l10n);
    if (_isCsv) return _csvBody(l10n);
    if (_bytes != null && _text == null) return _hexBody(l10n);
    return _textBody(l10n);
  }

  // — تصویر —
  Widget _imageBody(AppLocalizations l10n) {
    final b = _bytes;
    if (b == null || b.isEmpty) {
      return Center(child: Text(l10n.filesPreviewEmpty));
    }
    return InteractiveViewer(
      maxScale: 8,
      child: Center(
        child: Padding(
          padding: const EdgeInsets.all(CdsDimens.gutterPortrait / 2),
          // r11 — پانوشت حجم فایل زیر تصویر (اعداد LTR — دادهٔ فنی).
          child: Column(
            mainAxisSize: MainAxisSize.min,
            children: [
              Flexible(child: Image.memory(b)),
              const SizedBox(height: 8),
              Text(
                _fmtSize(b.length),
                style: TextStyle(
                  color: Theme.of(context).colorScheme.onSurfaceVariant,
                  fontSize: 12,
                ),
              ),
            ],
          ),
        ),
      ),
    );
  }

  /// فرمت حجم — همان قاعدهٔ زیرنویس لیست فایل‌منیجر (r11).
  static String _fmtSize(int bytes) {
    if (bytes < 1024) return '$bytes B';
    if (bytes < 1024 * 1024) {
      return '${(bytes / 1024).toStringAsFixed(1)} KB';
    }
    return '${(bytes / (1024 * 1024)).toStringAsFixed(1)} MB';
  }

  // — متن —
  Widget _textBody(AppLocalizations l10n) {
    final t = _text;
    if (t == null || t.isEmpty) {
      return Center(child: Text(l10n.filesPreviewEmpty));
    }
    final all = t.split('\n');
    const cap = 2000;
    final shown = all.length > cap;
    final lines = shown ? all.sublist(0, cap) : all;
    return Column(
      children: [
        Expanded(
          child: Directionality(
            textDirection: TextDirection.ltr,
            child: ListView.builder(
              padding: const EdgeInsets.all(8),
              itemCount: lines.length,
              itemBuilder: (context, i) => Row(
                crossAxisAlignment: CrossAxisAlignment.start,
                children: [
                  SizedBox(
                    width: 44,
                    child: Text(
                      '${i + 1}',
                      textAlign: TextAlign.end,
                      style: TextStyle(
                        fontSize: 11,
                        color: Theme.of(context).colorScheme.onSurfaceVariant,
                        fontFamily: 'monospace',
                      ),
                    ),
                  ),
                  const SizedBox(width: 10),
                  Expanded(
                    child: Text(
                      lines[i],
                      style: const TextStyle(
                        fontFamily: 'monospace',
                        fontSize: 13,
                        height: 1.5,
                      ),
                    ),
                  ),
                ],
              ),
            ),
          ),
        ),
        if (shown)
          Padding(
            padding: const EdgeInsets.all(8),
            child: Text(
              l10n.filesPreviewTruncated(lines.length),
              style: TextStyle(
                color: Theme.of(context).colorScheme.onSurfaceVariant,
                fontSize: 12,
              ),
            ),
          ),
      ],
    );
  }

  // — CSV/TSV —
  Widget _csvBody(AppLocalizations l10n) {
    final t = _text;
    if (t == null || t.isEmpty) {
      return Center(child: Text(l10n.filesPreviewEmpty));
    }
    final delim = widget.entry.ext.toLowerCase() == 'csv' ? ',' : '\t';
    final rows = const CsvParser().parse(t, delim);
    if (rows.isEmpty) return Center(child: Text(l10n.filesPreviewEmpty));
    final header = rows.first;
    final data = rows.length > 1 ? rows.sublist(1) : const <List<String>>[];
    // r11 — سقف رندر جدول: DataTable همهٔ ردیف‌ها را یکجا می‌سازد؛ CSV
    // ۲ مگابایتی می‌تواند ۵۰هزار ردیف داشته باشد → jank/OOM. ۵۰۰ ردیف
    // اول + اعلان (داده کامل در ادیتور باز می‌شود).
    const rowCap = 500;
    final capped = data.length > rowCap;
    final visible = capped ? data.sublist(0, rowCap) : data;
    return Column(
      children: [
        Padding(
          padding: const EdgeInsets.all(8),
          child: Text(
            // توجه: gen-l10n پارامترها را الفبایی می‌سازد (cols, rows) —
            // ترتیب فراخوانی باید همان باشد (باگ نمایش r10: جدول غیرمتعارف
            // ردیف/ستون جابجا نشان می‌داد؛ تست 2×2 متبسمانه سبز بود).
            l10n.filesPreviewCsvStats(header.length, data.length),
            style: TextStyle(
              color: Theme.of(context).colorScheme.onSurfaceVariant,
              fontSize: 12,
            ),
          ),
        ),
        Expanded(
          child: Directionality(
            textDirection: TextDirection.ltr,
            child: SingleChildScrollView(
              scrollDirection: Axis.vertical,
              child: SingleChildScrollView(
                scrollDirection: Axis.horizontal,
                child: DataTable(
                  headingRowHeight: 40,
                  columns: [
                    for (var c = 0; c < header.length; c++)
                      DataColumn(
                        label: Text(
                          header[c],
                          style: const TextStyle(
                              fontFamily: 'monospace', fontSize: 12),
                        ),
                      ),
                  ],
                  rows: [
                    for (final r in visible)
                      DataRow(
                        cells: [
                          for (var c = 0; c < header.length; c++)
                            DataCell(Text(
                              c < r.length ? r[c] : '',
                              style: const TextStyle(
                                  fontFamily: 'monospace', fontSize: 12),
                            )),
                        ],
                      ),
                  ],
                ),
              ),
            ),
          ),
        ),
        if (capped)
          Padding(
            padding: const EdgeInsets.all(8),
            child: Text(
              l10n.filesPreviewCsvTruncated(data.length - visible.length),
              style: TextStyle(
                color: Theme.of(context).colorScheme.onSurfaceVariant,
                fontSize: 12,
              ),
            ),
          ),
      ],
    );
  }

  // — دودویی ناشناخته —
  Widget _hexBody(AppLocalizations l10n) {
    final b = _bytes!;
    final head = b.take(64).toList();
    final hex = head.map((x) => x.toRadixString(16).padLeft(2, '0')).join(' ');
    return Center(
      child: Padding(
        padding: const EdgeInsets.all(CdsDimens.gutterPortrait),
        child: Column(
          mainAxisSize: MainAxisSize.min,
          children: [
            CraftIcon(
              CraftIcons.actionInfo,
              size: 48,
              color: Theme.of(context).colorScheme.onSurfaceVariant,
            ),
            const SizedBox(height: 12),
            Text(
              l10n.filesPreviewBinary,
              textAlign: TextAlign.center,
            ),
            const SizedBox(height: 8),
            Directionality(
              textDirection: TextDirection.ltr,
              child: Text(
                hex,
                style: const TextStyle(fontFamily: 'monospace', fontSize: 11),
              ),
            ),
          ],
        ),
      ),
    );
  }
}

class _ErrorBody extends StatelessWidget {
  const _ErrorBody({required this.error, required this.onRetry});

  final String error;
  final Future<void> Function() onRetry;

  @override
  Widget build(BuildContext context) {
    final scheme = Theme.of(context).colorScheme;
    final l10n = AppLocalizations.of(context)!;
    return Center(
      child: Padding(
        padding: const EdgeInsets.all(CdsDimens.gutterPortrait),
        child: Column(
          mainAxisSize: MainAxisSize.min,
          children: [
            CraftIcon(CraftIcons.navFiles, size: 48, color: scheme.error),
            const SizedBox(height: 12),
            Text(
              fsErrorTitle(context, error),
              style: Theme.of(context)
                  .textTheme
                  .titleMedium
                  ?.copyWith(color: scheme.error),
              textAlign: TextAlign.center,
            ),
            const SizedBox(height: 4),
            Directionality(
              textDirection: TextDirection.ltr,
              child: Text(
                fsErrorDetail(error),
                style: TextStyle(
                  color: scheme.onSurfaceVariant,
                  fontSize: 12,
                  height: 1.7,
                ),
                textAlign: TextAlign.center,
              ),
            ),
            const SizedBox(height: 16),
            OutlinedButton.icon(
              onPressed: () => onRetry(),
              icon: CraftIcon(CraftIcons.actionRefresh, size: 18),
              label: Text(l10n.filesRetry),
            ),
          ],
        ),
      ),
    );
  }
}

/// پارسر CSV سبک داخل اپ — مقدمات است: کوتیشن "..." با «""»،
/// سطرهای خالی نادیده؛ بدون وابستگی بیرونی (سیاست zero-dep پروژه).
class CsvParser {
  const CsvParser();

  List<List<String>> parse(String text, String delimiter) {
    final rows = <List<String>>[];
    var row = <String>[];
    var cell = StringBuffer();
    var inQuotes = false;
    for (var i = 0; i < text.length; i++) {
      final ch = text[i];
      if (inQuotes) {
        if (ch == '"') {
          if (i + 1 < text.length && text[i + 1] == '"') {
            cell.write('"');
            i++;
          } else {
            inQuotes = false;
          }
        } else {
          cell.write(ch);
        }
      } else if (ch == '"') {
        inQuotes = true;
      } else if (ch == delimiter) {
        row.add(cell.toString());
        cell = StringBuffer();
      } else if (ch == '\n' || ch == '\r') {
        if (cell.isNotEmpty || row.isNotEmpty) {
          row.add(cell.toString());
          rows.add(row);
          row = <String>[];
          cell = StringBuffer();
        }
        // \r\n: \r اول می‌آید و flush می‌کند؛ \n بعدی با سلولِ خالی
        // نادیده گرفته می‌شود (شرط cell.isEmpty && row.isEmpty)
      } else {
        cell.write(ch);
      }
    }
    if (cell.isNotEmpty || row.isNotEmpty) {
      row.add(cell.toString());
      rows.add(row);
    }
    return rows;
  }
}
