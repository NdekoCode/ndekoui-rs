//! The highlight of Base UI 1.9.0's menus, selects and comboboxes, without
//! a DOM: where the arrow keys, Home and End move it through an open list,
//! which keys open the list from its trigger or close a nested one, and
//! which item the list highlights as it opens, as `useListNavigation`
//! decides. The typed-text matching beside it lives in `typeahead`.
//!
//! Each flavour's list part keeps one `ListNavigator` per list, reads the
//! items' flags from the page, hands each event to the navigator, and does
//! what the response says: stop the key, open or close the list, move the
//! highlight, focus an item. Lists laid out as a grid are not covered.

use crate::list_index::{ListStep, first_enabled, is_outside, last_enabled, next_position};

const ARROW_UP: &str = "ArrowUp";
const ARROW_DOWN: &str = "ArrowDown";
const ARROW_LEFT: &str = "ArrowLeft";
const ARROW_RIGHT: &str = "ArrowRight";
const ARROW_PREFIX: &str = "Arrow";
const HOME: &str = "Home";
const END: &str = "End";
const ENTER: &str = "Enter";
const SPACE: &str = " ";
const NO_KEY: &str = "";
const ESCAPE: &str = "Escape";
const TAB: &str = "Tab";
const NO_ITEM: isize = -1;

/// Which arrow keys move the highlight, as the list's `orientation`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ListOrientation {
    /// Up and down, as a menu or a select lies by default.
    #[default]
    Vertical,
    /// Left and right, as a menubar.
    Horizontal,
    /// All four. A list with no parent reads its parent's orientation so.
    Both,
}

/// Whether `key` moves the highlight along `orientation`.
pub fn is_main_orientation_key(key: &str, orientation: ListOrientation) -> bool {
    let is_vertical = is_vertical_arrow(key);
    let is_horizontal = is_horizontal_arrow(key);
    along(orientation, is_vertical, is_horizontal)
}

/// Whether `key` moves the highlight towards the end of the list along
/// `orientation`, or presses the trigger: Enter, Space, or no key at all.
/// A list opened with such a key highlights its first item.
pub fn is_main_orientation_to_end_key(key: &str, orientation: ListOrientation, rtl: bool) -> bool {
    let is_vertical = key == ARROW_DOWN;
    let forward_arrow = forward_arrow_of(rtl);
    let is_horizontal = key == forward_arrow;
    let is_arrow_to_end = along(orientation, is_vertical, is_horizontal);
    let is_press = is_press_key(key);
    is_arrow_to_end || is_press
}

/// Whether `key` opens a nested list from its trigger in a list that lies
/// along `orientation`: the arrow across it, towards the reading end.
pub fn is_cross_orientation_open_key(key: &str, orientation: ListOrientation, rtl: bool) -> bool {
    let forward_arrow = forward_arrow_of(rtl);
    let is_vertical = key == forward_arrow;
    let is_horizontal = key == ARROW_DOWN;
    along(orientation, is_vertical, is_horizontal)
}

/// Whether `key` closes a nested list that lies along `orientation`: the
/// arrow across it, back towards its trigger, or Escape for a list that
/// takes every arrow.
pub fn is_cross_orientation_close_key(
    key: &str,
    orientation: ListOrientation,
    rtl: bool,
    grid: bool,
) -> bool {
    let backward_arrow = backward_arrow_of(rtl);
    let is_vertical = key == backward_arrow;
    let is_horizontal = key == ARROW_UP;
    let takes_every_arrow = orientation == ListOrientation::Both;
    let lies_horizontally = orientation == ListOrientation::Horizontal;
    let is_horizontal_grid = lies_horizontally && grid;
    let closes_on_escape = takes_every_arrow || is_horizontal_grid;
    if closes_on_escape {
        return key == ESCAPE;
    }
    along(orientation, is_vertical, is_horizontal)
}

/// When a list highlights an item as it opens, Base UI's `focusItemOnOpen`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum OpeningHighlight {
    /// When a key opened it, or a screen reader's virtual click.
    #[default]
    Auto,
    /// Each time.
    Always,
    /// Never.
    Never,
}

impl OpeningHighlight {
    /// Whether the list may highlight an item as it opens.
    fn may_highlight(self) -> bool {
        self != Self::Never
    }

