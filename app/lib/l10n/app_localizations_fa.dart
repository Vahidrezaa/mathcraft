import 'app_localizations.dart';

// ignore_for_file: type=lint

/// The translations for Persian (`fa`).
class AppLocalizationsFa extends AppLocalizations {
  AppLocalizationsFa([String locale = 'fa']) : super(locale);

  @override
  String get appTitle => 'MathCraft';

  @override
  String get navConsole => 'کنسول';

  @override
  String get navEditor => 'ادیتور';

  @override
  String get navPlots => 'نمودار';

  @override
  String get navVars => 'متغیرها';

  @override
  String get navLearn => 'آموزش';

  @override
  String get themeTooltip => 'جابه‌جایی بین حالت مدرن و آشنا';

  @override
  String get themeModern => 'حالت مدرن';

  @override
  String get themeFamiliar => 'حالت آشنا';

  @override
  String get languageTooltip => 'تغییر زبان';

  @override
  String get consoleInputHint => 'یک عبارت بنویسید…';

  @override
  String get consoleEmptyTitle => 'اولین دستورت را امتحان کن';

  @override
  String get consoleEmptyHint => 'یک نمونه را لمس کن — واقعاً روی موتور Rust اجرا می‌شود';

  @override
  String get runTooltip => 'اجرا';

  @override
  String get stopTooltip => 'توقف';

  @override
  String get copyTooltip => 'کپی';

  @override
  String get copiedToClipboard => 'در حافظه کپی شد';

  @override
  String suggestionLabel(String name) {
    return 'منظورتان «$name» بود؟';
  }

  @override
  String errorTitle(String code) {
    return 'خطای $code';
  }

  @override
  String errorPosition(int line, int col) {
    return 'سطر $line، ستون $col';
  }

  @override
  String get emptyLearnTitle => 'مستندات و درس‌ها با مایل‌استون P5 می‌آیند';

  @override
  String get emptyLearnHint => 'دوزبانه، آفلاین، با مثال‌های قابل اجرا.';

  @override
  String get editorHint => '% کد به سبک متلب — دکمهٔ اجرا کل بافر را اجرا می‌کند';

  @override
  String get editorOutputTitle => 'خروجی';

  @override
  String get editorEmptyOutput => 'خروجی اجرا اینجا می‌آید. فایل‌های تابع فوراً ثبت می‌شوند — در تب کنسول صدا بزنیدشان.';

  @override
  String get editorClearTooltip => 'پاک‌کردن ادیتور';

  @override
  String get editorSaveTooltip => 'ذخیرهٔ .m در پوشهٔ MathCraft';

  @override
  String get editorOpenTooltip => 'بازکردن اسکریپت .m';

  @override
  String get editorSaveTitle => 'ذخیرهٔ اسکریپت';

  @override
  String get editorSaveNameHint => 'نام فایل (script.m)';

  @override
  String get editorSaveAction => 'ذخیره';

  @override
  String get editorCancelAction => 'انصراف';

  @override
  String get editorOpenTitle => 'بازکردن اسکریپت';

  @override
  String get editorNoScripts => 'هنوز فایل .m‌ای در پوشهٔ MathCraft نیست — اول یکی ذخیره کنید';

  @override
  String editorSavedTo(String path) {
    return 'ذخیره شد: $path';
  }

  @override
  String editorOpened(String name) {
    return 'باز شد: $name';
  }

  @override
  String consoleFilesSaved(int count, String names) {
    return '$count فایل در پوشهٔ MathCraft ذخیره شد: $names';
  }

  @override
  String get plotsEmptyTitle => 'هنوز نموداری نیست';

  @override
  String get plotsEmptyHint => 'در کنسول plot(...) اجرا کنید — شکل‌ها همین‌جا می‌آیند.';

  @override
  String get plotsEngineError => 'موتور در دسترس نیست';

  @override
  String plotsFigureLabel(int n) {
    return 'شکل $n';
  }

