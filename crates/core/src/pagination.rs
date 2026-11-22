//! The pages a pagination shows, as ndekoui's `usePagination` picks them: a
//! window of page numbers around the current page, with an ellipsis on the
//! side where pages are left out.
//!
//! Numbers follow JavaScript's: pages count from 1 and nothing is checked,
//! so a caller that passes a page outside `1..=total_pages` gets what
//! ndekoui would give.

/// The page numbers to draw and the ellipses around them.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PageWindow {
    /// The page numbers, in order.
    pub pages: Vec<i64>,
    /// Whether an ellipsis goes before the first page number.
    pub show_left_ellipsis: bool,
    /// Whether an ellipsis goes after the last page number.
    pub show_right_ellipsis: bool,
}

/// The numbers from `start` to `end`, both included; none when `end` comes
/// before `start`.
fn page_range(start: i64, end: i64) -> Vec<i64> {
    let length = end - start + 1;
    let count = length.max(0);
    (0..count).map(|index| start + index).collect()
}

/// Whether more than half of `items_to_display` pages lie on one side, as
/// `pages > items / 2` compares in JavaScript.
fn exceeds_half(pages: i64, items_to_display: i64) -> bool {
    let doubled = pages * 2;
    doubled > items_to_display
}

/// The pages around `current_page` when the total does not fit, one fewer
/// on each side that shows an ellipsis.
fn visible_range(
    current_page: i64,
    total_pages: i64,
    items_to_display: i64,
    window: &PageWindow,
) -> Vec<i64> {
    let half_display = items_to_display.div_euclid(2);
    let mut start = (current_page - half_display).max(1);
    let mut end = (current_page + half_display).min(total_pages);

    if start == 1 {
        end = items_to_display;
    }
    if end == total_pages {
        start = total_pages - items_to_display + 1;
    }
    if window.show_left_ellipsis {
        start += 1;
    }
    if window.show_right_ellipsis {
        end -= 1;
    }
    page_range(start, end)
}

/// The window of `items_to_display` pages around `current_page` among
/// `total_pages`, with an ellipsis on each side that leaves pages out.
/// When every page fits, all of them, with the ellipsis flags still
/// computed as ndekoui computes them.
pub fn page_window(current_page: i64, total_pages: i64, items_to_display: i64) -> PageWindow {
    let pages_before = current_page - 1;
    let pages_after = total_pages - current_page + 1;
    let mut window = PageWindow {
        pages: Vec::new(),
        show_left_ellipsis: exceeds_half(pages_before, items_to_display),
        show_right_ellipsis: exceeds_half(pages_after, items_to_display),
    };
    let fits_without_ellipsis = total_pages <= items_to_display;

    if fits_without_ellipsis {
        window.pages = page_range(1, total_pages);
        return window;
    }

    window.pages = visible_range(current_page, total_pages, items_to_display, &window);
    window
}

#[cfg(test)]
mod tests {
    use super::*;

    fn window(pages: &[i64], left: bool, right: bool) -> PageWindow {
        PageWindow {
            pages: pages.to_vec(),
            show_left_ellipsis: left,
            show_right_ellipsis: right,
        }
    }

    #[test]
    fn middle_page_shows_both_ellipses() {
        let picked = page_window(4, 12, 5);
        assert_eq!(picked, window(&[3, 4, 5], true, true));
    }

    #[test]
    fn first_page_fills_from_the_start() {
        let picked = page_window(1, 12, 5);
        assert_eq!(picked, window(&[1, 2, 3, 4], false, true));
    }

    #[test]
    fn early_page_has_no_left_ellipsis() {
        let picked = page_window(3, 12, 5);
        assert_eq!(picked, window(&[1, 2, 3, 4], false, true));
    }

    #[test]
    fn last_page_fills_to_the_end() {
        let picked = page_window(12, 12, 5);
        assert_eq!(picked, window(&[9, 10, 11, 12], true, false));
    }

    #[test]
    fn late_page_has_no_right_ellipsis() {
        let picked = page_window(11, 12, 5);
        assert_eq!(picked, window(&[9, 10, 11, 12], true, false));
    }

    #[test]
    fn even_count_splits_like_javascript() {
        let picked = page_window(5, 12, 4);
        assert_eq!(picked, window(&[4, 5, 6], true, true));
    }

    #[test]
    fn total_that_fits_lists_every_page() {
        let picked = page_window(2, 3, 5);
        assert_eq!(picked, window(&[1, 2, 3], false, false));
    }

    #[test]
    fn total_that_fits_keeps_the_flags() {
        let picked = page_window(5, 5, 5);
        assert_eq!(picked, window(&[1, 2, 3, 4, 5], true, false));
    }

    #[test]
    fn no_pages_draws_nothing() {
        let picked = page_window(1, 0, 5);
        assert_eq!(picked, window(&[], false, false));
    }
}
