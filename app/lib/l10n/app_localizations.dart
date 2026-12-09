import 'dart:async';

import 'package:flutter/foundation.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_localizations/flutter_localizations.dart';
import 'package:intl/intl.dart' as intl;

import 'app_localizations_en.dart';
import 'app_localizations_fa.dart';

// ignore_for_file: type=lint

/// Callers can lookup localized strings with an instance of AppLocalizations
/// returned by `AppLocalizations.of(context)`.
///
/// Applications need to include `AppLocalizations.delegate()` in their app's
/// `localizationDelegates` list, and the locales they support in the app's
/// `supportedLocales` list. For example:
///
/// ```dart
/// import 'l10n/app_localizations.dart';
///
/// return MaterialApp(
///   localizationsDelegates: AppLocalizations.localizationsDelegates,
///   supportedLocales: AppLocalizations.supportedLocales,
///   home: MyApplicationHome(),
/// );
/// ```
///
/// ## Update pubspec.yaml
///
/// Please make sure to update your pubspec.yaml to include the following
/// packages:
///
/// ```yaml
/// dependencies:
///   # Internationalization support.
///   flutter_localizations:
///     sdk: flutter
///   intl: any # Use the pinned version from flutter_localizations
///
///   # Rest of dependencies
/// ```
///
/// ## iOS Applications
///
/// iOS applications define key application metadata, including supported
/// locales, in an Info.plist file that is built into the application bundle.
/// To configure the locales supported by your app, you’ll need to edit this
/// file.
///
/// First, open your project’s ios/Runner.xcworkspace Xcode workspace file.
/// Then, in the Project Navigator, open the Info.plist file under the Runner
/// project’s Runner folder.
///
/// Next, select the Information Property List item, select Add Item from the
/// Editor menu, then select Localizations from the pop-up menu.
///
/// Select and expand the newly-created Localizations item then, for each
/// locale your application supports, add a new item and select the locale
/// you wish to add from the pop-up menu in the Value field. This list should
/// be consistent with the languages listed in the AppLocalizations.supportedLocales
/// property.
abstract class AppLocalizations {
  AppLocalizations(String locale) : localeName = intl.Intl.canonicalizedLocale(locale.toString());

  final String localeName;

  static AppLocalizations? of(BuildContext context) {
    return Localizations.of<AppLocalizations>(context, AppLocalizations);
  }

  static const LocalizationsDelegate<AppLocalizations> delegate = _AppLocalizationsDelegate();

  /// A list of this localizations delegate along with the default localizations
  /// delegates.
  ///
  /// Returns a list of localizations delegates containing this delegate along with
  /// GlobalMaterialLocalizations.delegate, GlobalCupertinoLocalizations.delegate,
  /// and GlobalWidgetsLocalizations.delegate.
  ///
  /// Additional delegates can be added by appending to this list in
  /// MaterialApp. This list does not have to be used at all if a custom list
  /// of delegates is preferred or required.
  static const List<LocalizationsDelegate<dynamic>> localizationsDelegates = <LocalizationsDelegate<dynamic>>[
    delegate,
    GlobalMaterialLocalizations.delegate,
    GlobalCupertinoLocalizations.delegate,
    GlobalWidgetsLocalizations.delegate,
  ];

  /// A list of this localizations delegate's supported locales.
  static const List<Locale> supportedLocales = <Locale>[
    Locale('en'),
    Locale('fa')
  ];

  /// No description provided for @appTitle.
  ///
  /// In en, this message translates to:
  /// **'MathCraft'**
  String get appTitle;

  /// No description provided for @navConsole.
  ///
  /// In en, this message translates to:
  /// **'Console'**
  String get navConsole;

  /// No description provided for @navEditor.
  ///
  /// In en, this message translates to:
  /// **'Editor'**
  String get navEditor;

  /// No description provided for @navPlots.
  ///
  /// In en, this message translates to:
  /// **'Plots'**
  String get navPlots;

  /// No description provided for @navVars.
  ///
  /// In en, this message translates to:
  /// **'Variables'**
  String get navVars;

  /// No description provided for @navLearn.
  ///
  /// In en, this message translates to:
  /// **'Learn'**
  String get navLearn;

  /// No description provided for @themeTooltip.
  ///
  /// In en, this message translates to:
  /// **'Switch between Modern and Familiar'**
  String get themeTooltip;