    fn of(should_highlight: bool) -> Self {
        if should_highlight {
            return Self::Always;
        }
        Self::Never
    }
}

/// The list's settings that change its keys.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ListOptions {
    /// Which arrow keys move the highlight.
    pub orientation: ListOrientation,
    /// Which arrow keys open the list from its trigger.
    pub trigger_orientation: ListOrientation,
    /// The orientation of the list a nested list opens from, `Both` for a
    /// list with no parent.
    pub parent_orientation: ListOrientation,
    /// Whether the highlight wraps from the last item to the first and
    /// back, Base UI's `loopFocus`.
    pub loops: bool,
    /// Whether a looping step may leave the list instead of wrapping, so
    /// nothing is highlighted, as a combobox's input keeps the focus.
    pub allows_escape: bool,
    /// Whether the page reads right to left, which swaps the left and right
    /// arrows.
    pub rtl: bool,
    /// Whether the list opens from an item of another list, as a submenu.
    pub nested: bool,
    /// Whether the focus stays on the trigger while the highlight moves, as
    /// in a combobox: `aria-activedescendant` names the highlighted item.
    pub virtual_focus: bool,
    /// Whether the arrow keys on the closed trigger open the list.
    pub opens_on_arrow_key_down: bool,
    /// Whether the trigger is an input the user types in, which keeps Home
    /// and End for its text.
    pub typeable_trigger: bool,
    /// When the list highlights an item as it opens.
    pub opening_highlight: OpeningHighlight,
}

impl Default for ListOptions {
    fn default() -> Self {
        Self {
            orientation: ListOrientation::Vertical,
            trigger_orientation: ListOrientation::Vertical,
            parent_orientation: ListOrientation::Both,
            loops: false,
            allows_escape: false,
            rtl: false,
            nested: false,
            virtual_focus: false,
            opens_on_arrow_key_down: true,
            typeable_trigger: false,
            opening_highlight: OpeningHighlight::Auto,
        }
    }
}

/// A key press as the list reads it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ListKey<'a> {
    /// The event's `key`.
    pub key: &'a str,
    /// Whether Shift is held.
    pub shift: bool,
    /// Whether the key composes a character, `event.which === 229`.
    pub composing: bool,
}

/// What the flavour reads of the list and the page as a key reaches the
/// list or its trigger.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ListState<'a> {
    /// Whether the list is open.
    pub open: bool,
    /// The highlighted item the list shows.
    pub active: Option<usize>,
    /// The selected item, as a select has one.
    pub selected: Option<usize>,
    /// One flag per item, true for an item the highlight skips: hidden,
    /// natively disabled, or among the caller's disabled items. Menus and
    /// selects keep `aria-disabled` items in reach.
    pub disabled: &'a [bool],
    /// Whether the key reached the popup's focus element itself.
    pub on_popup: bool,
    /// Whether the focus rests inside the element the key reached but on
    /// none of the items, as on a list that holds the menu role.
    pub focus_off_items: bool,
    /// Whether the key comes from inside an element the popup does not
    /// hold, as a dialog opened from a menu item.
    pub from_outside_popup: bool,
    /// Whether the key reached an input the user types in.
    pub typeable_target: bool,
}

/// Why the list closes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ListClose {
    /// The arrow back across a nested list: close it and focus its
    /// trigger.
    Navigation,
    /// Shift and Tab: close the list and focus its trigger, unless the
    /// caller kept it open.
    FocusOut,
}

/// What a key press asks of the flavour.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ListResponse {
    /// Whether to stop the key: prevent its default action and its
    /// propagation.
    pub stops: bool,
    /// Whether to open the list.
    pub opens: bool,
    /// Whether to close the list, and why.
    pub closes: Option<ListClose>,
    /// The new highlight, when the press moved it: none clears it. Past the
    /// last item when every item is disabled, which highlights nothing.
    pub highlight: Option<Option<usize>>,
    /// Whether to focus the highlighted item again: it was highlighted
    /// already, so no change of the highlight focuses it.
    pub refocuses: bool,
    /// Whether to focus the popup, as a nested list with virtual focus
    /// takes it from its trigger.
    pub focuses_popup: bool,
    /// Whether the step wrapped from one end of the list to the other.
    pub wrapped: bool,
}

