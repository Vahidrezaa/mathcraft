import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';

import '../../core/cds/cds_tokens.dart';
import '../../core/icons/craft_icons.dart';
import '../console/console_page.dart';
import '../editor/editor_page.dart';
import '../empty/empty_tabs.dart';
import '../plots/plots_page.dart';
import '../vars/vars_page.dart';
import '../files/files_page.dart';
import '../files/storage_settings_page.dart';
import '../../l10n/app_localizations.dart';
import '../../state/app_settings.dart';
import '../../state/plots_state.dart';

/// پوسته ناوبری پرتره — ۶ تب (سند ۰۶ بخش ۵.۱ + task61 تب فایل‌ها).
/// لنداسکیپ/تبلت (ریل کناری و سه‌پنل) با breakpoint در همین فایل توسعه می‌یابد
/// (قاعده سند ۰۲ بخش ۱۱ بند ۵: جداسازی Layout برای آمادگی دسکتاپ).
class AppShell extends ConsumerStatefulWidget {
  const AppShell({super.key});

  @override
  ConsumerState<AppShell> createState() => _AppShellState();
}

class _AppShellState extends ConsumerState<AppShell> {
  int _index = 0;

  static const _tabIcons = [
    CraftIcons.navConsole,
    CraftIcons.navEditor,
    CraftIcons.navFiles,
    CraftIcons.navPlots,
    CraftIcons.navVars,
    CraftIcons.navLearn,
  ];

  /// هر شش صفحه همیشه زنده می‌مانند (بازخورد P0.2 — لگ تب‌سوییچ):
  /// IndexedStack به‌جای AnimatedSwitcher؛ سوییچ آنی است، state هر تب
  /// (مثلاً تاریخچه کنسول) حفظ می‌شود و ساخت مجدد صفحه‌ها حذف می‌شود.
  /// لیست const = بدون rebuild فرزندان هنگام هر build پوسته.
  static const _pages = <Widget>[
    ConsolePage(),
    EditorPage(),
    FilesPage(),
    PlotsTab(),
    // گام 5.1 — تب متغیرها فعال شد (سند ۰۶ §7.4): بازرس فضای کار
    VarsPage(),
    LearnTab(),
  ];

  @override
  Widget build(BuildContext context) {
    final l10n = AppLocalizations.of(context)!;
    final scheme = Theme.of(context).colorScheme;

    return Scaffold(
      appBar: AppBar(
        title: Text(l10n.appTitle),
        actions: [
          IconButton(
            tooltip: l10n.storageTitle,
            onPressed: () => Navigator.of(context).push(
              MaterialPageRoute<void>(builder: (_) => const StorageSettingsPage()),
            ),
            icon: const CraftIcon(CraftIcons.actionSettings),
          ),
          IconButton(
            tooltip: l10n.themeTooltip,
            onPressed: () {
              final notifier = ref.read(themeModeProvider.notifier);
              notifier.state = notifier.state == ThemeMode.dark
                  ? ThemeMode.light
                  : ThemeMode.dark;
            },
            icon: const CraftIcon(CraftIcons.actionTheme),
          ),
          IconButton(
            tooltip: l10n.languageTooltip,
            onPressed: () {
              final notifier = ref.read(localeProvider.notifier);
              notifier.state = notifier.state.languageCode == 'fa'
                  ? const Locale('en')
                  : const Locale('fa');
            },
            icon: const CraftIcon(CraftIcons.actionLang),
          ),
          const SizedBox(width: 4),
        ],
      ),
      body: IndexedStack(
        index: _index,
        children: _pages,
      ),
      bottomNavigationBar: NavigationBar(
        selectedIndex: _index,
        onDestinationSelected: (i) {
          // باگ 3.5.2 (گزارش کاربر): IndexedStack تب‌ها را با فوکوسِ
          // زنده نگه می‌دارد؛ بدون unfocus، بستن شیت/دیالوگ در تب دیگر
          // (مثل info نمودار) فوکوس و کیبورد را به TextField تب پشتی —
          // ادیتور — برمی‌گرداند.
          FocusManager.instance.primaryFocus?.unfocus();
          setState(() => _index = i);
          ref.read(activeTabProvider.notifier).state = i;
        },
        destinations: [
          for (var i = 0; i < _tabIcons.length; i++)
            NavigationDestination(
              icon: CraftIcon(_tabIcons[i]),
              label: _tabLabel(i, l10n),
              selectedIcon: CraftIcon(
                _tabIcons[i],
                color: scheme.primary,
              ),
            ),
        ],
      ),
    );
  }

  String _tabLabel(int i, AppLocalizations l10n) => switch (i) {
        0 => l10n.navConsole,
        1 => l10n.navEditor,
        2 => l10n.navFiles,
        3 => l10n.navPlots,
        4 => l10n.navVars,
        _ => l10n.navLearn,
      };
}

/// حالت فشار همه عناصر تعاملی CDS: scale 0.98 در ۸۰ms (سند ۰۶ §2.4 —
/// «هر عنصر تعاملی، بدون استثنا؛ این حس زنده بودن را می‌سازد»).
class CdsPressable extends StatefulWidget {
  const CdsPressable({
    super.key,
    required this.onTap,
    required this.child,
  });

  final VoidCallback? onTap;
  final Widget child;

  @override
  State<CdsPressable> createState() => _CdsPressableState();
}

class _CdsPressableState extends State<CdsPressable> {
  bool _pressed = false;

  @override
  Widget build(BuildContext context) {
    return GestureDetector(
      onTapDown: widget.onTap == null
          ? null
          : (_) => setState(() => _pressed = true),
      onTapUp: (_) => setState(() => _pressed = false),
      onTapCancel: () => setState(() => _pressed = false),
      onTap: widget.onTap,
      child: AnimatedScale(
        scale: _pressed ? CdsDimens.pressScale : 1.0,
        duration: CdsMotion.press,
        curve: Curves.easeOut,
        child: widget.child,
      ),
    );
  }
}