  /// No description provided for @themeModern.
  ///
  /// In en, this message translates to:
  /// **'Modern'**
  String get themeModern;

  /// No description provided for @themeFamiliar.
  ///
  /// In en, this message translates to:
  /// **'Familiar'**
  String get themeFamiliar;

  /// No description provided for @languageTooltip.
  ///
  /// In en, this message translates to:
  /// **'Switch language'**
  String get languageTooltip;

  /// No description provided for @consoleInputHint.
  ///
  /// In en, this message translates to:
  /// **'type an expression…'**
  String get consoleInputHint;

  /// No description provided for @consoleEmptyTitle.
  ///
  /// In en, this message translates to:
  /// **'Try your first command'**
  String get consoleEmptyTitle;

  /// No description provided for @consoleEmptyHint.
  ///
  /// In en, this message translates to:
  /// **'Tap a sample — it really runs on the Rust engine'**
  String get consoleEmptyHint;

  /// No description provided for @runTooltip.
  ///
  /// In en, this message translates to:
  /// **'Run'**
  String get runTooltip;

  /// No description provided for @stopTooltip.
  ///
  /// In en, this message translates to:
  /// **'Stop'**
  String get stopTooltip;

  /// Tooltip of the copy action shown on console result blocks and error cards
  ///
  /// In en, this message translates to:
  /// **'Copy'**
  String get copyTooltip;

  /// Brief confirmation SnackBar shown after a console entry is copied
  ///
  /// In en, this message translates to:
  /// **'Copied to clipboard'**
  String get copiedToClipboard;

  /// No description provided for @suggestionLabel.
  ///
  /// In en, this message translates to:
  /// **'Did you mean “{name}”?'**
  String suggestionLabel(String name);

  /// No description provided for @errorTitle.
  ///
  /// In en, this message translates to:
  /// **'Error {code}'**
  String errorTitle(String code);

  /// No description provided for @errorPosition.
  ///
  /// In en, this message translates to:
  /// **'Line {line}, column {col}'**
  String errorPosition(int line, int col);

  /// No description provided for @emptyLearnTitle.
  ///
  /// In en, this message translates to:
  /// **'Docs and lessons ship in milestone P5'**
  String get emptyLearnTitle;

  /// No description provided for @emptyLearnHint.
  ///
  /// In en, this message translates to:
  /// **'Bilingual, offline, with runnable examples.'**
  String get emptyLearnHint;

  /// No description provided for @editorHint.
  ///
  /// In en, this message translates to:
  /// **'% MATLAB-style code — Run executes the whole buffer'**
  String get editorHint;

  /// No description provided for @editorOutputTitle.
  ///
  /// In en, this message translates to:
  /// **'Output'**
  String get editorOutputTitle;

  /// No description provided for @editorEmptyOutput.
  ///
  /// In en, this message translates to:
  /// **'Run output appears here. Function files register instantly — call them in the Console.'**
  String get editorEmptyOutput;

  /// No description provided for @editorClearTooltip.
  ///
  /// In en, this message translates to:
  /// **'Clear editor'**
  String get editorClearTooltip;

  /// No description provided for @editorSaveTooltip.
  ///
  /// In en, this message translates to:
  /// **'Save .m to the MathCraft folder'**
  String get editorSaveTooltip;

  /// No description provided for @editorOpenTooltip.
  ///
  /// In en, this message translates to:
  /// **'Open a .m script'**
  String get editorOpenTooltip;

  /// No description provided for @editorSaveTitle.
  ///
  /// In en, this message translates to:
  /// **'Save script'**
  String get editorSaveTitle;

  /// No description provided for @editorSaveNameHint.
  ///
  /// In en, this message translates to:
  /// **'File name (script.m)'**
  String get editorSaveNameHint;

  /// No description provided for @editorSaveAction.
  ///
  /// In en, this message translates to:
  /// **'Save'**
  String get editorSaveAction;

  /// No description provided for @editorCancelAction.
  ///
  /// In en, this message translates to:
  /// **'Cancel'**
  String get editorCancelAction;

  /// No description provided for @editorOpenTitle.
  ///
  /// In en, this message translates to:
  /// **'Open script'**
  String get editorOpenTitle;

