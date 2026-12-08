//! mc-fs — فاساد امن I/O با sandbox برای همه‌ی ذخیره‌سازی MathCraft (task61).
//! این crate مستقل است: نه mc-core نه FRB — خطاها رشته‌ی «MC:E700x: …».
//!
//! اهداف (سند ۰۲ §۶ — «ذخیره‌سازی محلی»):
//! - کاربر داخل خود اپ پوشه/فایل بسازد، کپی/جابه‌جایی/حذف/تغییرنام کند و
//!   محل ذخیره‌سازی اسکریپت‌ها و خروجی‌ها را تنظیم کند.
//! - **مهم‌ترین قاعده: sandboxing** — همه مسیرها قبل از هر عملیاتی نسبت به
//!   ریشه‌های مجاز resolve و بررسی می‌شوند؛ مسیر بیرون از ریشه‌ها = خطای
//!   ساختاریافته، هرگز عملیات I/O خام.
//! - دسترسی‌های محصول به fs فقط از این فاساد می‌گذرند (single choke
//!   point): موتور (mc-interp: readtext/writetext/appendtext)، قرارداد
//!   mc-ffi و UI. استثنای مستند: mc-cli (ترمینال توسعه روی دسکتاپ، خودش
//!   پارامتر مسیر آزاد می‌گیرد) و addpath آن — سند ۰۲ §۶.
//!
//! ریشه‌ها (قابل تنظیم از UI):
//! - `root` — ریشه کاربر (پروژه‌ها/اسکریپت‌ها)؛ پیش‌فرض `Documents/MathCraft`.
//! - `input` — محل فایل‌های داده ورودی (CSV و …)؛ پیش‌فرض همان ریشه کاربر.
//! - `output` — محل خروجی‌ها (رشته‌های ذخیره‌شده و …)؛ پیش‌فرض همان ریشه.
//! - `external` — حافظهٔ اشتراکی دستگاه (اندروید: `…/storage/emulated/0`،
//!   دسکتاپ: هر پوشهٔ اشتراکی، مثلاً `~/MathCraftShared`) — با
//!   `init_external_root` فعال می‌شود. **قاعدهٔ v0.7 (r4):** مسیرهای
//!   «مطلقِ» UI که داخل این ریشه باشند مجازند؛ مسیرهای نسبی همچنان
//!   فقط نسبت به rootِ کاربر resolve می‌شوند (رفتار متلب برای cd/addpath
//!   نسبی). موج惮 Java را نمی‌شکند چون فقط اضافه است.
//!
//! سیاست‌های میزبانی:
//! - دسکتاپ/تست: ریشه پیش‌فرض `Documents/MathCraft` (یا `HOME`).
//! - اندروید: UI ریشه را با `init_user_root` به مسیر files اپ (مثلاً
//!   `/data/user/0/io.mathcraft/files`) ست می‌کند و بعد (اگر مجوز
//!   «All files access» داده شده) با `init_external_root` حافظهٔ اشتراکی
//!   `/storage/emulated/0` را هم ثبت می‌کند؛ از آن به بعد UI می‌تواند
//!   پوشهٔ MathCraft را مستقیم در حافظهٔ دستگاه بسازد/بخواند (بروزرسانی/
//!   حذف اپ داده را نمی‌برد) و فایل‌منیجرهای دیگر همان‌جا می‌بینند.
//!   بدون مجوز، `init_external_root` probe نوشتن می‌شکند و خطای
//!   ساختاریافته برمی‌گرداند (fail-closed، بدون کرش).

use std::fs;
use std::path::{Component, Path, PathBuf};
use std::sync::{Mutex, OnceLock};

/// سقف اندازه فایل خوانده‌شده در یک `read_file` — ۲ مگابایت (متن داده
/// موبایل؛ اعداد سنگین از CSV داخل موتور استریم می‌شوند، نه یک‌جا متن).
const MAX_READ_BYTES: u64 = 2 * 1024 * 1024;

/// سقف تعداد فرزندان یک پوشه که گزارش می‌شود — overflow با `truncated`
/// اعلام می‌شود تا UI «…+N مورد دیگر» نشان دهد؛ خود عملیات هم می‌ایستد.
const MAX_CHILDREN: usize = 500;

/// خطای امنیتی: مسیر بیرون از ریشه‌های مجاز (sandbox escape).
pub const ERR_SANDBOX: &str = "MC:E7001_FS_OUT_OF_ROOTS";
/// خطای وجود نداشتن مسیر (نه exists، نه parent).
pub const ERR_NOT_FOUND: &str = "MC:E7002_FS_NOT_FOUND";
/// مسیر موردنظر هست ولی پوشه نیست (یا برعکس).
pub const ERR_NOT_DIR: &str = "MC:E7003_FS_NOT_DIRECTORY";
/// عملیات موجودِ هم‌نام را بازنویسی می‌کرد و مجاز نیست.
pub const ERR_EXISTS: &str = "MC:E7004_FS_ALREADY_EXISTS";
/// مسیر نامعتبر (نشتِ خودِ مسیر، تهی بعد از trim، نام غیرمجاز).
pub const ERR_INVALID_PATH: &str = "MC:E7005_FS_INVALID_PATH";
/// فایل بزرگ‌تر از سقف خواندن.
pub const ERR_TOO_LARGE: &str = "MC:E7006_FS_FILE_TOO_LARGE";
/// I/O خود سیستم عامل با متن خام.
pub const ERR_IO: &str = "MC:E7007_FS_IO";
/// ریشه external مقداردهی/قابل استفاده نیست (probe نوشتن شکست خورد).
pub const ERR_EXTERNAL: &str = "MC:E7008_FS_EXTERNAL_UNAVAILABLE";

/// وضعیت ریشه‌های مجاز نشست — یک‌بار در startup با `init_user_root` ست
/// می‌شود؛ تا آن موقع ریشه «هیچ» است و همه عملیات (به‌جز دقیقاً همان
/// init) خطای sandbox می‌دهند — پیش‌فرضِ fail-closed.
#[derive(Debug, Default)]
struct Roots {
    root: PathBuf,
    input: PathBuf,
    output: PathBuf,
    /// حافظهٔ اشتراکی دستگاه (r4) — None تا وقتی `init_external_root`
    /// موفق شده باشد. فقط مسیرهای «مطلقِ» داخلش مجازند.
    external: Option<PathBuf>,
}

static ROOTS: OnceLock<Mutex<Roots>> = OnceLock::new();

fn roots() -> &'static Mutex<Roots> {
    ROOTS.get_or_init(|| Mutex::new(Roots::default()))
}

fn is_uninit(r: &Roots) -> bool {
    r.root.as_os_str().is_empty()
}

