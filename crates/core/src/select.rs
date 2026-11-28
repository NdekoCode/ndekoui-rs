//! The rules of Base UI 1.9.0's Select that read no page: the label the
//! trigger shows for the value, when a mouse release over an item picks
//! it, and how the scroll arrows show and step through a long list.
//!
//! Each flavour's select parts keep the state, read the page for these
//! answers and apply them. The highlight lives in `list_navigation` and
//! `typeahead`, as for a menu.

use crate::popup::OpenChangeReason;

/// How long a select stays open before a mouse release over an item picks
/// it, in milliseconds, Base UI's `SELECTED_DELAY`: a quick press and
/// release on the trigger only opens the list.
pub const SELECTED_DELAY_MS: u32 = 400;

/// The square of the distance, in pixels, the pointer must drag over the
/// items with its button down before a release picks an unselected item.
const DRAG_DISTANCE_SQUARED: f64 = 64.0;

/// How close to an edge, in pixels, a scroll counts as at that edge, Base
/// UI's `SCROLL_EDGE_TOLERANCE_PX`.
pub const SCROLL_EDGE_TOLERANCE: f64 = 1.0;

/// The pause between two steps of a scroll arrow under the pointer, in
/// milliseconds.
pub const SCROLL_ARROW_STEP_MS: u32 = 40;

/// One entry of a select's `items`: the label the trigger shows for a
/// value.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ItemLabel {
    /// The value an item holds.
    pub value: String,
    /// What the trigger shows while that value is selected.
    pub label: String,
}

impl ItemLabel {
    /// The entry that shows `label` for `value`.
    pub fn new(value: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            value: value.into(),
            label: label.into(),
        }
    }
}

/// Whether the select holds a value, Base UI's `hasSelectedValue`: an empty
/// string counts as none.
pub fn has_selected_value(value: Option<&str>) -> bool {
    let Some(value) = value else {
        return false;
    };
    !value.is_empty()
}

/// What the trigger shows for `value`, as Base UI's `resolveSelectedLabel`
/// reads `items`: the entry's label, else the value itself. No value shows
/// an empty text.
pub fn selected_label<'a>(value: Option<&'a str>, items: &'a [ItemLabel]) -> &'a str {
    let Some(value) = value else {
        return "";
    };
    let found = items.iter().find(|item| item.value == value);
    let Some(found) = found else {
        return value;
    };
    &found.label
}

/// Whether a mouse release over an item picks it, which Base UI's
/// `SelectItem` asks on `mouseup` for a press that began on the trigger.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ReleaseGate {
    /// Whether a release over the selected item picks it: once the list
    /// has been open for `SELECTED_DELAY_MS`.
    pub allows_selected: bool,
    /// Whether a release over another item picks it: after the delay, or
    /// once the pointer dragged far enough.
    pub allows_unselected: bool,
    /// How far the pointer dragged down or up with its button held, in
    /// pixels.
    pub drag_y: f64,
}

impl ReleaseGate {
    /// The list has been open long enough: a release over any item picks
    /// it.
    pub fn open_long_enough(&mut self) {
        self.allows_selected = true;
        self.allows_unselected = true;
    }

    /// The pointer moved `movement_y` pixels over an item with its primary
    /// button held: far enough, a release over another item picks it.
    pub fn drag(&mut self, movement_y: f64) {
        self.drag_y += movement_y;
        let squared = self.drag_y * self.drag_y;
        let is_far = squared >= DRAG_DISTANCE_SQUARED;
        if is_far {
            self.allows_unselected = true;
        }
    }

    /// A press or a release starts the drag over.
    pub fn reset_drag(&mut self) {
        self.drag_y = 0.0;
    }

    /// Whether a release over an item that is `selected`, or not, picks it.
    pub fn release_picks(&self, selected: bool) -> bool {
        if selected {
            return self.allows_selected;
        }
        self.allows_unselected
    }
}

/// The farthest a box scrolls, Base UI's `getMaxScrollOffset`.
pub fn max_scroll_offset(scroll_size: f64, client_size: f64) -> f64 {
    let room = scroll_size - client_size;
    room.max(0.0)
}

