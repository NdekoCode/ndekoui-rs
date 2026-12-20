#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PageWindow {
    pub pages: Vec<i64>,
    pub show_left_ellipsis: bool,
    pub show_right_ellipsis: bool,
}

fn page_range(start: i64, end: i64) -> Vec<i64> {
    let length = end - start + 1;
    let count = length.max(0);
    (0..count).map(|index| start + index).collect()
}

fn exceeds_half(pages: i64, items_to_display: i64) -> bool {
    let doubled = pages * 2;
    doubled > items_to_display
}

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