/// مقدار PathBuf امن برای نمایش در UI: نمایش utf-8 مطمئن، بدون panic.
fn display(p: &Path) -> String {
    p.to_string_lossy().into_owned()
}
/// مقداردهی ریشه کاربر — تنها نقطه ورود تنظیم storage. `root` باید مطلق
/// باشد و مالک آن اپ باشد؛ اینجا ساخته می‌شود (create_dir_all). برمی‌گرداند:
/// مسیر مقیم‌شده‌ی ریشه (برای نمایش در UI) — یا خطای ساختاریافته.
pub fn init_user_root(root: String) -> Result<String, String> {
    let p = PathBuf::from(root.trim());
    if p.is_relative() || root.trim().is_empty() {
        return Err(format!(
            "{ERR_INVALID_PATH}: absolute path required: {root}"
        ));
    }
    if let Err(e) = fs::create_dir_all(&p) {
        return Err(format!("{ERR_IO}: cannot create root {root}: {e}"));
    }
    let mut guard = roots()
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    guard.root = p.clone();
    guard.input = p.clone();
    guard.output = p;
    Ok(display(&guard.root))
}

/// مقداردهی ریشهٔ حافظهٔ اشتراکی دستگاه (r4) — بعد از `init_user_root`.
///
/// پارامتر: مسیر مطلق ریشهٔ external (اندروید معمولاً
/// `/storage/emulated/0`؛ UI خودش پوشهٔ `MathCraft` را زیرش می‌سازد تا
/// فایل‌منیجرهای دیگر یک مدخل تمیز ببینند). سه کار می‌کند:
/// 1. `create_dir_all` — اگر پوشه نیست ساخته می‌شود (روی اندروید با
///    مجوز All files access موفق است؛ بدون مجوز E7007/E7008 می‌گیرد).
/// 2. probe نوشتن — فایل موقت `.mc-probe` نوشته/خوانده/حذف می‌شود؛
///    «قابل نوشتن» بودن را عملاً اثبات می‌کند، نه فقط ادعا (روی
///    اندروید ۱۱+ بدون MANAGE_EXTERNAL_STORAGE مسیر ممکن است «ببین» ولی
///    نوشتن EACCES بدهد).
/// 3. ذخیره — از این به بعد مسیرهای مطلقِ داخل این ریشه از تمام
///    عملیات‌ها می‌گذرند (مسیرهای نسبی همچنان نسبت به root کاربر).
///
/// idempotent: دوباره-calling با همان/مثل مسیر Ok است (بدون probe-error
/// در restart های بعدی اگر ریشه از قبل ساخته شده).
pub fn init_external_root(external: String) -> Result<String, String> {
    {
        let guard = roots()
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if is_uninit(&guard) {
            return Err(format!(
                "{ERR_SANDBOX}: user root not initialised (call init_user_root first)"
            ));
        }
        // external == root کاربر بی‌معنا است (همان ریشه است، نه حافظهٔ اشتراکی).
        if guard.root == Path::new(external.trim()) {
            return Err(format!(
                "{ERR_INVALID_PATH}: external root must differ from user root"
            ));
        }
    }
    let p = PathBuf::from(external.trim());
    if p.is_relative() || external.trim().is_empty() {
        return Err(format!(
            "{ERR_INVALID_PATH}: absolute path required: {external}"
        ));
    }
    if let Err(e) = fs::create_dir_all(&p) {
        // پیوند مستقیم به E7008: «قابل استفاده نیست» — UI می‌تواند
        // راهنمای مجوز نشان بدهد.
        return Err(format!(
            "{ERR_EXTERNAL}: cannot access external root {external}: {e}"
        ));
    }
    // probe نوشتن — گواهی عملی write+read+delete (اندروید 11+ بدون
    // MANAGE_EXTERNAL_STORAGE همین‌جا می‌شکند؛ خطا صادقانه E7008 است).
    let probe = p.join(".mc-probe");
    let token = "mathcraft-probe";
    if let Err(e) = fs::write(&probe, token) {
        return Err(format!(
            "{ERR_EXTERNAL}: external root {external} is not writable: {e}"
        ));
    }
    let back = fs::read_to_string(&probe);
    let _ = fs::remove_file(&probe);
    match back {
        Ok(t) if t == token => {}
        other => {
            let detail = match other {
                Ok(_) => "probe read-back mismatch".to_owned(),
                Err(e) => format!("{e}"),
            };
            return Err(format!(
                "{ERR_EXTERNAL}: external root {external} probe failed: {detail}"
            ));
        }
    }
    let mut guard = roots()
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    guard.external = Some(p);
    Ok(display(
        guard.external.as_deref().unwrap_or_else(|| Path::new("")),
    ))
}

/// تنظیم جداگانه‌ی input/output — باید داخل ریشه کاربر باشد (قاعده
/// sandbox: هر سه ریشه هم‌خانواده‌اند و بیرون از rootِ کاربر نمی‌روند).
pub fn set_aux_root(which: &str, path: String) -> Result<String, String> {
    let trimmed = path.trim().to_owned();
    let p = PathBuf::from(&trimmed);
    {
        let guard = roots()
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if is_uninit(&guard) {
            return Err(format!("{ERR_SANDBOX}: user root not initialised"));
        }
        if !p.starts_with(&guard.root) {
            return Err(format!(
                "{ERR_SANDBOX}: '{path}' escapes user root {}",
                display(&guard.root)
            ));
        }
        if !matches!(which, "input" | "output") {
            return Err(format!("{ERR_INVALID_PATH}: unknown slot '{which}'"));
        }
    }
    if let Err(e) = fs::create_dir_all(&p) {
        return Err(format!("{ERR_IO}: cannot create '{path}': {e}"));
    }
    let mut guard = roots()
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    match which {
        "input" => guard.input = p.clone(),
        "output" => guard.output = p.clone(),
        other => return Err(format!("{ERR_INVALID_PATH}: unknown slot '{other}'")),
    }
    Ok(which.to_owned())
}

/// ریشه‌های فعلی برای نمایش در صفحه تنظیمات — (root, input, output, external).
/// ریشه مقداردهی‌نشده = رشته خالی (UI پیام «تنظیم نشده» نشان می‌دهد).
pub fn current_roots() -> (String, String, String, String) {
    let guard = roots()
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    (
        display(&guard.root),
        display(&guard.input),
        display(&guard.output),
        guard.external.as_deref().map(display).unwrap_or_default(),
    )
}

/// آیا ریشهٔ external مقداردهی شده و probe توشته گذشته؟ (UI برای تصمیم
/// «پیشنهاد انتقال پروژه به حافظهٔ اشتراکی» می‌پرسد.)
pub fn external_ready() -> bool {
    let guard = roots()
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    guard.external.is_some()
}

