//! لایه‌ی نازک FRB روی mc-fs — قرارداد task61 (مدیریت فایل داخلی اپ).
//!
//! منطق واقعی (sandbox resolve، سقف‌ها، مرتب‌سازی) در crate مستقل `mc-fs`
//! است تا موتور (mc-interp) هم بتواند از همان سیاست I/O بگذرد بدون
//! وابستگی به FRB. انواع قرارداد در api.rs تعریف می‌شوند — فریم‌ورک
//! codegen فقط تعریفِ مستقیم در crate::api را می‌بیند (re-export از
//! ماژول دیگر را نادیده می‌گیرد) و codecها باید روی نوعِ همین crate
//! باشند (قاعده coherence). این فاساد فقط عملیات‌ها را با تبدیل DTO
//! می‌پوشاند.

use crate::api::{FsEntry, FsListResult, FsListing, FsOpResult, FsReadBytesResult, FsReadResult};
use mc_fs::FsEntry as CoreFsEntry;

/// تبدیل DTO mc-fs → DTO قرارداد api.
fn to_dto(e: CoreFsEntry) -> FsEntry {
    FsEntry {
        name: e.name,
        path: e.path,
        is_dir: e.is_dir,
        size: e.size,
        ext: e.ext,
        modified: e.modified,
    }
}

fn fs_op(r: Result<(), String>) -> FsOpResult {
    match r {
        Ok(()) => FsOpResult::Ok,
        Err(message) => FsOpResult::Err { message },
    }
}

pub fn list(path: String) -> FsListResult {
    match mc_fs::list_dir(path) {
        Ok(l) => FsListResult {
            listing: FsListing {
                entries: l.entries.into_iter().map(to_dto).collect(),
                truncated: l.truncated,
            },
            error: None,
        },
        Err(message) => FsListResult {
            listing: FsListing {
                entries: Vec::new(),
                truncated: false,
            },
            error: Some(message),
        },
    }
}

pub fn init_user_root(root: String) -> FsOpResult {
    fs_op(mc_fs::init_user_root(root).map(|_| ()))
}

pub fn set_aux_root(which: String, path: String) -> FsOpResult {
    fs_op(mc_fs::set_aux_root(&which, path).map(|_| ()))
}

/// r4 — مقداردهی ریشهٔ حافظهٔ اشتراکی دستگاه (probe نوشتن داخلش).
pub fn init_external_root(external: String) -> FsOpResult {
    fs_op(mc_fs::init_external_root(external).map(|_| ()))
}

/// r4 — آیا ریشهٔ external فعال است؟ (UI برای پیشنهاد انتقال پروژه.)
pub fn external_ready() -> bool {
    mc_fs::external_ready()
}

/// ریشه‌های فعلی: (root, input, output, external) — تهی = ست‌نشده.
pub fn roots() -> Vec<String> {
    let (r, i, o, e) = mc_fs::current_roots();
    vec![r, i, o, e]
}

pub fn make_dir(path: String) -> FsOpResult {
    fs_op(mc_fs::make_dir(path))
}

pub fn create_file(path: String) -> FsOpResult {
    fs_op(mc_fs::create_file(path))
}

pub fn write_file(path: String, text: String) -> FsOpResult {
    fs_op(mc_fs::write_file(path, text))
}

pub fn read_file(path: String) -> FsReadResult {
    match mc_fs::read_file(path) {
        Ok(text) => FsReadResult {
            text: Some(text),
            error: None,
        },
        Err(message) => FsReadResult {
            text: None,
            error: Some(message),
        },
    }
}

/// خواندن بایت خام — پیش‌نمایش دودویی UI (تصویر و …).
pub fn read_file_bytes(path: String) -> FsReadBytesResult {
    match mc_fs::read_file_bytes(path) {
        Ok(bytes) => FsReadBytesResult {
            bytes: Some(bytes),
            error: None,
        },
        Err(message) => FsReadBytesResult {
            bytes: None,
            error: Some(message),
        },
    }
}

pub fn append_file(path: String, text: String) -> FsOpResult {
    fs_op(mc_fs::append_file(path, text))
}

pub fn delete_path(path: String) -> FsOpResult {
    fs_op(mc_fs::delete_path(path))
}

pub fn rename_or_move(from: String, to: String) -> FsOpResult {
    fs_op(mc_fs::rename_or_move(from, to))
}

pub fn copy_file(from: String, to: String) -> FsOpResult {
    fs_op(mc_fs::copy_file(from, to))
}
