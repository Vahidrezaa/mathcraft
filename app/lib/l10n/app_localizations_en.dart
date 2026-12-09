import 'app_localizations.dart';

// ignore_for_file: type=lint

/// The translations for English (`en`).
class AppLocalizationsEn extends AppLocalizations {
  AppLocalizationsEn([String locale = 'en']) : super(locale);

  @override
  String get appTitle => 'MathCraft';

  @override
  String get navConsole => 'Console';

  @override
  String get navEditor => 'Editor';

  @override
  String get navPlots => 'Plots';

  @override
  String get navVars => 'Variables';

  @override
  String get navLearn => 'Learn';

  @override
  String get themeTooltip => 'Switch between Modern and Familiar';

  @override
  String get themeModern => 'Modern';

  @override
  String get themeFamiliar => 'Familiar';

  @override
  String get languageTooltip => 'Switch language';

  @override
  String get consoleInputHint => 'type an expression…';

  @override
  String get consoleEmptyTitle => 'Try your first command';

  @override
  String get consoleEmptyHint => 'Tap a sample — it really runs on the Rust engine';

  @override
  String get runTooltip => 'Run';

  @override
  String get stopTooltip => 'Stop';

  @override
  String get copyTooltip => 'Copy';

  @override
  String get copiedToClipboard => 'Copied to clipboard';

  @override
  String suggestionLabel(String name) {
    return 'Did you mean “$name”?';
  }

  @override
  String errorTitle(String code) {
    return 'Error $code';
  }

  @override
  String errorPosition(int line, int col) {
    return 'Line $line, column $col';
  }

  @override
  String get emptyLearnTitle => 'Docs and lessons ship in milestone P5';

  @override
  String get emptyLearnHint => 'Bilingual, offline, with runnable examples.';

  @override
  String get editorHint => '% MATLAB-style code — Run executes the whole buffer';

  @override
  String get editorOutputTitle => 'Output';

  @override
  String get editorEmptyOutput => 'Run output appears here. Function files register instantly — call them in the Console.';

  @override
  String get editorClearTooltip => 'Clear editor';

  @override
  String get editorSaveTooltip => 'Save .m to the MathCraft folder';

  @override
  String get editorOpenTooltip => 'Open a .m script';

  @override
  String get editorSaveTitle => 'Save script';

  @override
  String get editorSaveNameHint => 'File name (script.m)';

  @override
  String get editorSaveAction => 'Save';

  @override
  String get editorCancelAction => 'Cancel';

  @override
  String get editorOpenTitle => 'Open script';

  @override
  String get editorNoScripts => 'No .m files in the MathCraft folder yet — save one first';

  @override
  String editorSavedTo(String path) {
    return 'Saved: $path';
  }

  @override
  String editorOpened(String name) {
    return 'Opened: $name';
  }

  @override
  String consoleFilesSaved(int count, String names) {
    return '$count file(s) saved to the MathCraft folder: $names';
  }

  @override
  String get plotsEmptyTitle => 'No plots yet';

  @override
  String get plotsEmptyHint => 'Run plot(...) in the Console — figures land here instantly.';

  @override
  String get plotsEngineError => 'Engine unavailable';

  @override
  String plotsFigureLabel(int n) {
    return 'Figure $n';
  }

  @override
  String get plotsListTooltip => 'Figure list';

  @override
  String get plotsPdfTooltip => 'Export vector PDF (Rust-rendered)';

  @override
  String get plotsSaveTooltip => 'Save PNG';

  @override
  String get plotsShareTooltip => 'Share PNG';

  @override
  String get plotsInfoTooltip => 'Figure info';

  @override
  String plotsSavedTo(String path) {
    return 'PNG saved: $path';
  }

  @override
  String plotsExportFailed(String error) {
    return 'Export failed: $error';
  }

  @override
  String get plotsInfoTitle => 'Figure info';

  @override
  String get plotsInfoFigureId => 'Figure id';

  @override
  String get plotsInfoKind => 'Type';