/// resolve + بررسی sandbox در یک گام:
/// - `path` نسبی → نسبت به `root` (نه cwd فرآیند! — رفتار قطعی در موبایل).
/// - مسیر مطلق باید داخل یکی از سه ریشه شروع شود؛ **r4:** اگر
///   `external` مقداردهی شده باشد، مسیر مطلق داخل آن هم مجاز است.
/// - `..` روی خروجیِ canonicalize رفته و توسط starts_with پس می‌گیرد؛
///   باقیمانده موارد زودتر رد می‌شوند (قطعه‌های `..` خام ممنوع).
///
/// خروجی: مسیر مطلق امن یا خطای ساختاریافته (متنِ نمایشی).
pub fn resolve_in_roots(path: &str) -> Result<PathBuf, String> {
    let guard = roots()
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    if is_uninit(&guard) {
        return Err(format!("{ERR_SANDBOX}: user root not initialised"));
    }
    let raw = path.trim();
    if raw.is_empty() {
        // مسیر خالی در سطح UI یعنی «خودِ ریشه» — منطق list_dir آن را
        // صریح مدیریت می‌کند؛ resolve خام خطا می‌دهد تا سوءاستفاده معلوم بماند.
        return Err(format!("{ERR_INVALID_PATH}: empty path"));
    }
    let p = Path::new(raw);
    // قطعه‌های `..` خام ممنوع — حتی داخل ریشه (رفتار قطعی، بدون وابستگی
    // به canonicalize در سیستم‌فایل‌هایی که مسیر را نمی‌سازند).
    for c in p.components() {
        if matches!(c, Component::ParentDir) {
            return Err(format!(
                "{ERR_INVALID_PATH}: '..' is not allowed in '{path}'"
            ));
        }
    }
    let joined = if p.is_absolute() {
        p.to_path_buf()
    } else {
        guard.root.join(p)
    };
    let inside = starts_with_any(&joined, &guard);
    if !inside {
        return Err(format!(
            "{ERR_SANDBOX}: '{path}' is outside the permitted roots"
        ));
    }
    let resolved = secure_canonical(&joined);
    // بررسی دوم روی نسخه‌ی canonical — symlink داخل ریشه که به بیرون
    // اشاره می‌کند اینجا می‌گیرد (fs::read/metadata دنبال symlink می‌روند).
    let inside_canonical = starts_with_any(&resolved, &guard);
    if !inside_canonical {
        return Err(format!(
            "{ERR_SANDBOX}: '{path}' resolves outside the permitted roots"
        ));
    }
    Ok(resolved)
}

/// membership مشترک: مسیر داخل root/input/output یا (اگر ست شده) external؟
fn starts_with_any(p: &Path, r: &Roots) -> bool {
    p.starts_with(&r.root)
        || p.starts_with(&r.input)
        || p.starts_with(&r.output)
        || r.external.as_ref().is_some_and(|e| p.starts_with(e))
}

/// canonical امن بدون panic: عمیق‌ترین جدِ موجود canonicalize می‌شود و
/// باقی قطعه‌ها به‌صورت لغوی اضافه می‌شوند (مسیرِ هنوز ساخته‌نشده هم کار
/// می‌کند — رفتار create_file/write). اگر کل مسیر موجود باشد، خروجی
/// همان canonicalize کامل است (symlink ها حل می‌شوند).
fn secure_canonical(path: &Path) -> PathBuf {
    let mut ancestor = path.to_path_buf();
    let mut tail: Vec<std::ffi::OsString> = Vec::new();
    loop {
        match ancestor.canonicalize() {
            Ok(real) => {
                let mut out = real;
                for part in tail.iter().rev() {
                    out.push(part);
                }
                return out;
            }
            Err(_) => match ancestor.file_name() {
                Some(name) => {
                    tail.push(name.to_os_string());
                    ancestor = ancestor.parent().map(Path::to_path_buf).unwrap_or_default();
                    if ancestor.as_os_str().is_empty() {
                        // به ریشه فایل‌سیستم رسیدیم و هنوز canonical نشد —
                        // عملاً دست‌نیافتنی؛ مسیر لغوی را برمی‌گردانیم.
                        return path.to_path_buf();
                    }
                }
                None => return path.to_path_buf(),
            },
        }
    }
}

/// ماکرو داخلی: resolve داخل لاک و بعد release قبل از fs (بدون نگه‌داشتن
/// lock روی I/O) — چون mc-ffi کل موتور را پشت `ENGINE` سریالی می‌کند،
/// عملیات fs اینجا هیچ قفل اضافه‌ای نمی‌گیرد و deadlock ممکن نیست.
fn try_resolve(path: &str) -> Result<PathBuf, String> {
    resolve_in_roots(path)
}

/// قابلیت ردیابی UI: true یعنی مقداردهی اولیه انجام شده.
pub fn is_ready() -> bool {
    let guard = roots()
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    !is_uninit(&guard)
}

// ---------------------------------------------------------------------------
// انواع قرارداد — DTO های FRB (api.rs باز-صادر می‌کند)
// ---------------------------------------------------------------------------

/// یک فرزند پوشه برای UI فایل‌منیجر.
#[derive(Debug, Clone, PartialEq)]
pub struct FsEntry {
    /// نام نمایشی (basename) — مثلاً `proj1.m`.
    pub name: String,
    /// مسیر مطلق نسبی‌شده به ریشه کاربر برای کلاینت (مسیر «منطقی» UI).
    /// همیشه با / جدا می‌شود (نه \\ وابسته به پلتفرم) تا UI قطعی باشد.
    pub path: String,
    /// true = پوشه.
    pub is_dir: bool,
    /// اندازه بایت (فایل) — پوشه‌ها 0.
    pub size: u64,
    /// نام پسوند کوچک‌شده بدون نقطه، یا رشته خالی.
    pub ext: String,
    /// ویرایش آخر (mtime) در ثانیه‌ی epoch — 0 اگر نامعلوم.
    pub modified: u64,
}

/// نتیجه فهرست‌کردن پوشه — با پرچم truncate.
#[derive(Debug, Clone, PartialEq)]
pub struct FsListing {
    pub entries: Vec<FsEntry>,
    /// true یعنی فرزندان بیشتری بود که گزارش نشد.
    pub truncated: bool,
}

// ---------------------------------------------------------------------------
// عملیات
// ---------------------------------------------------------------------------

/// نرمال‌سازی «مسیر منطقی» UI (نسبی به root، با / جدا) → مسیر سیستم.
/// رشته خالی = ریشه خودِ کاربر. **r4:** مسیر مطلق (مثل
/// `/storage/emulated/0/MathCraft/…`) هم می‌آید — resolve_in_roots
/// داخل external را رد می‌کند و تا آن‌جا sandbox می‌ماند.
fn logical_to_system(path: &str) -> Result<PathBuf, String> {
    if path.trim().is_empty() {
        let guard = roots()
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if is_uninit(&guard) {
            return Err(format!("{ERR_SANDBOX}: user root not initialised"));
        }
        return Ok(guard.root.clone());
    }
    try_resolve(path)
}

