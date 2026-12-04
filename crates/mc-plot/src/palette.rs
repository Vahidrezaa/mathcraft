//! پالت رنگ نمودار — ColorOrder پیش‌فرض متلب و رنگ‌های نامی متلب.
//!
//! - [`PALETTE`] = **ColorOrder پیش‌فرض متلب** (۷ رنگ، سیکل می‌شود): خروجی
//!   `plot(x, y)` بدون رنگ صریح دقیقاً همان ترتیب/مقدار متلب را دارد.
//!   مقدار مرجع اینجاست؛ resolve در سمت Dart همان جدول را دارد
//!   (`CdsColors.plotPalette`).
//! - [`MATLAB_NAMED`] رنگ‌های نامی متلب (`'r'`, `'g'`, …) با مقدار **دقیق**
//!   RGB‌اند — پارتی متلب.

/// تعداد رنگ‌های ColorOrder — سیکل ایندکس پالت.
pub const PALETTE_LEN: u8 = 7;

/// ColorOrder پیش‌فرض متلب: `[0 0.4470 0.7410; 0.8500 0.3250 0.0980; …]`
/// گردشده به ۰..۲۵۵ (تولید با کد — تسک ۵۹).
pub const PALETTE: [(u8, u8, u8); PALETTE_LEN as usize] = [
    (0x00, 0x72, 0xBD), // #0072BD
    (0xD9, 0x53, 0x19), // #D95319
    (0xED, 0xB1, 0x20), // #EDB120
    (0x7E, 0x2F, 0x8E), // #7E2F8E
    (0x77, 0xAC, 0x30), // #77AC30
    (0x4D, 0xBE, 0xEE), // #4DBEEE
    (0xA2, 0x14, 0x2F), // #A2142F
];

/// رنگ محور/شبکهٔ پیش‌فرض متلب: `[0.15 0.15 0.15]`.
pub const MATLAB_AXES: (u8, u8, u8) = (0x26, 0x26, 0x26);
/// پس‌زمینهٔ شکل متلب: سفید.
pub const MATLAB_FIGURE_BG: (u8, u8, u8) = (0xFF, 0xFF, 0xFF);

/// ایندکس بعدی سیکل پالت (برای سری بدون رنگ صریح — رفتار متلب:
/// `plot(x,y)` به ترتیب رنگ‌ها پیش می‌رود).
pub fn cycle(index: u64) -> u8 {
    (index % u64::from(PALETTE_LEN)) as u8
}

/// رنگ‌های نامی تک‌حرفی متلب در LineSpec — مقدار R2014b+ (نه RGB خالص؛
/// نام‌های بلند `'red'` و سه‌تایی‌ها RGB خالص می‌مانند — تسک ۵۹).
pub const MATLAB_NAMED: [(&str, (u8, u8, u8)); 8] = [
    ("r", (217, 83, 25)),
    ("g", (119, 172, 48)),
    ("b", (0, 114, 189)),
    ("c", (77, 190, 238)),
    ("m", (126, 47, 142)),
    ("y", (237, 177, 32)),
    ("k", (0, 0, 0)),
    ("w", (255, 255, 255)),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn palette_matches_matlab_color_order() {
        assert_eq!(PALETTE[0], (0x00, 0x72, 0xBD));
        assert_eq!(PALETTE[1], (0xD9, 0x53, 0x19));
        assert_eq!(PALETTE[6], (0xA2, 0x14, 0x2F));
        assert_eq!(PALETTE.len(), 7);
        // گردکردن از مقدار اعشاری مستند متلب
        assert_eq!((0.4470_f64 * 255.0).round() as u8, 114);
        assert_eq!((0.7410_f64 * 255.0).round() as u8, 189);
        assert_eq!((0.0980_f64 * 255.0).round() as u8, 25);
    }

    #[test]
    fn palette_cycle_wraps_at_seven() {
        assert_eq!(cycle(0), 0);
        assert_eq!(cycle(6), 6);
        assert_eq!(cycle(7), 0);
        assert_eq!(cycle(19), 5);
    }

    #[test]
    fn matlab_named_covers_the_eight_short_colors() {
        assert_eq!(MATLAB_NAMED[0], ("r", (217, 83, 25)));
        assert_eq!(MATLAB_NAMED[6], ("k", (0, 0, 0)));
        assert_eq!(MATLAB_NAMED.len(), 8);
    }
}
