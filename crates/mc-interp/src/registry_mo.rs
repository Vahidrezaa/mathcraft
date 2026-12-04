//! رجیستری تسک ۶۰ — چندخروجی‌های بنیادی زبان: `[m, n] = size`، `[m, i] = max`،
//! `[r, c, v] = find`، `[R, P] = corrcoef`، `[X, Y] = meshgrid`، `[v, i] = sort`.
//!
//! مکانیزم همان `lookup_multi` در [`crate::registry_p2`] است؛ این‌ها وقتی
//! انتخاب می‌شوند که انتساب چندهدفه باشد (`targets.len() > 1` یا هدف `~`).

pub type MultiBuiltin = crate::registry_p2::MultiBuiltin;

/// یافتن builtin چندخروجی این ماژول.
pub fn lookup_multi(name: &str) -> Option<MultiBuiltin> {
    MO_TABLE.iter().find(|(n, _)| *n == name).map(|(_, f)| *f)
}

static MO_TABLE: &[(&str, MultiBuiltin)] = &[];