  @override
  String get plotsListTooltip => 'فهرست شکل‌ها';

  @override
  String get plotsPdfTooltip => 'خروجی PDF برداری (رندر در موتور)';

  @override
  String get plotsSaveTooltip => 'ذخیرهٔ PNG';

  @override
  String get plotsShareTooltip => 'اشتراک PNG';

  @override
  String get plotsInfoTooltip => 'اطلاعات شکل';

  @override
  String plotsSavedTo(String path) {
    return 'PNG ذخیره شد: $path';
  }

  @override
  String plotsExportFailed(String error) {
    return 'خروجی ناموفق: $error';
  }

  @override
  String get plotsInfoTitle => 'اطلاعات شکل';

  @override
  String get plotsInfoFigureId => 'شناسهٔ شکل';

  @override
  String get plotsInfoKind => 'نوع';

  @override
  String get plotsInfoSeries => 'سری‌ها';

  @override
  String get plotsInfoPoints => 'نقاط رسم‌شده';

  @override
  String get plotsInfoRawPoints => 'نقاط خام (نزد موتور)';

  @override
  String get plotsCrosshairHint => 'تپ روی نقطه = پایش مقدار · نگه‌داشتن = crosshair · کشیدن = جابه‌جایی · دو انگشت = زوم · دو تپ = بازنشانی.';

  @override
  String get plotsNot3dTitle => 'نمودار میدانِ برداری (quiver) در به‌روزرسانی بعدی می‌آید';

  @override
  String get plotsNot3dHint => 'surf/mesh/contour/contourf/plot3 از v3 (گام 3.8) رندر می‌شوند — فقط quiver مانده.';

  @override
  String get plotsSubplotNote => 'Subplot — سلول‌ها در این نسخه فقط‌نمایش‌اند.';

  @override
  String get plotsKindLine => 'خط';

  @override
  String get plotsKindScatter => 'پراکنده';

  @override
  String get plotsKindBar => 'میله‌ای';

  @override
  String get plotsKindHist => 'هیستوگرام';

  @override
  String get plotsKindArea => 'سطح';

  @override
  String get plotsKindFill => 'چندضلعی';

  @override
  String get plotsKindPolar => 'قطبی';

  @override
  String get plotsKindError => 'نوار خطا';

  @override
  String get plotsKindQuiver => 'برداری';

  @override
  String get plotsKind3d => 'سه‌بعدی';

  @override
  String get plotsKindSubplot => 'چندقابی';

  @override
  String get varsSearchHint => 'فیلتر بر اساس نام';

  @override
  String get varsEmptyTitle => 'هنوز متغیری نیست';

  @override
  String get varsEmptyHint => 'در کنسول یک متغیر بسازید تا همین‌جا دیده شود. نمونه: A = 2*ones(3).';

  @override
  String get varsNoMatchTitle => 'موردی مطابق فیلتر نیست';

  @override
  String get varsEngineUnavailable => 'موتور هنوز روشن نشده. اول یک فرمان در کنسول اجرا کنید.';

  @override
  String get varsRefreshTooltip => 'به‌روزرسانی';

  @override
  String get varsClearTooltip => 'پاک‌سازی فضای کار';

  @override
  String get varsClearConfirmTitle => 'همهٔ متغیرها پاک شوند؟';

  @override
  String get varsClearConfirmText => 'همهٔ متغیرهای فضای کار حذف می‌شوند. این کار برگشت‌پذیر نیست.';

  @override
  String get varsClearConfirmYes => 'پاک شود';

  @override
  String get varsCancel => 'انصراف';

  @override
  String varsClearedToast(int count) {
    return '$count متغیر پاک شد';
  }

  @override
  String get varsClassDouble => 'double';

  @override
  String get varsClassChar => 'char';

  @override
  String get varsClassStruct => 'struct';

  @override
  String get varsClassSym => 'سمبولیک (sym)';

