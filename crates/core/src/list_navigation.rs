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

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ListOrientation {
    #[default]
    Vertical,
    Horizontal,
    Both,
}

pub fn is_main_orientation_key(key: &str, orientation: ListOrientation) -> bool {
    let is_vertical = is_vertical_arrow(key);
    let is_horizontal = is_horizontal_arrow(key);
    along(orientation, is_vertical, is_horizontal)
}

pub fn is_main_orientation_to_end_key(key: &str, orientation: ListOrientation, rtl: bool) -> bool {
    let is_vertical = key == ARROW_DOWN;
    let forward_arrow = forward_arrow_of(rtl);
    let is_horizontal = key == forward_arrow;
    let is_arrow_to_end = along(orientation, is_vertical, is_horizontal);
    let is_press = is_press_key(key);
    is_arrow_to_end || is_press
}

pub fn is_cross_orientation_open_key(key: &str, orientation: ListOrientation, rtl: bool) -> bool {
    let forward_arrow = forward_arrow_of(rtl);
    let is_vertical = key == forward_arrow;
    let is_horizontal = key == ARROW_DOWN;
    along(orientation, is_vertical, is_horizontal)
}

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

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum OpeningHighlight {
    #[default]
    Auto,
    Always,
    Never,
}

impl OpeningHighlight {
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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ListOptions {
    pub orientation: ListOrientation,
    pub trigger_orientation: ListOrientation,
    pub parent_orientation: ListOrientation,
    pub loops: bool,
    pub allows_escape: bool,
    pub rtl: bool,
    pub nested: bool,
    pub virtual_focus: bool,
    pub opens_on_arrow_key_down: bool,
    pub typeable_trigger: bool,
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

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ListKey<'a> {
    pub key: &'a str,
    pub shift: bool,
    pub composing: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ListState<'a> {
    pub open: bool,
    pub active: Option<usize>,
    pub selected: Option<usize>,
    pub disabled: &'a [bool],
    pub on_popup: bool,
    pub focus_off_items: bool,
    pub from_outside_popup: bool,
    pub typeable_target: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ListClose {
    Navigation,
    FocusOut,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ListResponse {
    pub stops: bool,
    pub opens: bool,
    pub closes: Option<ListClose>,
    pub highlight: Option<Option<usize>>,
    pub refocuses: bool,
    pub focuses_popup: bool,
    pub wrapped: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FocusPlan {
    pub index: usize,
    pub now: bool,
    pub reveals: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ListFacts {
    pub open: bool,
    pub mounted: bool,
    pub was_open: bool,
    pub was_mounted: bool,
    pub active: Option<usize>,
    pub selected: Option<usize>,
    pub length: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct HighlightFollow {
    pub cancels_focus: bool,
    pub awaits_items: bool,
    pub focuses: Option<FocusPlan>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ListNavigator {
    index: isize,
    opening_key: Option<String>,
    pointer_modality: bool,
    focuses_now: bool,
    reveals: bool,
    opening: OpeningHighlight,
}

impl ListNavigator {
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

    pub fn highlighted(&self) -> Option<usize> {
        let is_none = self.index < 0;
        if is_none {
            return None;
        }
        let index = self.index as usize;
        Some(index)
    }

    pub fn is_pointer_modality(&self) -> bool {
        self.pointer_modality
    }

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

    pub fn trigger_focus(&mut self, options: &ListOptions, open: bool) -> Option<Option<usize>> {
        let has_real_focus = !options.virtual_focus;
        let clears = open && has_real_focus;
        if !clears {
            return None;
        }
        self.index = NO_ITEM;
        Some(None)
    }

    pub fn trigger_pointer(&mut self, options: &ListOptions, is_virtual_pointer: bool) {
        self.opening = options.opening_highlight;
        let is_auto = options.opening_highlight == OpeningHighlight::Auto;
        let highlights = is_auto && is_virtual_pointer;
        if highlights {
            self.opening = OpeningHighlight::Always;
        }
    }

    pub fn trigger_click(&mut self, options: &ListOptions, is_virtual_click: bool) {
        let is_auto = options.opening_highlight == OpeningHighlight::Auto;
        let follows_click = is_auto && is_virtual_click;
        if follows_click {
            let has_real_focus = !options.virtual_focus;
            self.opening = OpeningHighlight::of(has_real_focus);
        }
    }

    pub fn popup_pointer_move(&mut self) {
        self.pointer_modality = true;
    }

    pub fn item_focus(&mut self, index: usize, list: ListState) -> Option<Option<usize>> {
        self.focuses_now = true;
        self.take_item(index, list)
    }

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

    pub fn list_hidden(&mut self) {
        self.index = NO_ITEM;
    }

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
            self.focuses_now = false;
        }
        self.index = position_of(landing.index);
        response.highlight = Some(landing.index);
        response.wrapped = landing.wrapped;
        response
    }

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

    fn remember_opening_key(&mut self, options: &ListOptions, key: &str) {
        let is_parent_main = is_main_orientation_key(key, options.parent_orientation);
        let forgets = options.nested && is_parent_main;
        if forgets {
            self.opening_key = None;
            return;
        }
        self.opening_key = Some(key.to_string());
    }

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

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PointerLeave {
    pub open: bool,
    pub touch: bool,
    pub to_item: bool,
    pub highlights_on_hover: bool,
    pub resets: bool,
}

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

fn closes_nested_list(options: &ListOptions, key: &str) -> bool {
    if !options.nested {
        return false;
    }
    is_cross_orientation_close_key(key, options.orientation, options.rtl, false)
}

fn trigger_axis(options: &ListOptions, open: bool) -> ListOrientation {
    if open {
        return options.orientation;
    }
    options.trigger_orientation
}

fn navigation_key_of(nested: bool, is_parent_cross_open: bool, is_main: bool) -> bool {
    if nested {
        return is_parent_cross_open;
    }
    is_main
}

fn forwards_keys_to_list(options: &ListOptions, list: ListState) -> bool {
    let is_open_virtual_list = options.virtual_focus && list.open;
    let is_typed_in = !options.nested || list.typeable_target;
    is_open_virtual_list && is_typed_in
}

fn opens_at_first(options: &ListOptions, key: Option<&str>) -> bool {
    if options.nested {
        return true;
    }
    let Some(key) = key else {
        return true;
    };
    is_main_orientation_to_end_key(key, options.trigger_orientation, options.rtl)
}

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

fn is_press_key(key: &str) -> bool {
    let is_enter = key == ENTER;
    let is_space_or_none = key == SPACE || key == NO_KEY;
    is_enter || is_space_or_none
}

fn is_trigger_press(key: &str) -> bool {
    let is_enter = key == ENTER;
    let trimmed = key.trim();
    let is_blank = trimmed.is_empty();
    is_enter || is_blank
}