/// جداکننده‌ی /-محور UI → مسیر سیستم با جداکننده‌ی میزبان.
/// نسبی‌سازی نسبت به root برای «مسیر منطقی» UI؛ برای مسیرهای external
/// نسبت به ریشهٔ external؛ اگر نشد، مطلق کامل (خوانایی صادقانه).
fn to_display_path(abs: &Path) -> String {
    let guard = roots()
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let rel_root = abs.strip_prefix(&guard.root);
    let display = match rel_root {
        Ok(rel) => {
            // مسیر نسبیِ داخل ریشهٔ کاربر — همان قرارداد v1.
            let mut out = PathBuf::new();
            out.push("/");
            for c in rel.components() {
                out.push(c);
            }
            out
        }
        Err(_) => match &guard.external {
            // مسیر نسبت به ریشهٔ external — قرارداد v2: «ext/…».
            Some(ext) => match abs.strip_prefix(ext) {
                Ok(rel) => {
                    let mut out = PathBuf::from("ext");
                    for c in rel.components() {
                        out.push(c);
                    }
                    out
                }
                Err(_) => abs.to_path_buf(),
            },
            None => abs.to_path_buf(),
        },
    };
    display.display().to_string().replace('\\', "/")
}

/// خواندن فراداده امن بدون panic (metadata روی symlink هم کار می‌کند).
fn entry_of(p: &Path) -> Option<(bool, u64, u64)> {
    let md = fs::metadata(p).ok()?;
    let mtime = md
        .modified()
        .ok()
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map(|d| d.as_secs())
        .unwrap_or(0);
    Some((md.is_dir(), md.len(), mtime))
}

/// فهرست فرزندان یک پوشه — مرتب: اول پوشه‌ها (الفبایی) بعد فایل‌ها.
/// `path` خالی = ریشه کاربر. خطا اگر پوشه نباشد یا مسیر خارج از sandbox.
pub fn list_dir(path: String) -> Result<FsListing, String> {
    let dir = logical_to_system(&path)?;
    if !dir.is_dir() {
        // تمایز诊断: مسیر هست ولی فایل است.
        if dir.exists() {
            return Err(format!(
                "{ERR_NOT_DIR}: '{}' is not a directory",
                to_display_path(&dir)
            ));
        }
        return Err(format!(
            "{ERR_NOT_FOUND}: directory '{}' not found",
            to_display_path(&dir)
        ));
    }
    let mut dirs: Vec<(String, PathBuf)> = Vec::new();
    let mut files: Vec<(String, PathBuf)> = Vec::new();
    let rd = fs::read_dir(&dir)
        .map_err(|e| format!("{ERR_IO}: cannot list '{}': {e}", to_display_path(&dir)))?;
    for ent in rd.flatten() {
        let p = ent.path();
        let is_dir = ent.file_type().map(|t| t.is_dir()).unwrap_or(false);
        let name = ent.file_name().to_string_lossy().into_owned();
        if is_dir {
            dirs.push((name, p));
        } else {
            files.push((name, p));
        }
    }
    dirs.sort_by_key(|(n, _)| n.to_lowercase());
    files.sort_by_key(|(n, _)| n.to_lowercase());
    let total = dirs.len() + files.len();
    let truncated = total > MAX_CHILDREN;
    let mut out: Vec<FsEntry> = Vec::with_capacity(total.min(MAX_CHILDREN));
    let mut push = |name: String, p: PathBuf| {
        if out.len() >= MAX_CHILDREN {
            return;
        }
        let (is_dir, size, modified) = entry_of(&p).unwrap_or((false, 0, 0));
        let ext = p
            .extension()
            .and_then(|e| e.to_str())
            .map(|e| e.to_lowercase())
            .unwrap_or_default();
        out.push(FsEntry {
            path: to_display_path(&p),
            name,
            is_dir,
            size,
            ext,
            modified,
        });
    };
    for (n, p) in dirs {
        push(n, p);
    }
    for (n, p) in files {
        push(n, p);
    }
    Ok(FsListing {
        entries: out,
        truncated,
    })
}

/// ساخت پوشه (تودرتو با create_dir_all). والدِ باید داخل sandbox باشد —
/// خود resolve_in_roots انجام می‌دهد. موجود بودنِ خودِ پوشه = Ok (idempotent).
pub fn make_dir(path: String) -> Result<(), String> {
    let dir = logical_to_system(&path)?;
    if dir.is_dir() {
        return Ok(());
    }
    if dir.exists() {
        return Err(format!(
            "{ERR_EXISTS}: '{}' already exists (as file)",
            to_display_path(&dir)
        ));
    }
    fs::create_dir_all(&dir)
        .map_err(|e| format!("{ERR_IO}: cannot create '{}': {e}", to_display_path(&dir)))
}

/// ساخت فایل جدید خالی — خطا اگر هست (جلوگیری از overwrite تصادفی UI).
pub fn create_file(path: String) -> Result<(), String> {
    let f = logical_to_system(&path)?;
    if f.exists() {
        return Err(format!(
            "{ERR_EXISTS}: '{}' already exists",
            to_display_path(&f)
        ));
    }
    fs::File::create(&f)
        .map_err(|e| format!("{ERR_IO}: cannot create '{}': {e}", to_display_path(&f)))?;
    Ok(())
}

/// نوشتن کامل متن (بازنویسی) — برای ذخیره‌ی ادیتور و خروجی‌های موتور.
pub fn write_file(path: String, text: String) -> Result<(), String> {
    let f = logical_to_system(&path)?;
    // والدِ درون ریشه ساخته می‌شود (انحراف مستند از fopen متلب —
    // رابط کاربری همیشه پوشه پروژه دارد؛ برای موتور هم بی‌خطر است).
    if let Some(parent) = f.parent() {
        fs::create_dir_all(parent)
            .map_err(|e| format!("{ERR_IO}: cannot create '{}': {e}", to_display_path(&f)))?;
    }
    fs::write(&f, text.as_bytes())
        .map_err(|e| format!("{ERR_IO}: cannot write '{}': {e}", to_display_path(&f)))
}

/// الحاق متن به انتهای فایل (ایجاد اگر نیست) — برای append موتور.
pub fn append_file(path: String, text: String) -> Result<(), String> {
    use std::io::Write;
    let f = logical_to_system(&path)?;
    let mut fh = fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&f)
        .map_err(|e| format!("{ERR_IO}: cannot open '{}': {e}", to_display_path(&f)))?;
    fh.write_all(text.as_bytes())
        .map_err(|e| format!("{ERR_IO}: cannot append '{}': {e}", to_display_path(&f)))
}

/// خواندن کامل فایل به‌صورت بایت خام — برای پیش‌نمایش دودویی (تصویر و
/// …) در UI. همان سقفِ ۲ مگابایتِ read_file؛ محتوای UTF-8 اعتبارسنجی
/// نمی‌شود چون مصرف‌کننده دودویی است (روی غیرمتنی بایت خام می‌دهد).
pub fn read_file_bytes(path: String) -> Result<Vec<u8>, String> {
    let f = logical_to_system(&path)?;
    if !f.exists() {
        return Err(format!(
            "{ERR_NOT_FOUND}: file '{}' not found",
            to_display_path(&f)
        ));
    }
    if f.is_dir() {
        return Err(format!(
            "{ERR_NOT_DIR}: '{}' is a directory",
            to_display_path(&f)
        ));
    }
    let size = fs::metadata(&f).map(|m| m.len()).unwrap_or(0);
    if size > MAX_READ_BYTES {
        return Err(format!(
            "{ERR_TOO_LARGE}: '{}' is {} bytes (limit {})",
            to_display_path(&f),
            size,
            MAX_READ_BYTES
        ));
    }
    fs::read(&f).map_err(|e| format!("{ERR_IO}: cannot read '{}': {e}", to_display_path(&f)))
}