  /// No description provided for @editorNoScripts.
  ///
  /// In en, this message translates to:
  /// **'No .m files in the MathCraft folder yet — save one first'**
  String get editorNoScripts;

  /// No description provided for @editorSavedTo.
  ///
  /// In en, this message translates to:
  /// **'Saved: {path}'**
  String editorSavedTo(String path);

  /// No description provided for @editorOpened.
  ///
  /// In en, this message translates to:
  /// **'Opened: {name}'**
  String editorOpened(String name);

  /// No description provided for @consoleFilesSaved.
  ///
  /// In en, this message translates to:
  /// **'{count} file(s) saved to the MathCraft folder: {names}'**
  String consoleFilesSaved(int count, String names);

  /// No description provided for @plotsEmptyTitle.
  ///
  /// In en, this message translates to:
  /// **'No plots yet'**
  String get plotsEmptyTitle;

  /// No description provided for @plotsEmptyHint.
  ///
  /// In en, this message translates to:
  /// **'Run plot(...) in the Console — figures land here instantly.'**
  String get plotsEmptyHint;

  /// No description provided for @plotsEngineError.
  ///
  /// In en, this message translates to:
  /// **'Engine unavailable'**
  String get plotsEngineError;

  /// No description provided for @plotsFigureLabel.
  ///
  /// In en, this message translates to:
  /// **'Figure {n}'**
  String plotsFigureLabel(int n);

  /// No description provided for @plotsListTooltip.
  ///
  /// In en, this message translates to:
  /// **'Figure list'**
  String get plotsListTooltip;

  /// No description provided for @plotsPdfTooltip.
  ///
  /// In en, this message translates to:
  /// **'Export vector PDF (Rust-rendered)'**
  String get plotsPdfTooltip;

  /// No description provided for @plotsSaveTooltip.
  ///
  /// In en, this message translates to:
  /// **'Save PNG'**
  String get plotsSaveTooltip;

  /// No description provided for @plotsShareTooltip.
  ///
  /// In en, this message translates to:
  /// **'Share PNG'**
  String get plotsShareTooltip;

  /// No description provided for @plotsInfoTooltip.
  ///
  /// In en, this message translates to:
  /// **'Figure info'**
  String get plotsInfoTooltip;

  /// No description provided for @plotsSavedTo.
  ///
  /// In en, this message translates to:
  /// **'PNG saved: {path}'**
  String plotsSavedTo(String path);

  /// No description provided for @plotsExportFailed.
  ///
  /// In en, this message translates to:
  /// **'Export failed: {error}'**
  String plotsExportFailed(String error);

  /// No description provided for @plotsInfoTitle.
  ///
  /// In en, this message translates to:
  /// **'Figure info'**
  String get plotsInfoTitle;

  /// No description provided for @plotsInfoFigureId.
  ///
  /// In en, this message translates to:
  /// **'Figure id'**
  String get plotsInfoFigureId;

  /// No description provided for @plotsInfoKind.
  ///
  /// In en, this message translates to:
  /// **'Type'**
  String get plotsInfoKind;

  /// No description provided for @plotsInfoSeries.
  ///
  /// In en, this message translates to:
  /// **'Series'**
  String get plotsInfoSeries;

  /// No description provided for @plotsInfoPoints.
  ///
  /// In en, this message translates to:
  /// **'Drawn points'**
  String get plotsInfoPoints;

  /// No description provided for @plotsInfoRawPoints.
  ///
  /// In en, this message translates to:
  /// **'Raw points (kept in engine)'**
  String get plotsInfoRawPoints;

  /// No description provided for @plotsCrosshairHint.
  ///
  /// In en, this message translates to:
  /// **'Tap a point to pin its value · hold to inspect · drag to pan · pinch to zoom · double-tap to reset.'**
  String get plotsCrosshairHint;

  /// No description provided for @plotsNot3dTitle.
  ///
  /// In en, this message translates to:
  /// **'Vector field (quiver) plots arrive in a future update'**
  String get plotsNot3dTitle;

  /// No description provided for @plotsNot3dHint.
  ///
  /// In en, this message translates to:
  /// **'surf/mesh/contour/contourf/plot3 render since v3 (step 3.8) — quiver remains.'**
  String get plotsNot3dHint;

  /// No description provided for @plotsSubplotNote.
  ///
  /// In en, this message translates to:
  /// **'Subplot — cells are read-only in this release.'**
  String get plotsSubplotNote;