  @override
  String get varsClassCell => 'لیست cell';

  @override
  String get varsClassFnHandle => 'هندل تابع';

  @override
  String varsPreviewLimitedNote(int shown, int total) {
    return 'نمایش $shown مقدار اول از $total مقدار (ترتیب ستون‌به‌ستون). نمای کامل در گام بعدی P5 می‌آید.';
  }

  @override
  String get varsNoPreviewNote => 'این کلاس هنوز پیش‌نمایش عددی ندارد — فقط فراداده.';

  @override
  String get navFiles => 'فایل‌ها';

  @override
  String get filesHome => 'خانه';

  @override
  String get filesEmpty => 'این‌جا خالی است — یک پوشه یا فایل بسازید';

  @override
  String get filesTruncated => 'بیش از ۵۰۰ مورد — فقط ۵۰۰ مورد اول نمایش داده می‌شود';

  @override
  String get filesNewFolder => 'پوشه جدید';

  @override
  String get filesNewFile => 'فایل جدید';

  @override
  String get filesRename => 'تغییر نام';

  @override
  String get filesCopy => 'کپی';

  @override
  String get filesMove => 'جابه‌جایی';

  @override
  String get filesPaste => 'چسباندن اینجا';

  @override
  String get filesPasteCancel => 'انصراف انتخاب';

  @override
  String get filesSelectAll => 'انتخاب همه';

  @override
  String get filesPreview => 'پیش‌نمایش';

  @override
  String get filesPreviewTitle => 'پیش‌نمایش فایل';

  @override
  String get filesPreviewEmpty => 'فایل خالی است';

  @override
  String filesPreviewTruncated(Object count) {
    return '$count خط دیگر — فقط ۲۰۰۰ خط اول نمایش داده می‌شود';
  }

  @override
  String filesPreviewCsvStats(Object cols, Object rows) {
    return '$rows ردیف × $cols ستون';
  }

  @override
  String get filesPreviewBinary => 'پیش‌نمایش این نوع پشتیبانی نمی‌شود — سرآین دودویی:';

  @override
  String get filesPreviewEdit => 'ویرایش در ادیتور';

  @override
  String filesPreviewCsvTruncated(Object count) {
    return '$count ردیف دیگر — ۵۰۰ ردیف اول نمایش داده می‌شود (دادهٔ کامل در ادیتور)';
  }

  @override
  String filesSelectCount(Object count) {
    return '$count مورد انتخاب شده';
  }

  @override
  String get filesMoveModeTitle => 'جابه‌جایی — مقصد را انتخاب کنید';

  @override
  String get filesCopyModeTitle => 'کپی — مقصد را انتخاب کنید';

  @override
  String get filesDeleteTitle => 'حذف';

  @override
  String filesDeleteConfirm(Object name) {
    return '«$name» حذف شود؟';
  }

  @override
  String get filesCancel => 'انصراف';

  @override
  String get filesProperties => 'مشخصات';

  @override
  String get filesPropPath => 'مسیر';

  @override
  String get filesPropType => 'نوع';

  @override
  String get filesPropFolder => 'پوشه';

  @override
  String get filesPropFile => 'فایل';

  @override
  String get filesPropSize => 'اندازه';

  @override
  String get storageTitle => 'تنظیمات ذخیره‌سازی';

  @override
  String get storageRoot => 'ریشه کاربر';

  @override
  String get storageInput => 'پوشه ورودی';

  @override
  String get storageOutput => 'پوشه خروجی';

  @override
  String get storageRootField => 'ریشه کاربر (مسیر مطلق)';

  @override
  String get storageRootHelper => 'هر چیزی که موتور می‌خواند/می‌نویسد داخل همین پوشه می‌ماند';

  @override
  String get storageSave => 'اعمال';

  @override
  String get storageSaved => 'ذخیره‌سازی به‌روز شد';