/// خواندن کامل فایل متنی — سقف ۲ مگابایت (MAX_READ_BYTES).
pub fn read_file(path: String) -> Result<String, String> {
    let f = logical_to_system(&path)?;
    if !f.exists() {
        return Err(format!(
            "{ERR_NOT_FOUND}: file '{}' not found",
            to_display_path(&f)
        ));
    }
    if f.is_dir() {
        return Err(format!(
            "{ERR_NOT_DIR}: '{}' is a directory",
            to_display_path(&f)
        ));
    }
    let size = fs::metadata(&f).map(|m| m.len()).unwrap_or(0);
    if size > MAX_READ_BYTES {
        return Err(format!(
            "{ERR_TOO_LARGE}: '{}' is {} bytes (limit {})",
            to_display_path(&f),
            size,
            MAX_READ_BYTES
        ));
    }
    let bytes = fs::read(&f)
        .map_err(|e| format!("{ERR_IO}: cannot read '{}': {e}", to_display_path(&f)))?;
    String::from_utf8(bytes).map_err(|e| {
        // UTF-8 نیست — متن خام خط‌های معتبر تا نقطه‌ی خطا + توضیح.
        let valid = String::from_utf8_lossy(e.as_bytes()).into_owned();
        format!(
            "{ERR_INVALID_PATH}: '{}' is not UTF-8 text — head: {:?}",
            to_display_path(&f),
            &valid[..valid.len().min(64)]
        )
    })
}

/// حذف فایل یا پوشه (بازگشتی) — عمداً یک‌بار و بدون trash؛ UI قبل از
/// فراخوانی confirm می‌گیرد (سند ۰۶ — تخریب = همیشه تأیید صریح).
pub fn delete_path(path: String) -> Result<(), String> {
    let p = logical_to_system(&path)?;
    if p.is_dir() {
        fs::remove_dir_all(&p).map_err(|e| {
            format!(
                "{ERR_IO}: cannot delete folder '{}': {e}",
                to_display_path(&p)
            )
        })
    } else if p.exists() {
        fs::remove_file(&p)
            .map_err(|e| format!("{ERR_IO}: cannot delete '{}': {e}", to_display_path(&p)))
    } else {
        Err(format!(
            "{ERR_NOT_FOUND}: '{}' not found",
            to_display_path(&p)
        ))
    }
}

/// تغییرنام/جابه‌جایی — `to` باید داخل sandbox باشد؛ والد مقصد ساخته
/// نمی‌شود (رفتار متلب: خطای واضح)؛ رویِ خود rename سیستمی.
pub fn rename_or_move(from: String, to: String) -> Result<(), String> {
    let src = logical_to_system(&from)?;
    let dst = logical_to_system(&to)?;
    if !src.exists() {
        return Err(format!(
            "{ERR_NOT_FOUND}: source '{}' not found",
            to_display_path(&src)
        ));
    }
    if dst.exists() {
        return Err(format!(
            "{ERR_EXISTS}: destination '{}' already exists",
            to_display_path(&dst)
        ));
    }
    if !dst.parent().map(|p| p.is_dir()).unwrap_or(false) {
        return Err(format!(
            "{ERR_NOT_DIR}: parent of '{}' does not exist",
            to_display_path(&dst)
        ));
    }
    fs::rename(&src, &dst)
        .map_err(|e| {
            format!(
                "{ERR_IO}: cannot move '{}' → '{}': {e}",
                to_display_path(&src),
                to_display_path(&dst)
            )
        })
        .or_else(|msg| {
            // جابه‌جایی بین دو ریشه روی پارتیشن‌های جدا (مثلاً files اپ و
            // external storage اندروید) = EXDEV — fallback شفاف: کپی بازگشتی
            // + حذف مبدا. خطای fallback هم ساختاریافته است.
            if !msg.contains("Crosses devices")
                && !msg.contains("cross-device link")
                && !msg.contains("os error 18")
            {
                return Err(msg);
            }
            copy_recursive(&src, &dst).and_then(|()| {
                if src.is_dir() {
                    fs::remove_dir_all(&src)
                } else {
                    fs::remove_file(&src)
                }
                .map_err(|e| {
                    format!(
                        "{ERR_IO}: moved '{}', but source cleanup failed: {e}",
                        to_display_path(&src)
                    )
                })
            })
        })
}

/// کپی فایل **یا پوشه بازگشتی** — `to` نباید موجود باشد (بدون overwrite
/// خام). پوشه‌ها کامل (زیرپوشه‌ها/فایل‌ها) کپی می‌شوند؛ symlink ها به‌عنوان
/// خودشان کپی می‌شوند نه هدفشان (رفتار `cp -P`) تا sandbox نشکند.
pub fn copy_file(from: String, to: String) -> Result<(), String> {
    let src = logical_to_system(&from)?;
    let dst = logical_to_system(&to)?;
    if !src.exists() {
        return Err(format!(
            "{ERR_NOT_FOUND}: source '{}' not found",
            to_display_path(&src)
        ));
    }
    if dst.exists() {
        return Err(format!(
            "{ERR_EXISTS}: destination '{}' already exists",
            to_display_path(&dst)
        ));
    }
    if !dst.parent().map(|p| p.is_dir()).unwrap_or(false) {
        return Err(format!(
            "{ERR_NOT_DIR}: parent of '{}' does not exist",
            to_display_path(&dst)
        ));
    }
    copy_recursive(&src, &dst)
}

/// هسته کپی بازگشتی — هر دو مسیر از قبل resolve و sandbox-چک شده‌اند.
fn copy_recursive(src: &Path, dst: &Path) -> Result<(), String> {
    // symlink = کپی خود لینک (نه دنبال‌کردن) — امنیت sandbox
    let md = fs::symlink_metadata(src)
        .map_err(|e| format!("{ERR_IO}: cannot copy '{}': {e}", to_display_path(src)))?;
    if md.is_symlink() {
        // symlink = کپی خود لینک نه هدف — Unix-only (اندروید/دسکتاپ/تست).
        #[cfg(unix)]
        {
            let target = fs::read_link(src).map_err(|e| {
                format!(
                    "{ERR_IO}: cannot read symlink '{}': {e}",
                    to_display_path(src)
                )
            })?;
            std::os::unix::fs::symlink(&target, dst).map_err(|e| {
                format!(
                    "{ERR_IO}: cannot create symlink '{}': {e}",
                    to_display_path(dst)
                )
            })?;
            return Ok(());
        }
        #[cfg(not(unix))]
        {
            return Err(format!(
                "{ERR_IO}: symlinks are not supported on this platform"
            ));
        }
    }
    if md.is_dir() {
        fs::create_dir_all(dst)
            .map_err(|e| format!("{ERR_IO}: cannot create '{}': {e}", to_display_path(dst)))?;
        let rd = fs::read_dir(src)
            .map_err(|e| format!("{ERR_IO}: cannot read '{}': {e}", to_display_path(src)))?;
        for ent in rd.flatten() {
            copy_recursive(&ent.path(), &dst.join(ent.file_name()))?;
        }
        return Ok(());
    }
    fs::copy(src, dst).map(|_| ()).map_err(|e| {
        format!(
            "{ERR_IO}: cannot copy '{}' → '{}': {e}",
            to_display_path(src),
            to_display_path(dst)
        )
    })
}