  /// No description provided for @plotsKindLine.
  ///
  /// In en, this message translates to:
  /// **'Line'**
  String get plotsKindLine;

  /// No description provided for @plotsKindScatter.
  ///
  /// In en, this message translates to:
  /// **'Scatter'**
  String get plotsKindScatter;

  /// No description provided for @plotsKindBar.
  ///
  /// In en, this message translates to:
  /// **'Bar'**
  String get plotsKindBar;

  /// No description provided for @plotsKindHist.
  ///
  /// In en, this message translates to:
  /// **'Histogram'**
  String get plotsKindHist;

  /// No description provided for @plotsKindArea.
  ///
  /// In en, this message translates to:
  /// **'Area'**
  String get plotsKindArea;

  /// No description provided for @plotsKindFill.
  ///
  /// In en, this message translates to:
  /// **'Filled polygon'**
  String get plotsKindFill;

  /// No description provided for @plotsKindPolar.
  ///
  /// In en, this message translates to:
  /// **'Polar'**
  String get plotsKindPolar;

  /// No description provided for @plotsKindError.
  ///
  /// In en, this message translates to:
  /// **'Error bar'**
  String get plotsKindError;

  /// No description provided for @plotsKindQuiver.
  ///
  /// In en, this message translates to:
  /// **'Quiver'**
  String get plotsKindQuiver;

  /// No description provided for @plotsKind3d.
  ///
  /// In en, this message translates to:
  /// **'3D'**
  String get plotsKind3d;

  /// No description provided for @plotsKindSubplot.
  ///
  /// In en, this message translates to:
  /// **'Subplot'**
  String get plotsKindSubplot;

  /// No description provided for @varsSearchHint.
  ///
  /// In en, this message translates to:
  /// **'Filter by name'**
  String get varsSearchHint;

  /// No description provided for @varsEmptyTitle.
  ///
  /// In en, this message translates to:
  /// **'No variables yet'**
  String get varsEmptyTitle;

  /// No description provided for @varsEmptyHint.
  ///
  /// In en, this message translates to:
  /// **'Create a variable in the console and it appears here. Try A = 2*ones(3).'**
  String get varsEmptyHint;

  /// No description provided for @varsNoMatchTitle.
  ///
  /// In en, this message translates to:
  /// **'No match'**
  String get varsNoMatchTitle;

  /// No description provided for @varsEngineUnavailable.
  ///
  /// In en, this message translates to:
  /// **'Engine is not started yet. Run a command in the console first.'**
  String get varsEngineUnavailable;

  /// No description provided for @varsRefreshTooltip.
  ///
  /// In en, this message translates to:
  /// **'Refresh'**
  String get varsRefreshTooltip;

  /// No description provided for @varsClearTooltip.
  ///
  /// In en, this message translates to:
  /// **'Clear workspace'**
  String get varsClearTooltip;

  /// No description provided for @varsClearConfirmTitle.
  ///
  /// In en, this message translates to:
  /// **'Clear all variables?'**
  String get varsClearConfirmTitle;

  /// No description provided for @varsClearConfirmText.
  ///
  /// In en, this message translates to:
  /// **'Every workspace variable will be removed. This cannot be undone.'**
  String get varsClearConfirmText;

  /// No description provided for @varsClearConfirmYes.
  ///
  /// In en, this message translates to:
  /// **'Clear'**
  String get varsClearConfirmYes;

  /// No description provided for @varsCancel.
  ///
  /// In en, this message translates to:
  /// **'Cancel'**
  String get varsCancel;

  /// No description provided for @varsClearedToast.
  ///
  /// In en, this message translates to:
  /// **'{count} variable(s) cleared'**
  String varsClearedToast(int count);

  /// No description provided for @varsClassDouble.
  ///
  /// In en, this message translates to:
  /// **'double'**
  String get varsClassDouble;

  /// No description provided for @varsClassChar.
  ///
  /// In en, this message translates to:
  /// **'char'**
  String get varsClassChar;

  /// No description provided for @varsClassStruct.
  ///
  /// In en, this message translates to:
  /// **'struct'**
  String get varsClassStruct;

  /// No description provided for @varsClassSym.
  ///
  /// In en, this message translates to:
  /// **'symbolic (sym)'**
  String get varsClassSym;