/// A scroll offset kept within `0..=max`, snapped to an edge it is within
/// a pixel of, Base UI's `normalizeScrollOffset`.
pub fn normalize_scroll_offset(value: f64, max: f64) -> f64 {
    if max <= 0.0 {
        return 0.0;
    }
    let clamped = value.clamp(0.0, max);
    let start_distance = clamped;
    let end_distance = max - clamped;
    let near_start = start_distance <= SCROLL_EDGE_TOLERANCE;
    let near_end = end_distance <= SCROLL_EDGE_TOLERANCE;
    let near_both = near_start && near_end;
    if near_both {
        let start_is_closer = start_distance <= end_distance;
        if start_is_closer {
            return 0.0;
        }
        return max;
    }
    if near_start {
        return 0.0;
    }
    if near_end {
        return max;
    }
    clamped
}

/// The scroll of a select's list, as its scroll arrows read it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ListScroll {
    /// The list's `scrollTop`.
    pub scroll_top: f64,
    /// The list's `scrollHeight`.
    pub scroll_height: f64,
    /// The list's `clientHeight`.
    pub client_height: f64,
}

impl ListScroll {
    /// The farthest the list scrolls.
    pub fn max_scroll_top(self) -> f64 {
        max_scroll_offset(self.scroll_height, self.client_height)
    }

    /// The scroll offset, snapped to an edge it is within a pixel of.
    pub fn normalized_top(self) -> f64 {
        let max = self.max_scroll_top();
        normalize_scroll_offset(self.scroll_top, max)
    }
}

/// Which scroll arrows show, as Base UI's `handleScrollArrowVisibility`
/// tells.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ScrollArrows {
    /// Whether the list can scroll up.
    pub up: bool,
    /// Whether the list can scroll down.
    pub down: bool,
}

/// The arrows a list at `scroll` shows: up once it left the top, down
/// until it reaches the bottom.
pub fn scroll_arrows(scroll: ListScroll) -> ScrollArrows {
    let max = scroll.max_scroll_top();
    let top = scroll.normalized_top();
    ScrollArrows {
        up: top > 0.0,
        down: top < max,
    }
}

/// An item's box inside the list, from its `offsetTop` and
/// `offsetHeight`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ItemBox {
    /// The item's `offsetTop`.
    pub top: f64,
    /// The item's `offsetHeight`.
    pub height: f64,
}

/// Where the list scrolls for one step of a scroll arrow, Base UI's
/// `getTargetScrollTop`: up, the item above the first one in full view
/// comes in under the arrow; down, the item below the last one in full
/// view comes in above it.
pub fn arrow_step_target(
    items: &[ItemBox],
    is_up: bool,
    scroll: ListScroll,
    arrow_height: f64,
) -> f64 {
    let max = scroll.max_scroll_top();
    let top = scroll.normalized_top();
    if is_up {
        return step_up_target(items, top, arrow_height, max);
    }
    step_down_target(items, top, scroll.client_height, arrow_height, max)
}

fn step_up_target(items: &[ItemBox], top: f64, arrow_height: f64, max: f64) -> f64 {
    let visible_top = top + arrow_height - SCROLL_EDGE_TOLERANCE;
    let first_visible = items.iter().position(|item| item.top >= visible_top);
    let first_visible = first_visible.unwrap_or(0);
    let Some(target) = first_visible.checked_sub(1) else {
        return 0.0;
    };
    let target_item = items[target];
    let offset = target_item.top - arrow_height;
    normalize_scroll_offset(offset, max)
}

fn step_down_target(
    items: &[ItemBox],
    top: f64,
    client_height: f64,
    arrow_height: f64,
    max: f64,
) -> f64 {
    let Some(last_index) = items.len().checked_sub(1) else {
        return max;
    };
    let visible_bottom = top + client_height - arrow_height + SCROLL_EDGE_TOLERANCE;
    let first_cut = items
        .iter()
        .position(|item| item.top + item.height > visible_bottom);
    let last_visible = match first_cut {
        Some(index) => index.saturating_sub(1),
        None => last_index,
    };
    let target = last_visible + 1;
    let is_past_end = target > last_index;
    if is_past_end {
        return max;
    }
    let target_item = items[target];
    let bottom = target_item.top + target_item.height;
    let offset = bottom - client_height + arrow_height;
    normalize_scroll_offset(offset, max)
}