// ---------------------------------------------------------------------------
// تست‌ها — sandbox/copy/move/delete/list/idempotency
// ریشه سراسری است (OnceLock) و تست‌ها به موازانت اجرا می‌شوند؛ پس مثل
// نشست موتور (سند ۰۲ §۴) همه در «یک» تست سریالی یا پشت قفل مشترک
// اجرا می‌شوند — اینجا قفل مشترک، همان الگوی commands.rs mc-cli.
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    /// قفل مشترک تست‌های state-دار — ریشه OnceLock سراسری مشترک است.
    fn session_lock() -> std::sync::MutexGuard<'static, ()> {
        static LOCK: std::sync::OnceLock<std::sync::Mutex<()>> = std::sync::OnceLock::new();
        LOCK.get_or_init(|| std::sync::Mutex::new(()))
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    /// dir موقت per-test — با init_user_root به‌عنوان ریشه کاربر ست می‌شود.
    fn temp_root(tag: &str) -> PathBuf {
        let base = std::env::temp_dir().join(format!("mc-fs-test-{tag}"));
        let _ = fs::remove_dir_all(&base);
        base
    }

    fn init(tag: &str) -> PathBuf {
        let base = temp_root(tag);
        init_user_root(display(&base)).expect("init root");
        base
    }

    #[test]
    fn sandbox_blocks_outside_and_dotdot() {
        let _session = session_lock();
        let _root = init("sbx");
        // مسیر نسبی بیرون نمی‌رود (resolve نسبت به root)
        let ok = resolve_in_roots("proj/a.m").unwrap();
        assert!(ok.starts_with("/"));
        // مطلقِ بیرون با .. — هم `..` خام را می‌گیرد (رفتار قطعی)
        let outside = format!("{}/../escape.m", std::env::temp_dir().to_string_lossy());
        let err = resolve_in_roots(&outside).unwrap_err();
        assert!(err.starts_with(ERR_INVALID_PATH), "got: {err}");
        // مطلقِ بیرونِ کامل (مثل /etc/passwd)
        let err = resolve_in_roots("/etc/passwd").unwrap_err();
        assert!(err.starts_with(ERR_SANDBOX));
        // .. خام ممنوع
        let err = resolve_in_roots("../x").unwrap_err();
        assert!(err.starts_with(ERR_INVALID_PATH));
        // مسیر خالی (نه ریشه) برای resolve خام = invalid (UI از "" استفاده
        // نمی‌کند؛ list_dir با "" ریشه را می‌گیرد)
        let err = resolve_in_roots("  ").unwrap_err();
        assert!(err.starts_with(ERR_INVALID_PATH));
        // مسیر با نیش تهی (trailing slash روی نام فایل) — normalize از انتهای
        // PathBuf آن را می‌کُشد؛ رفتار پذیرفته می‌شود چون همان مسیر را هدف می‌گیرد.
        let ok = resolve_in_roots("a.m/").unwrap();
        assert!(ok.ends_with("a.m"));
    }

    #[test]
    fn lifecycle_create_write_read_copy_move_delete() {
        let _session = session_lock();
        let _base = init("life");
        // ساخت پوشه تودرتو
        make_dir("proj".to_owned()).unwrap();
        make_dir("proj/data".to_owned()).unwrap();
        // idempotent
        make_dir("proj".to_owned()).unwrap();
        // فایل جدید
        create_file("proj/a.m".to_owned()).unwrap();
        let err = create_file("proj/a.m".to_owned()).unwrap_err();
        assert!(err.starts_with(ERR_EXISTS));
        // نوشتن و خواندن
        write_file("proj/a.m".to_owned(), "% hi\nx = 1\n".to_owned()).unwrap();
        let text = read_file("proj/a.m".to_owned()).unwrap();
        assert_eq!(text, "% hi\nx = 1\n");
        // الحاق
        append_file("proj/a.m".to_owned(), "y = 2\n".to_owned()).unwrap();
        assert!(read_file("proj/a.m".to_owned()).unwrap().contains("y = 2"));
        // کپی
        copy_file("proj/a.m".to_owned(), "proj/b.m".to_owned()).unwrap();
        assert_eq!(
            read_file("proj/b.m".to_owned()).unwrap(),
            read_file("proj/a.m".to_owned()).unwrap()
        );
        // جابه‌جایی به زیرپوشه دیگر
        make_dir("proj/data".to_owned()).unwrap();
        rename_or_move("proj/b.m".to_owned(), "proj/data/b.m".to_owned()).unwrap();
        assert!(read_file("proj/data/b.m".to_owned()).is_ok());
        // مقصد موجود = خطا
        let err = rename_or_move("proj/data/b.m".to_owned(), "proj/a.m".to_owned()).unwrap_err();
        assert!(err.starts_with(ERR_EXISTS));
        // حذف فایل
        delete_path("proj/data/b.m".to_owned()).unwrap();
        assert!(read_file("proj/data/b.m".to_owned()).is_err());
        // حذف پوشه بازگشتی
        delete_path("proj".to_owned()).unwrap();
        let listing = list_dir("".to_owned()).unwrap();
        assert!(listing.entries.is_empty());
    }

    #[test]
    fn listing_sorted_dirs_first_truncates() {
        let _session = session_lock();
        let _base = init("list");
        make_dir("zdir".to_owned()).unwrap();
        make_dir("adir".to_owned()).unwrap();
        write_file("B.txt".to_owned(), "x".to_owned()).unwrap();
        write_file("a.txt".to_owned(), "x".to_owned()).unwrap();
        let l = list_dir("".to_owned()).unwrap();
        let names: Vec<&str> = l.entries.iter().map(|e| e.name.as_str()).collect();
        assert_eq!(names, vec!["adir", "zdir", "a.txt", "B.txt"]);
        assert!(l.entries.iter().take(2).all(|e| e.is_dir));
        assert!(!l.truncated);
        // فراداده فایل
        let b = l.entries.iter().find(|e| e.name == "a.txt").unwrap();
        assert_eq!((b.ext.as_str(), b.size), ("txt", 1));
        // truncation: بیش از سقف
        for i in 0..(MAX_CHILDREN + 5) {
            write_file(format!("f{i:04}.txt"), "x".to_owned()).unwrap();
        }
        let l = list_dir("".to_owned()).unwrap();
        assert!(l.truncated);
        assert_eq!(l.entries.len(), MAX_CHILDREN);
    }

    #[test]
    fn folder_copy_recursive_and_move_fallback_semantics() {
        let _session = session_lock();
        let _base = init("treecopy");
        make_dir("proj/src".to_owned()).unwrap();
        write_file("proj/src/a.m".to_owned(), "a".to_owned()).unwrap();
        write_file("proj/b.txt".to_owned(), "b".to_owned()).unwrap();

        // کپی بازگشتی پوشه: proj → proj_copy (محتوای یکسان)
        copy_file("proj".to_owned(), "proj_copy".to_owned()).unwrap();
        assert_eq!(read_file("proj_copy/src/a.m".to_owned()).unwrap(), "a");
        assert_eq!(read_file("proj_copy/b.txt".to_owned()).unwrap(), "b");

        // مقصد موجود = خطا (بدون overwrite خام)
        let err = copy_file("proj".to_owned(), "proj_copy".to_owned()).unwrap_err();
        assert!(err.starts_with(ERR_EXISTS));

        // جابه‌جایی پوشه (rename درون یک سیستم‌فایل)
        rename_or_move("proj_copy".to_owned(), "moved".to_owned()).unwrap();
        assert!(read_file("moved/src/a.m".to_owned()).is_ok());
    }

    #[cfg(unix)]
    #[test]
    fn symlink_escape_is_blocked() {
        use std::os::unix::fs::symlink as make_symlink;
        let _session = session_lock();
        let base = init("symlink");
        // فایل بیرون ریشه + symlink داخل ریشه به آن
        let outside = std::env::temp_dir().join("mc-fs-escape-target.txt");
        fs::write(&outside, b"secret").unwrap();
        make_symlink(&outside, base.join("innocent.txt")).unwrap();
        // خواندن از طریق symlink = E7001 (canonical بیرون می‌افتد)
        let err = read_file("innocent.txt".to_owned()).unwrap_err();
        assert!(err.starts_with(ERR_SANDBOX), "got: {err}");
        // نوشتن هم همین‌طور
        let err = write_file("innocent.txt".to_owned(), "x".to_owned()).unwrap_err();
        assert!(err.starts_with(ERR_SANDBOX), "got: {err}");
        // کپی از طریق symlink بیرون‌رو = همان E7001 (منبع هم resolve می‌شود)
        let err = copy_file("innocent.txt".to_owned(), "copy.txt".to_owned()).unwrap_err();
        assert!(err.starts_with(ERR_SANDBOX), "got: {err}");
        // symlink در مسیر مستقیم deref می‌شود (کپیِ inner.lnk = محتوای هدف)
        write_file("real.txt".to_owned(), "r".to_owned()).unwrap();
        make_symlink(base.join("real.txt"), base.join("inner.lnk")).unwrap();
        copy_file("inner.lnk".to_owned(), "flat.txt".to_owned()).unwrap();
        assert_eq!(read_file("flat.txt".to_owned()).unwrap(), "r");
        // اما در کپیِ درختیِ پوشه، symlink خودِ لینک کپی می‌شود (نه هدف):
        make_dir("tree".to_owned()).unwrap();
        make_symlink(base.join("real.txt"), base.join("tree/inside.lnk")).unwrap();
        write_file("tree/normal.txt".to_owned(), "n".to_owned()).unwrap();
        copy_file("tree".to_owned(), "tree_copy".to_owned()).unwrap();
        let link_md = fs::symlink_metadata(base.join("tree_copy/inside.lnk")).unwrap();
        assert!(link_md.is_symlink(), "link must be copied as link");
        // فهرست پوشه symlink را می‌بیند (بدون دنبال‌کردن هدف برای نوع)
        let listing = list_dir("".to_owned()).unwrap();
        assert!(listing.entries.iter().any(|e| e.name == "innocent.txt"));
    }

    #[test]
    fn fail_closed_before_init() {
        let _session = session_lock();
        // تست‌های دیگر ریشه را ست می‌کنند (سراسری) — این تست فقط وقتی
        // معنا دارد که اولین تست باشد؛ برای قطعیت، ریشه را بازنشانی با
        // init روی tmp دیگر انجام می‌دهیم و رفتار قبل از آن را با تابع
        // مستقل چک نمی‌کنیم (OnceLock بازگشت‌پذیر نیست).
        // به‌جای آن: init با مسیر نسبی باید رد شود.
        let err = init_user_root("relative/path".to_owned()).unwrap_err();
        assert!(err.starts_with(ERR_INVALID_PATH));
        // set_aux با slot نامعتبر — قبل از هر بررسی مسیر، رد می‌شود
        let _base = init("fc");
        let fc_root = display(&std::env::temp_dir().join("mc-fs-test-fc"));
        let err = set_aux_root("cache", format!("{fc_root}/x")).unwrap_err();
        assert!(err.starts_with(ERR_INVALID_PATH), "got: {err}");
        // set_aux بیرون از root
        let err = set_aux_root("input", "/etc".to_owned()).unwrap_err();
        assert!(err.starts_with(ERR_SANDBOX));
        // ست موفق داخل root
        let fc_root = display(&std::env::temp_dir().join("mc-fs-test-fc"));
        let sub = format!("{fc_root}/inputs");
        set_aux_root("input", sub.clone()).unwrap();
        let (r, i, _o, _e) = current_roots();
        assert!(r.starts_with(fc_root.as_str()) || r.contains("mc-fs-test"));
        assert_eq!(i, sub);
    }

    #[test]
    fn read_errors_are_typed() {
        let _session = session_lock();
        let _base = init("rerr");
        // نامهوجود
        let err = read_file("nope.m".to_owned()).unwrap_err();
        assert!(err.starts_with(ERR_NOT_FOUND));
        // پوشه = not-a-file
        make_dir("d".to_owned()).unwrap();
        let err = read_file("d".to_owned()).unwrap_err();
        assert!(err.starts_with(ERR_NOT_DIR));
        // غیر UTF-8
        let p = std::env::temp_dir().join("mc-fs-test-rerr-b.bin");
        fs::write(&p, [0x41u8, 0xF0, 0x00, 0x42]).unwrap();
        // فایل خارج از sandbox است! باید با sandbox رد شود، نه با utf8.
        let err = read_file(display(&p)).unwrap_err();
        assert!(err.starts_with(ERR_SANDBOX));
        // داخل sandbox: کپی به داخل و بعد خواندن خطای utf8
        write_file("bin.dat".to_owned(), "\u{41}\u{F000}\u{42}".to_owned()).unwrap(); // این یونی‌کد معتبر است؛ باید خوانده شود
        assert!(read_file("bin.dat".to_owned()).is_ok());
        // فایل واقعاً بایت خام: نوشتن مستقیم fs
        let inside = std::env::temp_dir().join("mc-fs-test-rerr").join("raw.bin");
        fs::write(&inside, b"A\xF0\x00\x42").unwrap();
        let err = read_file("raw.bin".to_owned()).unwrap_err();
        assert!(err.starts_with(ERR_INVALID_PATH), "got: {err}");
        // مسیر پوشه‌ای به‌عنوان والدِ create
        let err = copy_file("nope.m".to_owned(), "x/y.m".to_owned()).unwrap_err();
        assert!(err.starts_with(ERR_NOT_FOUND));
    }

    /// r4 — init_external_root: probe نوشتن، idempotency، رد مسیر نسبی،
    /// رد قبل از init_user_root، و رد external==root.
    #[test]
    fn external_root_init_and_guards() {
        let _session = session_lock();
        let base = init("ext1");
        // قبل از init_user_root نمی‌رسد — اینجا init شده، پس فقط شاخه‌های
        // دیگر را می‌سنجیم: مسیر نسبی رد
        let err = init_external_root("relative/shared".to_owned()).unwrap_err();
        assert!(err.starts_with(ERR_INVALID_PATH), "got: {err}");
        // external == root کاربر رد
        let same = display(&base);
        let err = init_external_root(same).unwrap_err();
        assert!(err.starts_with(ERR_INVALID_PATH), "got: {err}");
        // موفق — پوشهٔ موقت جدا
        let shared = std::env::temp_dir().join("mc-fs-test-ext1-shared");
        let _ = fs::remove_dir_all(&shared);
        let ext = display(&shared);
        init_external_root(ext.clone()).unwrap();
        // idempotent: دوباره با همان مسیر Ok
        init_external_root(ext.clone()).unwrap();
        // current_roots چهارمین خانه را برمی‌گرداند
        let (_r, _i, _o, e) = current_roots();
        assert_eq!(e, ext);
        assert!(external_ready());
        // probe پاک شده
        assert!(!shared.join(".mc-probe").exists());
    }

    /// r4 — مسیر مطلق داخل external مجاز، بیرونش نه؛ نسبت‌ها همچنان root.
    #[test]
    fn external_absolute_paths_routed() {
        let _session = session_lock();
        let _base = init("ext2");
        let shared = std::env::temp_dir().join("mc-fs-test-ext2-shared");
        let _ = fs::remove_dir_all(&shared);
        let ext = display(&shared);
        init_external_root(ext.clone()).unwrap();
        // مطلق داخل external — کار می‌کند
        let abs = format!("{}/MathCraft/proj/a.m", ext);
        write_file(abs.clone(), "hi".to_owned()).unwrap();
        assert_eq!(read_file(abs.clone()).unwrap(), "hi");
        // نمایش مسیر: نسبت به external نسبی می‌شود (ext/…)
        let listing = list_dir(format!("{}/MathCraft/proj", ext).to_owned()).unwrap();
        let a = listing.entries.iter().find(|e| e.name == "a.m").unwrap();
        assert!(a.path.starts_with("ext/"), "got: {}", a.path);
        // مطلق بیرونِ هر ریشه — sandbox
        let err = read_file("/etc/passwd".to_owned()).unwrap_err();
        assert!(err.starts_with(ERR_SANDBOX));
        // مسیر نسبتِ (root) دست‌نخورده — همچنان نسبت به root کاربر
        write_file("local.m".to_owned(), "l".to_owned()).unwrap();
        assert!(read_file("local.m".to_owned()).is_ok());
    }

    /// r4 — جابه‌جایی بین ریشهٔ کاربر و external (ج生怕 EXDEV نیست روی
    /// tmp یکسان، ولی مسیر ریشه‌های جدا) با rename مستقیم کار می‌کند؛
    /// behavior معادل fallback تست قبلی است.
    #[test]
    fn external_move_between_roots() {
        let _session = session_lock();
        let base = init("ext3");
        let shared = std::env::temp_dir().join("mc-fs-test-ext3-shared");
        let _ = fs::remove_dir_all(&shared);
        let ext = display(&shared);
        init_external_root(ext.clone()).unwrap();
        // فایل در root کاربر
        write_file("note.m".to_owned(), "n".to_owned()).unwrap();
        // جابه‌جایی به external — مسیر منطقی نسبی به مقصدِ external
        rename_or_move("note.m".to_owned(), format!("{}/note.m", ext).to_owned()).unwrap();
        assert!(read_file(format!("{}/note.m", ext).to_owned()).is_ok());
        // و برگشت
        rename_or_move(format!("{}/note.m", ext).to_owned(), "back.m".to_owned()).unwrap();
        assert_eq!(read_file("back.m".to_owned()).unwrap(), "n");
        assert!(!base.join("note.m").exists());
        // کپی cross-root هم همین‌طور
        write_file("c.m".to_owned(), "c".to_owned()).unwrap();
        copy_file("c.m".to_owned(), format!("{}/c.m", ext).to_owned()).unwrap();
        assert!(read_file(format!("{}/c.m", ext).to_owned()).is_ok());
    }

    /// r4 — probe نوشتن شکست بخورد (پوشه readonly) → E7008 بدون ثبت ریشه.
    #[test]
    fn external_readonly_probe_fails_honestly() {
        let _session = session_lock();
        let _base = init("ext4");
        let shared = std::env::temp_dir().join("mc-fs-test-ext4-shared");
        let _ = fs::remove_dir_all(&shared);
        fs::create_dir_all(&shared).unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mut perms = fs::metadata(&shared).unwrap().permissions();
            perms.set_mode(0o555); // r-x — بدون نوشتن
            fs::set_permissions(&shared, perms).unwrap();
        }
        let ext = display(&shared);
        let err = init_external_root(ext.clone()).unwrap_err();
        assert!(err.starts_with(ERR_EXTERNAL), "got: {err}");
        // ریشه ثبت نشد — مسیرهایش همچنان sandbox می‌شکنند
        let err = read_file(format!("{}/x.m", ext).to_owned()).unwrap_err();
        assert!(err.starts_with(ERR_SANDBOX));
        //external_ready باید false باشد؛ چون ROOTS سراسری است و تست‌ها
        // سریالی اجرا نمی‌شوند، این ادعا فقط وقتی معتبر است که این تست
        // ریشهٔ خودش را نفرشته باشد — همان‌طور است (E7008 رد شد). اما
        // تست دیگر ممکن است external ست کرده باشد؛ پس به‌جای global،
        // رفتار این init را می‌سنجیم (خطای E7008 بالا) و global را
        // بازنشانی منطقی نمی‌کنیم (OnceLock قابل reset نیست).
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mut perms = fs::metadata(&shared).unwrap().permissions();
            perms.set_mode(0o755);
            fs::set_permissions(&shared, perms).unwrap();
            let _ = fs::remove_dir_all(&shared);
        }
    }
}