/// How the flavour focuses the highlighted item.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FocusPlan {
    /// The item to focus, unless the focus is virtual.
    pub index: usize,
    /// Whether to focus it now rather than in the next frame.
    pub now: bool,
    /// Whether to scroll it into view: after a key, or as the list opens on
    /// the selected item.
    pub reveals: bool,
}

/// What the page reads once the highlight changed, or the list opened or
/// closed: Base UI's effect that keeps the focus on the highlighted item.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ListFacts {
    /// Whether the list is open.
    pub open: bool,
    /// Whether the popup is on the page.
    pub mounted: bool,
    /// Whether the list was open at the last check.
    pub was_open: bool,
    /// Whether the popup was on the page at the last check.
    pub was_mounted: bool,
    /// The highlighted item the list shows.
    pub active: Option<usize>,
    /// The selected item, as a select has one.
    pub selected: Option<usize>,
    /// How many items the list holds.
    pub length: usize,
}

/// What the flavour does after `follow_highlight`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct HighlightFollow {
    /// Drop any focus still queued: nothing is highlighted any more.
    pub cancels_focus: bool,
    /// Highlight the first or last item once the list holds items, with
    /// `opening_index`.
    pub awaits_items: bool,
    /// The highlighted item to focus.
    pub focuses: Option<FocusPlan>,
}

/// The highlight of one list, and what Base UI's `useListNavigation`
/// keeps beside it between events.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ListNavigator {
    /// The highlighted position, `-1` for none.
    index: isize,
    /// The key that opened the list, until the list highlights its first
    /// item.
    opening_key: Option<String>,
    /// Whether the pointer moved last, rather than a key.
    pointer_modality: bool,
    /// Whether the next focus happens now rather than in the next frame.
    focuses_now: bool,
    /// Whether the next focus scrolls the item into view.
    reveals: bool,
    /// When this opening highlights an item, which a virtual click changes.
    opening: OpeningHighlight,
}

impl ListNavigator {
    /// Starts the highlight of a list, on its `selected` item if it has
    /// one.
    pub fn new(options: &ListOptions, selected: Option<usize>) -> Self {
        let index = position_of(selected);
        Self {
            index,
            opening_key: None,
            pointer_modality: true,
            focuses_now: false,
            reveals: false,
            opening: options.opening_highlight,
        }
    }

    /// The highlighted item, the value to hand to the list's
    /// `onNavigate`.
    pub fn highlighted(&self) -> Option<usize> {
        let is_none = self.index < 0;
        if is_none {
            return None;
        }
        let index = self.index as usize;
        Some(index)
    }

    /// Whether the pointer moved last, rather than a key.
    pub fn is_pointer_modality(&self) -> bool {
        self.pointer_modality
    }

    /// Takes a key press on the list: the arrows along it step the
    /// highlight, Home and End reach its ends, the arrow back across a
    /// nested list closes it, and Shift and Tab close the list.
    pub fn list_key_down(
        &mut self,
        options: &ListOptions,
        press: ListKey,
        list: ListState,
    ) -> ListResponse {
        let is_tab = press.key == TAB;
        let is_shift_tab = is_tab && press.shift;
        let has_real_focus = !options.virtual_focus;
        let is_open_with_real_focus = list.open && has_real_focus;
        let closes_on_shift_tab = is_shift_tab && is_open_with_real_focus;
        if closes_on_shift_tab {
            return shift_tab_response(list);
        }
        self.common_key_down(options, press, list)
    }