/// Whether closing the list for `reason` tells the focus manager how it
/// closed. Base UI's Select closes from an item press or a cancelled open
/// through its own store, which skips the floating root's `openchange`, so
/// the trigger takes the focus back without a forced focus ring.
pub fn close_reaches_focus_manager(reason: OpenChangeReason) -> bool {
    let through_store =
        reason == OpenChangeReason::ItemPress || reason == OpenChangeReason::CancelOpen;
    !through_store
}

#[cfg(test)]
mod tests {
    use super::*;

    fn priorities() -> Vec<ItemLabel> {
        vec![
            ItemLabel::new("urgent", "Urgent"),
            ItemLabel::new("medium", "Medium"),
        ]
    }

    #[test]
    fn an_empty_string_is_no_value() {
        assert!(!has_selected_value(None));
        assert!(!has_selected_value(Some("")));
        assert!(has_selected_value(Some("medium")));
    }

    #[test]
    fn the_label_comes_from_the_items_or_the_value() {
        let items = priorities();
        assert_eq!(selected_label(Some("medium"), &items), "Medium");
        assert_eq!(selected_label(Some("low"), &items), "low");
        assert_eq!(selected_label(None, &items), "");
    }

    #[test]
    fn a_quick_release_picks_nothing() {
        let gate = ReleaseGate::default();
        assert!(!gate.release_picks(true));
        assert!(!gate.release_picks(false));
    }

    #[test]
    fn a_drag_of_eight_pixels_allows_another_item() {
        let mut gate = ReleaseGate::default();
        gate.drag(5.0);
        assert!(!gate.release_picks(false));
        gate.drag(-13.0);
        assert!(gate.release_picks(false));
        assert!(!gate.release_picks(true));
    }

    #[test]
    fn after_the_delay_any_item_is_picked() {
        let mut gate = ReleaseGate::default();
        gate.open_long_enough();
        assert!(gate.release_picks(true));
        assert!(gate.release_picks(false));
    }

    #[test]
    fn offsets_snap_to_the_edges() {
        assert_eq!(normalize_scroll_offset(0.6, 100.0), 0.0);
        assert_eq!(normalize_scroll_offset(99.5, 100.0), 100.0);
        assert_eq!(normalize_scroll_offset(50.0, 100.0), 50.0);
        assert_eq!(normalize_scroll_offset(120.0, 100.0), 100.0);
        assert_eq!(normalize_scroll_offset(10.0, 0.0), 0.0);
    }

    #[test]
    fn arrows_show_where_the_list_can_scroll() {
        let short = ListScroll {
            scroll_top: 0.0,
            scroll_height: 100.0,
            client_height: 100.0,
        };
        assert_eq!(scroll_arrows(short), ScrollArrows::default());
        let middle = ListScroll {
            scroll_top: 40.0,
            scroll_height: 300.0,
            client_height: 100.0,
        };
        let both = ScrollArrows {
            up: true,
            down: true,
        };
        assert_eq!(scroll_arrows(middle), both);
    }

    fn rows() -> Vec<ItemBox> {
        (0..10)
            .map(|index| ItemBox {
                top: f64::from(index) * 30.0,
                height: 30.0,
            })
            .collect()
    }

    #[test]
    fn a_down_step_brings_the_next_item_above_the_arrow() {
        let scroll = ListScroll {
            scroll_top: 0.0,
            scroll_height: 300.0,
            client_height: 100.0,
        };
        let target = arrow_step_target(&rows(), false, scroll, 20.0);
        // Items 0 and 1 fit above the arrow; item 2 ends at 90.
        assert_eq!(target, 10.0);
    }

    #[test]
    fn an_up_step_brings_the_previous_item_under_the_arrow() {
        let scroll = ListScroll {
            scroll_top: 100.0,
            scroll_height: 300.0,
            client_height: 100.0,
        };
        let target = arrow_step_target(&rows(), true, scroll, 20.0);
        // Item 4 is the first under the arrow; item 3 starts at 90.
        assert_eq!(target, 70.0);
    }

    #[test]
    fn item_press_skips_the_focus_manager() {
        assert!(!close_reaches_focus_manager(OpenChangeReason::ItemPress));
        assert!(!close_reaches_focus_manager(OpenChangeReason::CancelOpen));
        assert!(close_reaches_focus_manager(OpenChangeReason::EscapeKey));
    }
}