  /// No description provided for @varsClassCell.
  ///
  /// In en, this message translates to:
  /// **'cell list'**
  String get varsClassCell;

  /// No description provided for @varsClassFnHandle.
  ///
  /// In en, this message translates to:
  /// **'function handle'**
  String get varsClassFnHandle;

  /// No description provided for @varsPreviewLimitedNote.
  ///
  /// In en, this message translates to:
  /// **'Showing the first {shown} of {total} values (column-major order). The full grid view lands in a later P5 step.'**
  String varsPreviewLimitedNote(int shown, int total);

  /// No description provided for @varsNoPreviewNote.
  ///
  /// In en, this message translates to:
  /// **'This class has no numeric preview yet — metadata only.'**
  String get varsNoPreviewNote;

  /// No description provided for @navFiles.
  ///
  /// In en, this message translates to:
  /// **'Files'**
  String get navFiles;

  /// No description provided for @filesHome.
  ///
  /// In en, this message translates to:
  /// **'Home'**
  String get filesHome;

  /// No description provided for @filesEmpty.
  ///
  /// In en, this message translates to:
  /// **'Nothing here yet — create a folder or file'**
  String get filesEmpty;

  /// No description provided for @filesTruncated.
  ///
  /// In en, this message translates to:
  /// **'More than 500 items — showing the first 500'**
  String get filesTruncated;

  /// No description provided for @filesNewFolder.
  ///
  /// In en, this message translates to:
  /// **'New folder'**
  String get filesNewFolder;

  /// No description provided for @filesNewFile.
  ///
  /// In en, this message translates to:
  /// **'New file'**
  String get filesNewFile;

  /// No description provided for @filesRename.
  ///
  /// In en, this message translates to:
  /// **'Rename'**
  String get filesRename;

  /// No description provided for @filesCopy.
  ///
  /// In en, this message translates to:
  /// **'Copy'**
  String get filesCopy;

  /// No description provided for @filesMove.
  ///
  /// In en, this message translates to:
  /// **'Move'**
  String get filesMove;

  /// No description provided for @filesPaste.
  ///
  /// In en, this message translates to:
  /// **'Paste here'**
  String get filesPaste;

  /// No description provided for @filesPasteCancel.
  ///
  /// In en, this message translates to:
  /// **'Cancel selection'**
  String get filesPasteCancel;

  /// No description provided for @filesSelectAll.
  ///
  /// In en, this message translates to:
  /// **'Select all'**
  String get filesSelectAll;

  /// No description provided for @filesPreview.
  ///
  /// In en, this message translates to:
  /// **'Preview'**
  String get filesPreview;

  /// No description provided for @filesPreviewTitle.
  ///
  /// In en, this message translates to:
  /// **'File preview'**
  String get filesPreviewTitle;

  /// No description provided for @filesPreviewEmpty.
  ///
  /// In en, this message translates to:
  /// **'File is empty'**
  String get filesPreviewEmpty;

  /// No description provided for @filesPreviewTruncated.
  ///
  /// In en, this message translates to:
  /// **'{count} more lines — showing first 2000 only'**
  String filesPreviewTruncated(Object count);

  /// No description provided for @filesPreviewCsvStats.
  ///
  /// In en, this message translates to:
  /// **'{rows} rows × {cols} columns'**
  String filesPreviewCsvStats(Object cols, Object rows);

  /// No description provided for @filesPreviewBinary.
  ///
  /// In en, this message translates to:
  /// **'No preview for this type — binary head:'**
  String get filesPreviewBinary;

  /// No description provided for @filesPreviewEdit.
  ///
  /// In en, this message translates to:
  /// **'Edit in editor'**
  String get filesPreviewEdit;

  /// No description provided for @filesPreviewCsvTruncated.
  ///
  /// In en, this message translates to:
  /// **'{count} more rows — showing first 500 (full data opens in the editor)'**
  String filesPreviewCsvTruncated(Object count);

  /// No description provided for @filesSelectCount.
  ///
  /// In en, this message translates to:
  /// **'{count} selected'**
  String filesSelectCount(Object count);

  /// No description provided for @filesMoveModeTitle.
  ///
  /// In en, this message translates to:
  /// **'Move — pick a destination'**
  String get filesMoveModeTitle;