    /// Takes a key press on the trigger: the arrows along the trigger open
    /// the closed list, and step the highlight of the open one. A nested
    /// list's trigger opens it with the arrow across its parent.
    pub fn trigger_key_down(
        &mut self,
        options: &ListOptions,
        press: ListKey,
        list: ListState,
    ) -> ListResponse {
        let open = list.open;
        self.pointer_modality = false;
        let key = press.key;
        let is_arrow = key.starts_with(ARROW_PREFIX);
        let is_parent_cross_open =
            is_cross_orientation_open_key(key, options.parent_orientation, options.rtl);
        let main_orientation = trigger_axis(options, open);
        let is_main = is_main_orientation_key(key, main_orientation);
        let is_press = is_trigger_press(key);
        let navigates = navigation_key_of(options.nested, is_parent_cross_open, is_main);
        let is_navigation_key = navigates || is_press;
        let forwards_to_list = forwards_keys_to_list(options, list);
        if forwards_to_list {
            return self.common_key_down(options, press, list);
        }
        let stays_closed = !open && !options.opens_on_arrow_key_down;
        let ignores_arrow = stays_closed && is_arrow;
        if ignores_arrow {
            return ListResponse::default();
        }
        if is_navigation_key {
            self.remember_opening_key(options, key);
        }
        if options.nested {
            return self.nested_trigger_key_down(options, is_parent_cross_open, list);
        }
        if !is_main {
            return ListResponse::default();
        }
        if let Some(selected) = list.selected {
            self.index = selected as isize;
        }
        let opens = !open && options.opens_on_arrow_key_down;
        let mut response = ListResponse {
            stops: true,
            opens,
            ..ListResponse::default()
        };
        if !opens {
            response = self.common_key_down(options, press, list);
            response.stops = true;
        }
        if open {
            response.highlight = Some(self.highlighted());
        }
        response
    }

    /// Takes the focus of the trigger itself: an open list with real focus
    /// clears its highlight, the value to hand to `onNavigate`.
    pub fn trigger_focus(&mut self, options: &ListOptions, open: bool) -> Option<Option<usize>> {
        let has_real_focus = !options.virtual_focus;
        let clears = open && has_real_focus;
        if !clears {
            return None;
        }
        self.index = NO_ITEM;
        Some(None)
    }

    /// Takes a `pointerdown` or `pointerenter` on the trigger: a screen
    /// reader's virtual pointer highlights an item as the list opens.
    pub fn trigger_pointer(&mut self, options: &ListOptions, is_virtual_pointer: bool) {
        self.opening = options.opening_highlight;
        let is_auto = options.opening_highlight == OpeningHighlight::Auto;
        let highlights = is_auto && is_virtual_pointer;
        if highlights {
            self.opening = OpeningHighlight::Always;
        }
    }

    /// Takes a `mousedown` or `click` on the trigger: a screen reader's
    /// virtual click highlights an item as the list opens, unless the focus
    /// is virtual.
    pub fn trigger_click(&mut self, options: &ListOptions, is_virtual_click: bool) {
        let is_auto = options.opening_highlight == OpeningHighlight::Auto;
        let follows_click = is_auto && is_virtual_click;
        if follows_click {
            let has_real_focus = !options.virtual_focus;
            self.opening = OpeningHighlight::of(has_real_focus);
        }
    }

    /// Takes a pointer move over the popup: the pointer moved last.
    pub fn popup_pointer_move(&mut self) {
        self.pointer_modality = true;
    }

    /// Takes the focus of the item at `index`: it takes the highlight, the
    /// value to hand to `onNavigate`.
    pub fn item_focus(&mut self, index: usize, list: ListState) -> Option<Option<usize>> {
        self.focuses_now = true;
        self.take_item(index, list)
    }

    /// Takes a mouse move over the item at `index`: it takes the highlight
    /// when the list highlights on hover.
    pub fn item_mouse_move(
        &mut self,
        index: usize,
        list: ListState,
        highlights_on_hover: bool,
    ) -> Option<Option<usize>> {
        self.focuses_now = true;
        self.reveals = false;
        if !highlights_on_hover {
            return None;
        }
        self.take_item(index, list)
    }

    /// Takes the pointer leaving an item for no other item: the highlight
    /// clears when the list highlights on hover and resets on leave. True
    /// when it cleared: hand none to `onNavigate`, drop any focus still
    /// queued, and give the focus back to the popup when an item held it.
    pub fn item_pointer_leave(&mut self, leave: PointerLeave) -> bool {
        let is_touch_or_key = leave.touch || !self.pointer_modality;
        let is_ignored = !leave.open || is_touch_or_key;
        if is_ignored {
            return false;
        }
        self.focuses_now = true;
        let enters_item = leave.to_item;
        let keeps_highlight = !leave.highlights_on_hover || enters_item;
        if keeps_highlight {
            return false;
        }
        if !leave.resets {
            return false;
        }
        self.index = NO_ITEM;
        true
    }