  @override
  String get plotsInfoSeries => 'Series';

  @override
  String get plotsInfoPoints => 'Drawn points';

  @override
  String get plotsInfoRawPoints => 'Raw points (kept in engine)';

  @override
  String get plotsCrosshairHint => 'Tap a point to pin its value · hold to inspect · drag to pan · pinch to zoom · double-tap to reset.';

  @override
  String get plotsNot3dTitle => 'Vector field (quiver) plots arrive in a future update';

  @override
  String get plotsNot3dHint => 'surf/mesh/contour/contourf/plot3 render since v3 (step 3.8) — quiver remains.';

  @override
  String get plotsSubplotNote => 'Subplot — cells are read-only in this release.';

  @override
  String get plotsKindLine => 'Line';

  @override
  String get plotsKindScatter => 'Scatter';

  @override
  String get plotsKindBar => 'Bar';

  @override
  String get plotsKindHist => 'Histogram';

  @override
  String get plotsKindArea => 'Area';

  @override
  String get plotsKindFill => 'Filled polygon';

  @override
  String get plotsKindPolar => 'Polar';

  @override
  String get plotsKindError => 'Error bar';

  @override
  String get plotsKindQuiver => 'Quiver';

  @override
  String get plotsKind3d => '3D';

  @override
  String get plotsKindSubplot => 'Subplot';

  @override
  String get varsSearchHint => 'Filter by name';

  @override
  String get varsEmptyTitle => 'No variables yet';

  @override
  String get varsEmptyHint => 'Create a variable in the console and it appears here. Try A = 2*ones(3).';

  @override
  String get varsNoMatchTitle => 'No match';

  @override
  String get varsEngineUnavailable => 'Engine is not started yet. Run a command in the console first.';

  @override
  String get varsRefreshTooltip => 'Refresh';

  @override
  String get varsClearTooltip => 'Clear workspace';

  @override
  String get varsClearConfirmTitle => 'Clear all variables?';

  @override
  String get varsClearConfirmText => 'Every workspace variable will be removed. This cannot be undone.';

  @override
  String get varsClearConfirmYes => 'Clear';

  @override
  String get varsCancel => 'Cancel';

  @override
  String varsClearedToast(int count) {
    return '$count variable(s) cleared';
  }

  @override
  String get varsClassDouble => 'double';

  @override
  String get varsClassChar => 'char';

  @override
  String get varsClassStruct => 'struct';

  @override
  String get varsClassSym => 'symbolic (sym)';

  @override
  String get varsClassCell => 'cell list';

  @override
  String get varsClassFnHandle => 'function handle';

  @override
  String varsPreviewLimitedNote(int shown, int total) {
    return 'Showing the first $shown of $total values (column-major order). The full grid view lands in a later P5 step.';
  }

  @override
  String get varsNoPreviewNote => 'This class has no numeric preview yet — metadata only.';

  @override
  String get navFiles => 'Files';

  @override
  String get filesHome => 'Home';

  @override
  String get filesEmpty => 'Nothing here yet — create a folder or file';

  @override
  String get filesTruncated => 'More than 500 items — showing the first 500';

  @override
  String get filesNewFolder => 'New folder';

  @override
  String get filesNewFile => 'New file';

  @override
  String get filesRename => 'Rename';

  @override
  String get filesCopy => 'Copy';

  @override
  String get filesMove => 'Move';

  @override
  String get filesPaste => 'Paste here';

  @override
  String get filesPasteCancel => 'Cancel selection';

  @override
  String get filesSelectAll => 'Select all';

  @override
  String get filesPreview => 'Preview';

  @override
  String get filesPreviewTitle => 'File preview';

  @override
  String get filesPreviewEmpty => 'File is empty';

  @override
  String filesPreviewTruncated(Object count) {
    return '$count more lines — showing first 2000 only';
  }

  @override
  String filesPreviewCsvStats(Object cols, Object rows) {
    return '$rows rows × $cols columns';
  }

  @override
  String get filesPreviewBinary => 'No preview for this type — binary head:';

