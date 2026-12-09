import 'package:flutter/material.dart';
import 'package:flutter_svg/flutter_svg.dart';

/// Craft Icons — مجموعه آیکون اختصاصی CDS (سند ۰۶ بخش ۲.۵).
///
/// قانون مطلق: **ایموجی هرگز جایگزین آیکون نمی‌شود** و آیکون فقط از همین
/// مجموعه می‌آید. ترکیب با Material Icons پیش‌فرض ممنوع (anti-pattern ۸).
class CraftIconData {
  const CraftIconData(this.name, {this.mirrorsInRtl = false});

  /// نام فایل SVG در `assets/icons/` (`ic_<domain>_<name>.svg`).
  final String name;

  /// آیکون‌های جهت‌دار در فارسی mirror می‌شوند؛ آیکون‌های جهانی هرگز (سند ۰۶ §2.5).
  final bool mirrorsInRtl;
}

class CraftIcons {
  CraftIcons._();

  // ناوبری (۵) — سند ۰۶ بخش ۵.۱
  static const navConsole = CraftIconData('ic_nav_console');
  static const navEditor = CraftIconData('ic_nav_editor');
  static const navPlots = CraftIconData('ic_nav_plots');
  static const navVars = CraftIconData('ic_nav_vars');
  static const navLearn = CraftIconData('ic_nav_learn');
  static const navFiles = CraftIconData('ic_nav_files');

  // اکشن‌های اصلی P0
  static const actionRun = CraftIconData('ic_action_run');
  static const actionStop = CraftIconData('ic_action_stop');
  static const actionCopy = CraftIconData('ic_action_copy');
  static const actionSettings = CraftIconData('ic_action_settings');
  static const actionTheme = CraftIconData('ic_action_theme');
  static const actionLang = CraftIconData('ic_action_lang');
  static const actionClear = CraftIconData('ic_action_clear');
  static const actionHistory = CraftIconData('ic_action_history');
  // بازرس متغیرها (گام 5.1 — سند ۰۶ §7.4): فیلتر نام + به‌روزرسانی دستی
  static const actionSearch = CraftIconData('ic_action_search');
  static const actionRefresh = CraftIconData('ic_action_refresh');

  // اکشن‌های نمودار (P3-a — سند ۰۶ §7.3 نوار شناور)
  static const actionSave = CraftIconData('ic_action_save');
  static const actionShare = CraftIconData('ic_action_share');
  static const actionInfo = CraftIconData('ic_action_info');
  static const plotList = CraftIconData('ic_plot_list');
  // فایل‌منیجر task61 — سند ۰۶ §2.5 (ترکیب Material Icons ممنوع)
  static const actionNewFolder = CraftIconData('ic_action_new_folder');
  static const actionNewFile = CraftIconData('ic_action_new_file');
  static const actionRename = CraftIconData('ic_action_rename');
  static const actionMove = CraftIconData('ic_action_move');
  static const actionDelete = CraftIconData('ic_action_delete');

  /// r11 — آیکون‌های نوع فایل در لیست/پیش‌نمایش فایل‌منیجر (سبک همان ست:
  /// stroke=currentColor؛ رنگ فقط از توکن‌های تم).
  static const fileCode = CraftIconData('ic_file_code');
  static const fileTable = CraftIconData('ic_file_table');
  static const fileImage = CraftIconData('ic_file_image');
}

/// ویجت آیکون CDS — SVG با `currentColor` (رنگ فقط از توکن‌ها می‌آید؛
/// رنگ هاردکد داخل فایل SVG ممنوع و با lint چک می‌شود — سند ۰۶ §2.5).
class CraftIcon extends StatelessWidget {
  const CraftIcon(
    this.icon, {
    super.key,
    this.size = 24,
    this.color,
  });

  final CraftIconData icon;
  final double size;
  final Color? color;

  @override
  Widget build(BuildContext context) {
    final effectiveColor = color ?? Theme.of(context).iconTheme.color;
    final rtl = Directionality.of(context) == TextDirection.rtl;

    Widget svg = SvgPicture.asset(
      'assets/icons/${icon.name}.svg',
      width: size,
      height: size,
      colorFilter: effectiveColor == null
          ? null
          : ColorFilter.mode(effectiveColor, BlendMode.srcIn),
    );

    if (icon.mirrorsInRtl && rtl) {
      svg = Transform.flip(flipX: true, child: svg);
    }
    return svg;
  }
}