    /// Follows the list as its open state changes or the caller sets another
    /// `opening_highlight`: a closed list forgets its opening key.
    pub fn follow_open(&mut self, open: bool, opening_highlight: OpeningHighlight) {
        if !open {
            self.opening_key = None;
        }
        let is_auto = opening_highlight == OpeningHighlight::Auto;
        let takes_setting = !open || !is_auto;
        if takes_setting {
            self.opening = opening_highlight;
        }
    }

    /// Follows the list as it shows on the page, or the selection changes
    /// while it shows: the highlight goes to the selected item, the value
    /// to hand to `onNavigate` when the list highlights it.
    pub fn list_shown(&mut self, selected: Option<usize>) -> Option<Option<usize>> {
        self.index = position_of(selected);
        let may_highlight = self.opening.may_highlight();
        let has_selection = selected.is_some();
        let highlights = may_highlight && has_selection;
        if !highlights {
            return None;
        }
        self.reveals = true;
        Some(self.highlighted())
    }

    /// Follows the list as it closes or leaves the page: the highlight
    /// clears. Hand none to `onNavigate`.
    pub fn list_hidden(&mut self) {
        self.index = NO_ITEM;
    }

    /// Follows the highlight the list shows, and the list's open state: the
    /// focus goes to the highlighted item, and a list that opens with
    /// nothing highlighted highlights its first or last item once it holds
    /// items.
    pub fn follow_highlight(&mut self, facts: ListFacts) -> HighlightFollow {
        let mut follow = HighlightFollow::default();
        if !facts.open {
            self.focuses_now = false;
            return follow;
        }
        if !facts.mounted {
            return follow;
        }
        let Some(active) = facts.active else {
            self.focuses_now = false;
            let has_selection = facts.selected.is_some();
            if has_selection {
                return follow;
            }
            if facts.was_mounted {
                self.index = NO_ITEM;
                follow.cancels_focus = true;
            }
            let is_opening = !facts.was_open || !facts.was_mounted;
            let highlights = is_opening && self.wants_opening_highlight();
            follow.awaits_items = highlights;
            return follow;
        };
        let position = active as isize;
        let is_item = !is_outside(facts.length, position);
        if !is_item {
            return follow;
        }
        self.index = position;
        let plan = self.focus_plan(active);
        follow.focuses = Some(plan);
        self.reveals = false;
        follow
    }

    /// Highlights the first enabled item as the list opens, or the last
    /// when the arrow towards the start opened it, and forgets the opening
    /// key: the value to hand to `onNavigate`. `disabled` holds the flags
    /// the page gives without the caller's disabled items, so an item with
    /// `disabled` or `aria-disabled` is skipped.
    pub fn opening_index(&mut self, options: &ListOptions, disabled: &[bool]) -> Option<usize> {
        let key = self.opening_key.take();
        let starts_at_first = opens_at_first(options, key.as_deref());
        if starts_at_first {
            self.index = first_enabled(disabled);
        } else {
            self.index = last_enabled(disabled);
        }
        self.highlighted()
    }

    /// Whether the list highlights an item as it opens: when a key opened
    /// it, or each time with `OpeningHighlight::Always`.
    fn wants_opening_highlight(&self) -> bool {
        let may_highlight = self.opening.may_highlight();
        let has_key = self.opening_key.is_some();
        let always = self.opening == OpeningHighlight::Always;
        let has_reason = has_key || always;
        may_highlight && has_reason
    }

    fn focus_plan(&self, index: usize) -> FocusPlan {
        let after_key = !self.pointer_modality;
        let reveals = self.reveals || after_key;
        FocusPlan {
            index,
            now: self.focuses_now,
            reveals,
        }
    }