  /// No description provided for @filesCopyModeTitle.
  ///
  /// In en, this message translates to:
  /// **'Copy — pick a destination'**
  String get filesCopyModeTitle;

  /// No description provided for @filesDeleteTitle.
  ///
  /// In en, this message translates to:
  /// **'Delete'**
  String get filesDeleteTitle;

  /// No description provided for @filesDeleteConfirm.
  ///
  /// In en, this message translates to:
  /// **'Delete {name}?'**
  String filesDeleteConfirm(Object name);

  /// No description provided for @filesCancel.
  ///
  /// In en, this message translates to:
  /// **'Cancel'**
  String get filesCancel;

  /// No description provided for @filesProperties.
  ///
  /// In en, this message translates to:
  /// **'Properties'**
  String get filesProperties;

  /// No description provided for @filesPropPath.
  ///
  /// In en, this message translates to:
  /// **'Path'**
  String get filesPropPath;

  /// No description provided for @filesPropType.
  ///
  /// In en, this message translates to:
  /// **'Type'**
  String get filesPropType;

  /// No description provided for @filesPropFolder.
  ///
  /// In en, this message translates to:
  /// **'Folder'**
  String get filesPropFolder;

  /// No description provided for @filesPropFile.
  ///
  /// In en, this message translates to:
  /// **'File'**
  String get filesPropFile;

  /// No description provided for @filesPropSize.
  ///
  /// In en, this message translates to:
  /// **'Size'**
  String get filesPropSize;

  /// No description provided for @storageTitle.
  ///
  /// In en, this message translates to:
  /// **'Storage settings'**
  String get storageTitle;

  /// No description provided for @storageRoot.
  ///
  /// In en, this message translates to:
  /// **'User root'**
  String get storageRoot;

  /// No description provided for @storageInput.
  ///
  /// In en, this message translates to:
  /// **'Input folder'**
  String get storageInput;

  /// No description provided for @storageOutput.
  ///
  /// In en, this message translates to:
  /// **'Output folder'**
  String get storageOutput;

  /// No description provided for @storageRootField.
  ///
  /// In en, this message translates to:
  /// **'User root (absolute path)'**
  String get storageRootField;

  /// No description provided for @storageRootHelper.
  ///
  /// In en, this message translates to:
  /// **'Everything the engine reads/writes stays inside this folder'**
  String get storageRootHelper;

  /// No description provided for @storageSave.
  ///
  /// In en, this message translates to:
  /// **'Apply'**
  String get storageSave;

  /// No description provided for @storageSaved.
  ///
  /// In en, this message translates to:
  /// **'Storage updated'**
  String get storageSaved;

  /// No description provided for @storageSandboxNote.
  ///
  /// In en, this message translates to:
  /// **'All file access is sandboxed to the roots above. Relative paths in scripts (readtext/writetext) resolve against the user root, never arbitrary device storage.'**
  String get storageSandboxNote;

  /// No description provided for @storageExternal.
  ///
  /// In en, this message translates to:
  /// **'Shared storage'**
  String get storageExternal;

  /// No description provided for @storageExternalOff.
  ///
  /// In en, this message translates to:
  /// **'Not enabled'**
  String get storageExternalOff;

  /// No description provided for @storageExternalReadyNote.
  ///
  /// In en, this message translates to:
  /// **'Shared storage is active: your MathCraft folder lives at the top of the device\'s shared storage (/storage/emulated/0/MathCraft) — visible to other file managers and preserved across app updates and reinstalls.'**
  String get storageExternalReadyNote;

  /// No description provided for @storageExternalPermissionNote.
  ///
  /// In en, this message translates to:
  /// **'Shared storage is not enabled. On this Android version the switch is not under Permissions (it looks empty there by design): tap the button above — it opens the system\'s \'All files access\' page for MathCraft directly. After granting it, MathCraft moves your projects to /storage/emulated/0/MathCraft immediately (no app restart) — preserved across updates and visible to other file managers.'**
  String get storageExternalPermissionNote;

  /// No description provided for @storageEnableExternal.
  ///
  /// In en, this message translates to:
  /// **'Enable shared storage'**
  String get storageEnableExternal;

  /// No description provided for @storagePermDenied.
  ///
  /// In en, this message translates to:
  /// **'All files access was not granted — projects stay in app storage.'**
  String get storagePermDenied;