  @override
  String get filesPreviewEdit => 'Edit in editor';

  @override
  String filesPreviewCsvTruncated(Object count) {
    return '$count more rows — showing first 500 (full data opens in the editor)';
  }

  @override
  String filesSelectCount(Object count) {
    return '$count selected';
  }

  @override
  String get filesMoveModeTitle => 'Move — pick a destination';

  @override
  String get filesCopyModeTitle => 'Copy — pick a destination';

  @override
  String get filesDeleteTitle => 'Delete';

  @override
  String filesDeleteConfirm(Object name) {
    return 'Delete $name?';
  }

  @override
  String get filesCancel => 'Cancel';

  @override
  String get filesProperties => 'Properties';

  @override
  String get filesPropPath => 'Path';

  @override
  String get filesPropType => 'Type';

  @override
  String get filesPropFolder => 'Folder';

  @override
  String get filesPropFile => 'File';

  @override
  String get filesPropSize => 'Size';

  @override
  String get storageTitle => 'Storage settings';

  @override
  String get storageRoot => 'User root';

  @override
  String get storageInput => 'Input folder';

  @override
  String get storageOutput => 'Output folder';

  @override
  String get storageRootField => 'User root (absolute path)';

  @override
  String get storageRootHelper => 'Everything the engine reads/writes stays inside this folder';

  @override
  String get storageSave => 'Apply';

  @override
  String get storageSaved => 'Storage updated';

  @override
  String get storageSandboxNote => 'All file access is sandboxed to the roots above. Relative paths in scripts (readtext/writetext) resolve against the user root, never arbitrary device storage.';

  @override
  String get storageExternal => 'Shared storage';

  @override
  String get storageExternalOff => 'Not enabled';

  @override
  String get storageExternalReadyNote => 'Shared storage is active: your MathCraft folder lives at the top of the device\'s shared storage (/storage/emulated/0/MathCraft) — visible to other file managers and preserved across app updates and reinstalls.';

  @override
  String get storageExternalPermissionNote => 'Shared storage is not enabled. On this Android version the switch is not under Permissions (it looks empty there by design): tap the button above — it opens the system\'s \'All files access\' page for MathCraft directly. After granting it, MathCraft moves your projects to /storage/emulated/0/MathCraft immediately (no app restart) — preserved across updates and visible to other file managers.';

  @override
  String get storageEnableExternal => 'Enable shared storage';

  @override
  String get storagePermDenied => 'All files access was not granted — projects stay in app storage.';

  @override
  String get filesOk => 'OK';

  @override
  String get filesOpened => 'Opened — switch to the Editor tab';

  @override
  String get fsErrSandbox => 'Outside permitted roots';

  @override
  String get fsErrNotFound => 'Path not found';

  @override
  String get fsErrNotDir => 'Not a directory';

  @override
  String get fsErrExists => 'Already exists';

  @override
  String get fsErrInvalidPath => 'Invalid path';

  @override
  String get fsErrTooLarge => 'File too large';

  @override
  String get fsErrIo => 'File system error';

  @override
  String get editorSave => 'Save';

  @override
  String get editorSaved => 'File saved';

  @override
  String get editorSaveAsTitle => 'Save as — path inside the user root';

  @override
  String get storageInputField => 'Input folder (inside root)';

  @override
  String get storageOutputField => 'Output folder (inside root)';

  @override
  String get storageAuxHelper => 'Must be inside the user root';

  @override
  String get filesNameHintFolder => 'e.g. my-projects';

  @override
  String get filesNameHintFile => 'e.g. notes.m';

  @override
  String get filesRetry => 'Try again';

  @override
  String get storageStartupPermTitle => 'Allow access to shared storage?';

  @override
  String get storageStartupPermBody => 'MathCraft keeps your projects in the device\'s shared storage (/storage/emulated/0/MathCraft) so they survive app updates and are visible to other file managers. Tap \'Enable\' to open the system\'s All-files-access switch for MathCraft — everything activates right away, no app restart.';
}