    /// Base UI's `commonOnKeyDown`, the keys of an open list.
    fn common_key_down(
        &mut self,
        options: &ListOptions,
        press: ListKey,
        list: ListState,
    ) -> ListResponse {
        self.pointer_modality = false;
        self.focuses_now = true;
        let mut response = ListResponse::default();
        if press.composing {
            return response;
        }
        let is_closing = !list.open && list.on_popup;
        if is_closing {
            return response;
        }
        let key = press.key;
        let closes_nested = closes_nested_list(options, key);
        if closes_nested {
            let parent_navigates = is_main_orientation_key(key, options.parent_orientation);
            response.stops = !parent_navigates;
            response.closes = Some(ListClose::Navigation);
            return response;
        }
        self.take_shown_highlight(list);
        let current = self.index;
        let min_index = first_enabled(list.disabled);
        let max_index = last_enabled(list.disabled);
        let keeps_home_and_end = options.typeable_trigger;
        if !keeps_home_and_end {
            self.reach_end(key, min_index, max_index, &mut response);
        }
        let is_main = is_main_orientation_key(key, options.orientation);
        if !is_main {
            return response;
        }
        response.stops = true;
        let to_end = is_main_orientation_to_end_key(key, options.orientation, options.rtl);
        let has_real_focus = !options.virtual_focus;
        let is_open_with_real_focus = list.open && has_real_focus;
        let enters_from_list = is_open_with_real_focus && list.focus_off_items;
        if enters_from_list {
            self.index = entry_position(to_end, min_index, max_index);
            response.highlight = Some(self.highlighted());
            let shown = position_of(list.active);
            response.refocuses = shown == self.index;
            return response;
        }
        let step = ListStep {
            backwards: !to_end,
            loops: options.loops,
            allows_escape: options.allows_escape,
        };
        let landing = next_position(list.disabled, current, step);
        if landing.wrapped {
            // A list drawn as it scrolls needs a frame to hold the item.
            self.focuses_now = false;
        }
        self.index = position_of(landing.index);
        response.highlight = Some(landing.index);
        response.wrapped = landing.wrapped;
        response
    }

    /// Takes the highlight the list shows when the caller kept another one
    /// than the navigator proposed, so the next step starts from it.
    fn take_shown_highlight(&mut self, list: ListState) {
        let Some(active) = list.active else {
            return;
        };
        let shown = active as isize;
        let differs = shown != self.index;
        let is_item = !is_outside(list.disabled.len(), shown);
        let takes = differs && is_item;
        if takes {
            self.index = shown;
        }
    }

    /// Home and End: the highlight goes to the first or last enabled item.
    fn reach_end(
        &mut self,
        key: &str,
        min_index: isize,
        max_index: isize,
        response: &mut ListResponse,
    ) {
        if key == HOME {
            response.stops = true;
            self.index = min_index;
            response.highlight = Some(self.highlighted());
        }
        if key == END {
            response.stops = true;
            self.index = max_index;
            response.highlight = Some(self.highlighted());
        }
    }

    /// Remembers the key that opens the list, to highlight its first or
    /// last item. A nested list forgets an arrow along its parent.
    fn remember_opening_key(&mut self, options: &ListOptions, key: &str) {
        let is_parent_main = is_main_orientation_key(key, options.parent_orientation);
        let forgets = options.nested && is_parent_main;
        if forgets {
            self.opening_key = None;
            return;
        }
        self.opening_key = Some(key.to_string());
    }

    /// A nested list's trigger: the arrow across the parent opens the list,
    /// or highlights the first enabled item of the open one.
    fn nested_trigger_key_down(
        &mut self,
        options: &ListOptions,
        is_parent_cross_open: bool,
        list: ListState,
    ) -> ListResponse {
        let mut response = ListResponse::default();
        if !is_parent_cross_open {
            return response;
        }
        response.stops = true;
        if !list.open {
            response.opens = true;
            return response;
        }
        self.index = first_enabled(list.disabled);
        response.highlight = Some(self.highlighted());
        response.focuses_popup = options.virtual_focus;
        response
    }

    /// Base UI's `syncCurrentTarget`: the item at `index` takes the
    /// highlight of an open list.
    fn take_item(&mut self, index: usize, list: ListState) -> Option<Option<usize>> {
        if !list.open {
            return None;
        }
        let position = index as isize;
        let moves = position != self.index;
        let shown_elsewhere = list.active != Some(index);
        let changes = moves || shown_elsewhere;
        if !changes {
            return None;
        }
        self.index = position;
        Some(Some(index))
    }
}

