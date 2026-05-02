//! Pure rendering logic. Takes a boolean module grid (true = dark) plus a
//! quiet-zone size, returns the rendered string. The CLI shell wraps this
//! around `qrcode::QrCode`. Keeping this as a free function lets us
//! exercise it with synthetic grids in unit tests, no qrcode dep.
//!
//! Each output character represents two vertically-stacked QR modules.
//! That keeps the rendered QR roughly square in a typical terminal cell
//! (which is ~2:1 tall:wide).

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Theme {
    /// Dark cells render as visible blocks (default — for dark terminals).
    Dark,
    /// Light cells render as visible blocks (for light terminals).
    Inverted,
}

/// Render a square QR module grid into half-block ASCII art.
///
/// `width` is the size of the inner module grid (no quiet zone). `is_dark`
/// is queried for in-grid coordinates only; the renderer adds `border`
/// modules of light quiet zone on every side.
pub fn render<F>(width: usize, border: usize, theme: Theme, is_dark: F) -> String
where
    F: Fn(usize, usize) -> bool,
{
    let total = width + 2 * border;

    // Cell-lookup with quiet zone (out-of-grid = light).
    let dark_at = |x: i64, y: i64| -> bool {
        let bx = border as i64;
        if x < bx || x >= bx + width as i64 { return false; }
        if y < bx || y >= bx + width as i64 { return false; }
        is_dark((x - bx) as usize, (y - bx) as usize)
    };

    let mut out = String::with_capacity(total * total / 2 + total);
    let mut y = 0_i64;
    while y < total as i64 {
        for x in 0..total as i64 {
            let mut top = dark_at(x, y);
            let mut bot = dark_at(x, y + 1);
            if theme == Theme::Inverted {
                top = !top;
                bot = !bot;
            }
            out.push(match (top, bot) {
                (true,  true)  => '\u{2588}', // █  full block
                (true,  false) => '\u{2580}', // ▀  upper half
                (false, true)  => '\u{2584}', // ▄  lower half
                (false, false) => ' ',
            });
        }
        out.push('\n');
        y += 2;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lines(s: &str) -> Vec<&str> {
        s.lines().collect()
    }

    #[test]
    fn empty_grid_with_no_border_is_empty_string() {
        assert_eq!(render(0, 0, Theme::Dark, |_, _| false), "");
    }

    #[test]
    fn all_light_just_quiet_zone_is_blank_lines() {
        // 3 modules wide, 0 border → 2 lines (3 modules in 2 vertical pairs)
        let s = render(3, 0, Theme::Dark, |_, _| false);
        // 3 modules across, in chars: " " * 3
        // 3 rows packed into ceil(3/2)=2 lines
        let ls = lines(&s);
        assert_eq!(ls.len(), 2);
        for l in &ls {
            assert!(l.chars().all(|c| c == ' '), "line should be all spaces, got: {:?}", l);
        }
    }

    #[test]
    fn single_dark_module_at_origin_renders_as_upper_half() {
        // 1×1 grid, no border. (0,0) is dark, no row 1 → top=dark, bot=light → ▀
        let s = render(1, 0, Theme::Dark, |x, y| x == 0 && y == 0);
        assert_eq!(s, "\u{2580}\n");
    }

    #[test]
    fn two_dark_stacked_renders_as_full_block() {
        let s = render(1, 0, Theme::Dark, |_, _| true);
        // 1 module wide, 1 module tall → top=dark, bot=light(off-grid) → ▀
        assert_eq!(s, "\u{2580}\n");
        // 1×2 grid, both dark → top+bot dark → █
        let s = render(2, 0, Theme::Dark, |_, _| true);
        // 2 modules wide × 2 tall, all dark → full block on every cell, packed in 1 line
        let ls = lines(&s);
        assert_eq!(ls.len(), 1);
        assert_eq!(ls[0], "\u{2588}\u{2588}");
    }

    #[test]
    fn inverted_theme_swaps_dark_and_light() {
        // 1×1 dark → ▀ in Dark theme, ' ' in Inverted (because inverted dark→light)
        // but bottom (off-grid = light) becomes dark in inverted → ▄
        let dark = render(1, 0, Theme::Dark, |_, _| true);
        let inv  = render(1, 0, Theme::Inverted, |_, _| true);
        assert_eq!(dark, "\u{2580}\n");
        assert_eq!(inv,  "\u{2584}\n");
    }

    #[test]
    fn border_adds_quiet_zone_on_every_side() {
        // 1×1 grid with border=2 → output is (1 + 4)×(1 + 4) = 5×5 modules
        let s = render(1, 2, Theme::Dark, |_, _| true);
        let ls = lines(&s);
        // 5 vertical modules → 3 lines (ceil(5/2))
        assert_eq!(ls.len(), 3);
        // 5 horizontal chars per line
        for l in &ls {
            assert_eq!(l.chars().count(), 5);
        }
        // Every char in the first line is ' ' (quiet zone fully above the dark module)
        assert_eq!(ls[0], "     ");
        // Middle line: x=2 is dark (top of dark module), x=2's bot is light → ▀ at x=2; rest blank
        assert_eq!(ls[1], "  \u{2580}  ");
        // Last line: bottom of grid + extra quiet zone → all blank
        assert_eq!(ls[2], "     ");
    }

    #[test]
    fn alternating_pattern_renders_expected_blocks() {
        // 2×2 checkerboard:  (0,0)D (1,0)L
        //                    (0,1)L (1,1)D
        // top row pair: top=(0,0)D, bot=(0,1)L → ▀ ; top=(1,0)L, bot=(1,1)D → ▄
        let s = render(2, 0, Theme::Dark, |x, y| (x + y) % 2 == 0);
        let ls = lines(&s);
        assert_eq!(ls.len(), 1);
        assert_eq!(ls[0], "\u{2580}\u{2584}");
    }
}