  @override
  String get storageSandboxNote => 'همه‌ی دسترسی فایل‌ها به ریشه‌های بالا sandbox شده است. مسیرهای نسبی اسکریپت‌ها (readtext/writetext) نسبت به ریشه کاربر resolve می‌شوند، نه کل حافظه دستگاه.';

  @override
  String get storageExternal => 'حافظهٔ اشتراکی';

  @override
  String get storageExternalOff => 'فعال نشده';

  @override
  String get storageExternalReadyNote => 'حافظهٔ اشتراکی فعال است: پوشهٔ MathCraft شما در ریشهٔ حافظهٔ دستگاه (/storage/emulated/0/MathCraft) است — در فایل‌منیجرهای دیگر دیده می‌شود و با بروزرسانی یا حذف/نصب مجدد برنامه پاک نمی‌شود.';

  @override
  String get storageExternalPermissionNote => 'حافظهٔ اشتراکی فعال نشده. در این نسخهٔ اندروید سوییچ مجوز زیر «مجوزها» نیست (آن صفحه به‌طرز طراحی‌شده خالی دیده می‌شود): دکمهٔ بالا را بزنید — صفحهٔ «همهٔ فایل‌ها» سیستم را مستقیم برای MathCraft باز می‌کند. بعد از دادن مجوز، MathCraft پروژه‌هایتان را بی‌درنگ به /storage/emulated/0/MathCraft می‌برد (بدون نیاز به بستن و بازکردن برنامه) — با بروزرسانی و حذف اپ حفظ می‌شوند و از فایل‌منیجرهای دیگر قابل دسترس‌اند.';

  @override
  String get storageEnableExternal => 'فعال‌سازی حافظهٔ اشتراکی';

  @override
  String get storagePermDenied => 'دسترسی «همهٔ فایل‌ها» داده نشد — پروژه‌ها در حافظهٔ اپ می‌مانند.';

  @override
  String get filesOk => 'باشه';

  @override
  String get filesOpened => 'باز شد — به تب ادیتور بروید';

  @override
  String get fsErrSandbox => 'خارج از ریشه‌های مجاز';

  @override
  String get fsErrNotFound => 'مسیر پیدا نشد';

  @override
  String get fsErrNotDir => 'پوشه نیست';

  @override
  String get fsErrExists => 'از قبل وجود دارد';

  @override
  String get fsErrInvalidPath => 'مسیر نامعتبر';

  @override
  String get fsErrTooLarge => 'فایل بیش از حد بزرگ است';

  @override
  String get fsErrIo => 'خطای سیستم فایل';

  @override
  String get editorSave => 'ذخیره';

  @override
  String get editorSaved => 'فایل ذخیره شد';

  @override
  String get editorSaveAsTitle => 'ذخیره با نام — مسیر داخل ریشه کاربر';

  @override
  String get storageInputField => 'پوشه ورودی (داخل ریشه)';

  @override
  String get storageOutputField => 'پوشه خروجی (داخل ریشه)';

  @override
  String get storageAuxHelper => 'باید داخل ریشه کاربر باشد';

  @override
  String get filesNameHintFolder => 'مثلاً my-projects';

  @override
  String get filesNameHintFile => 'مثلاً notes.m';

  @override
  String get filesRetry => 'تلاش دوباره';

  @override
  String get storageStartupPermTitle => 'اجازهٔ دسترسی به حافظهٔ مشترک؟';

  @override
  String get storageStartupPermBody => 'پروژه‌های MathCraft در حافظهٔ مشترک دستگاه (/storage/emulated/0/MathCraft) نگه داشته می‌شوند تا با بروزرسانی اپ پاک نشوند و در فایل‌منیجرهای دیگر هم دیده شوند. «فعال‌سازی» را بزنید تا سوییچ «همهٔ فایل‌ها» سیستم برای MathCraft باز شود — همه‌چیز بی‌درنگ فعال می‌شود، بدون نیاز به بستن و بازکردن برنامه.';
}