/// What the flavour reads as the pointer leaves an item.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PointerLeave {
    /// Whether the list is open.
    pub open: bool,
    /// Whether a finger left, rather than a mouse or a pen.
    pub touch: bool,
    /// Whether the pointer went to another item of the list.
    pub to_item: bool,
    /// Whether the list highlights the item under the pointer.
    pub highlights_on_hover: bool,
    /// Whether the highlight clears as the pointer leaves the items, Base
    /// UI's `resetOnPointerLeave`.
    pub resets: bool,
}

/// Shift and Tab on an open list with real focus: the list closes, unless
/// the key comes from an element the popup does not hold.
fn shift_tab_response(list: ListState) -> ListResponse {
    if list.from_outside_popup {
        return ListResponse::default();
    }
    ListResponse {
        stops: true,
        closes: Some(ListClose::FocusOut),
        ..ListResponse::default()
    }
}

/// Whether the key closes the nested list it reached.
fn closes_nested_list(options: &ListOptions, key: &str) -> bool {
    if !options.nested {
        return false;
    }
    is_cross_orientation_close_key(key, options.orientation, options.rtl, false)
}

/// The axis whose arrows the trigger takes: the list's own once it is
/// open.
fn trigger_axis(options: &ListOptions, open: bool) -> ListOrientation {
    if open {
        return options.orientation;
    }
    options.trigger_orientation
}

/// Whether the trigger's key moves the highlight or opens the list: the
/// arrow across the parent for a nested list, the arrow along the trigger
/// otherwise.
fn navigation_key_of(nested: bool, is_parent_cross_open: bool, is_main: bool) -> bool {
    if nested {
        return is_parent_cross_open;
    }
    is_main
}

/// Whether the trigger hands its keys to the open list, as a combobox's
/// input does while the focus is virtual.
fn forwards_keys_to_list(options: &ListOptions, list: ListState) -> bool {
    let is_open_virtual_list = options.virtual_focus && list.open;
    let is_typed_in = !options.nested || list.typeable_target;
    is_open_virtual_list && is_typed_in
}

/// Whether the list opens on its first item: with no key, a key towards
/// the end or a press, and always for a nested list.
fn opens_at_first(options: &ListOptions, key: Option<&str>) -> bool {
    if options.nested {
        return true;
    }
    let Some(key) = key else {
        return true;
    };
    is_main_orientation_to_end_key(key, options.trigger_orientation, options.rtl)
}

/// Where an arrow enters the list from the focus that rests on the list
/// itself: its first enabled item, or its last going back.
fn entry_position(to_end: bool, min_index: isize, max_index: isize) -> isize {
    if to_end {
        return min_index;
    }
    max_index
}

fn position_of(index: Option<usize>) -> isize {
    let Some(index) = index else {
        return NO_ITEM;
    };
    index as isize
}

fn along(orientation: ListOrientation, vertical: bool, horizontal: bool) -> bool {
    match orientation {
        ListOrientation::Vertical => vertical,
        ListOrientation::Horizontal => horizontal,
        ListOrientation::Both => vertical || horizontal,
    }
}

fn is_vertical_arrow(key: &str) -> bool {
    key == ARROW_UP || key == ARROW_DOWN
}

fn is_horizontal_arrow(key: &str) -> bool {
    key == ARROW_LEFT || key == ARROW_RIGHT
}

/// The arrow towards the end of a line: right, or left in a page that
/// reads right to left.
fn forward_arrow_of(rtl: bool) -> &'static str {
    if rtl {
        return ARROW_LEFT;
    }
    ARROW_RIGHT
}

fn backward_arrow_of(rtl: bool) -> &'static str {
    if rtl {
        return ARROW_RIGHT;
    }
    ARROW_LEFT
}

/// Enter, Space, or no key at all, as a screen reader's press gives.
fn is_press_key(key: &str) -> bool {
    let is_enter = key == ENTER;
    let is_space_or_none = key == SPACE || key == NO_KEY;
    is_enter || is_space_or_none
}

/// Enter, or a key that is only blank, as the trigger reads a press.
fn is_trigger_press(key: &str) -> bool {
    let is_enter = key == ENTER;
    let trimmed = key.trim();
    let is_blank = trimmed.is_empty();
    is_enter || is_blank
}