  /// No description provided for @filesOk.
  ///
  /// In en, this message translates to:
  /// **'OK'**
  String get filesOk;

  /// No description provided for @filesOpened.
  ///
  /// In en, this message translates to:
  /// **'Opened — switch to the Editor tab'**
  String get filesOpened;

  /// No description provided for @fsErrSandbox.
  ///
  /// In en, this message translates to:
  /// **'Outside permitted roots'**
  String get fsErrSandbox;

  /// No description provided for @fsErrNotFound.
  ///
  /// In en, this message translates to:
  /// **'Path not found'**
  String get fsErrNotFound;

  /// No description provided for @fsErrNotDir.
  ///
  /// In en, this message translates to:
  /// **'Not a directory'**
  String get fsErrNotDir;

  /// No description provided for @fsErrExists.
  ///
  /// In en, this message translates to:
  /// **'Already exists'**
  String get fsErrExists;

  /// No description provided for @fsErrInvalidPath.
  ///
  /// In en, this message translates to:
  /// **'Invalid path'**
  String get fsErrInvalidPath;

  /// No description provided for @fsErrTooLarge.
  ///
  /// In en, this message translates to:
  /// **'File too large'**
  String get fsErrTooLarge;

  /// No description provided for @fsErrIo.
  ///
  /// In en, this message translates to:
  /// **'File system error'**
  String get fsErrIo;

  /// No description provided for @editorSave.
  ///
  /// In en, this message translates to:
  /// **'Save'**
  String get editorSave;

  /// No description provided for @editorSaved.
  ///
  /// In en, this message translates to:
  /// **'File saved'**
  String get editorSaved;

  /// No description provided for @editorSaveAsTitle.
  ///
  /// In en, this message translates to:
  /// **'Save as — path inside the user root'**
  String get editorSaveAsTitle;

  /// No description provided for @storageInputField.
  ///
  /// In en, this message translates to:
  /// **'Input folder (inside root)'**
  String get storageInputField;

  /// No description provided for @storageOutputField.
  ///
  /// In en, this message translates to:
  /// **'Output folder (inside root)'**
  String get storageOutputField;

  /// No description provided for @storageAuxHelper.
  ///
  /// In en, this message translates to:
  /// **'Must be inside the user root'**
  String get storageAuxHelper;

  /// No description provided for @filesNameHintFolder.
  ///
  /// In en, this message translates to:
  /// **'e.g. my-projects'**
  String get filesNameHintFolder;

  /// No description provided for @filesNameHintFile.
  ///
  /// In en, this message translates to:
  /// **'e.g. notes.m'**
  String get filesNameHintFile;

  /// No description provided for @filesRetry.
  ///
  /// In en, this message translates to:
  /// **'Try again'**
  String get filesRetry;

  /// No description provided for @storageStartupPermTitle.
  ///
  /// In en, this message translates to:
  /// **'Allow access to shared storage?'**
  String get storageStartupPermTitle;

  /// No description provided for @storageStartupPermBody.
  ///
  /// In en, this message translates to:
  /// **'MathCraft keeps your projects in the device\'s shared storage (/storage/emulated/0/MathCraft) so they survive app updates and are visible to other file managers. Tap \'Enable\' to open the system\'s All-files-access switch for MathCraft — everything activates right away, no app restart.'**
  String get storageStartupPermBody;
}

class _AppLocalizationsDelegate extends LocalizationsDelegate<AppLocalizations> {
  const _AppLocalizationsDelegate();

  @override
  Future<AppLocalizations> load(Locale locale) {
    return SynchronousFuture<AppLocalizations>(lookupAppLocalizations(locale));
  }

  @override
  bool isSupported(Locale locale) => <String>['en', 'fa'].contains(locale.languageCode);

  @override
  bool shouldReload(_AppLocalizationsDelegate old) => false;
}

AppLocalizations lookupAppLocalizations(Locale locale) {


  // Lookup logic when only language code is specified.
  switch (locale.languageCode) {
    case 'en': return AppLocalizationsEn();
    case 'fa': return AppLocalizationsFa();
  }

  throw FlutterError(
    'AppLocalizations.delegate failed to load unsupported locale "$locale". This is likely '
    'an issue with the localizations generation tool. Please file an issue '
    'on GitHub with a reproducible sample app and the gen-l10n configuration '
    'that was used.'
  );
}
