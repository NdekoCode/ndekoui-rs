use std::collections::HashMap;

use gpui::{Bounds, FocusHandle, KeyDownEvent, Modifiers, Pixels, Role, ScrollHandle, canvas};
use gpui_base::input::InputMode;
use ndekoui_gpui::command::{command_score, stepped_index};
use ndekoui_gpui::control::{self, asked_by, focus, nothing, text_of};
use ndekoui_gpui::icons::SearchIcon;
use ndekoui_gpui::layer::bring_into_view;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::{TextSettings, focus_act, paint_text, use_text_field};

use crate::components::lib::recipes::menu_separator;
use crate::components::ui::dialog::{Dialog, DialogContent, DialogDescription, DialogTitle};
use crate::components::ui::label::use_labelled;

const HEADING_HEIGHT: Pixels = px(28.0);

/// The items written directly in the list, outside of a group.
const NO_GROUP: usize = 0;

/// Where an item is written: its group, and its turn among the children of the group.
#[derive(Clone, Copy, PartialEq)]
struct Slot {
    group: usize,
    turn: usize,
}

#[derive(Clone)]
struct Entry {
    value: String,
    keywords: Vec<String>,
    slot: Slot,
    disabled: bool,
    force_mount: bool,
    on_select: Option<Callback<String>>,
}

impl Entry {
    fn is_like(&self, other: &Self) -> bool {
        let is_same_place = self.slot == other.slot;
        let is_same_value = self.value == other.value;
        let is_same_state = self.disabled == other.disabled;
        is_same_place && is_same_value && is_same_state
    }

    fn score(&self, search: &str) -> f64 {
        if self.value.is_empty() {
            return 0.0;
        }
        command_score(&self.value, search, &self.keywords)
    }
}

#[derive(Clone, Copy)]
struct GroupContext {
    force_mount: bool,
    has_heading: bool,
}

#[derive(Clone, Copy)]
ndekoui_gpui::default_new!(CommandDialog);
enum Move {
    Item(isize),
    Group(isize),
    First,
    Last,
}

#[derive(Clone, Copy)]
struct CommandState {
    search: Signal<String>,
    /// The value of the item that Enter runs.
    value: Signal<String>,
    /// The items of this draw, which join it one after the other.
    entries: CopyValue<Vec<Entry>>,
    /// The items of the draw before, all of them.
    drawn: CopyValue<Vec<Entry>>,
    has_drawn: CopyValue<bool>,
    sorted_for: CopyValue<Option<String>>,
    next_group: CopyValue<usize>,
    on_value_change: CopyValue<Option<Callback<String>>>,
    label: CopyValue<Option<SharedString>>,
    input: CopyValue<Option<FocusHandle>>,
    scroll: CopyValue<ScrollHandle>,
    reveals: CopyValue<bool>,
    should_filter: bool,
    loops: bool,
    disable_pointer_selection: bool,
    vim_bindings: bool,
}

impl CommandState {
    fn filters(&self, search: &str) -> bool {
        self.should_filter && !search.is_empty()
    }

    fn shows(&self, entry: &Entry, search: &str) -> bool {
        let is_always_shown = entry.force_mount || !self.filters(search);
        is_always_shown || entry.score(search) > 0.0
    }

    fn is_empty(&self) -> bool {
        if !self.has_drawn.get() {
            return false;
        }
        let search = self.search.get();
        let drawn = self.drawn.peek();
        if !self.filters(&search) {
            return drawn.is_empty();
        }
        !drawn.iter().any(|entry| entry.score(&search) > 0.0)
    }

    fn shows_group(&self, group: usize, force_mount: bool) -> bool {
        let search = self.search.get();
        let is_always_shown = force_mount || !self.filters(&search);
        if is_always_shown {
            return true;
        }
        let drawn = self.drawn.peek();
        let mut inside = drawn.iter().filter(|entry| entry.slot.group == group);
        inside.any(|entry| entry.score(&search) > 0.0)
    }

    /// The items that the keys go through, in the order they are drawn.
    fn selectable(&self) -> Vec<Entry> {
        let search = self.search.peek().clone();
        let entries = self.entries.peek();
        let usable = entries
            .iter()
            .filter(|entry| !entry.disabled && self.shows(entry, &search));
        usable.cloned().collect()
    }

    fn select(&self, value: String, reveals: bool) {
        let is_same = *self.value.peek() == value;
        if is_same {
            return;
        }
        self.reveals.set(reveals);
        self.value.set(value.clone());
        let on_value_change = self.on_value_change.get();
        if let Some(on_value_change) = on_value_change {
            on_value_change.call(value);
        }
    }

    fn select_first(&self) {
        let selectable = self.selectable();
        let first = selectable.first();
        let value = first.map(|entry| entry.value.clone());
        self.select(value.unwrap_or_default(), true);
    }

    fn select_at(&self, selectable: &[Entry], index: Option<usize>) {
        let entry = index.and_then(|index| selectable.get(index));
        if let Some(entry) = entry {
            self.select(entry.value.clone(), true);
        }
    }

    fn selected_index(&self, selectable: &[Entry]) -> Option<usize> {
        let value = self.value.peek();
        selectable.iter().position(|entry| entry.value == *value)
    }

    fn move_selection(&self, step: Move) {
        let selectable = self.selectable();
        let count = selectable.len();
        match step {
            Move::First => self.select_at(&selectable, Some(0)),
            Move::Last => self.select_at(&selectable, count.checked_sub(1)),
            Move::Item(delta) => self.move_by(&selectable, delta),
            Move::Group(delta) => self.move_to_group(&selectable, delta),
        }
    }

    fn move_by(&self, selectable: &[Entry], delta: isize) {
        let current = self.selected_index(selectable);
        let target = stepped_index(selectable.len(), current, delta, self.loops);
        self.select_at(selectable, target);
    }

    fn move_to_group(&self, selectable: &[Entry], delta: isize) {
        let mut groups = Vec::new();
        for entry in selectable {
            let group = entry.slot.group;
            let is_known = group == NO_GROUP || groups.contains(&group);
            if !is_known {
                groups.push(group);
            }
        }
        let current = self.selected_index(selectable);
        let current_group = current.map(|index| selectable[index].slot.group);
        let place = groups
            .iter()
            .position(|group| Some(*group) == current_group);
        let next_place = place.and_then(|place| place.checked_add_signed(delta));
        let next_group = next_place.and_then(|place| groups.get(place));
        let Some(next_group) = next_group else {
            self.move_by(selectable, delta);
            return;
        };
        let first = selectable
            .iter()
            .position(|entry| entry.slot.group == *next_group);
        self.select_at(selectable, first);
    }

    fn run_selected(&self) {
        let selectable = self.selectable();
        let index = self.selected_index(&selectable);
        let Some(index) = index else {
            return;
        };
        self.run(&selectable[index]);
    }

    fn run(&self, entry: &Entry) {
        self.select(entry.value.clone(), false);
        if let Some(on_select) = &entry.on_select {
            on_select.call(entry.value.clone());
        }
    }

    /// Tells whether the key was one of the palette.
    fn key_down(&self, event: &KeyDownEvent) -> bool {
        let key = event.keystroke.key.as_str();
        if key == "enter" {
            self.run_selected();
            return true;
        }
        let step = move_of(key, event.keystroke.modifiers, self.vim_bindings);
        let Some(step) = step else {
            return false;
        };
        self.move_selection(step);
        true
    }

    fn has_new_entries(&self) -> bool {
        let entries = self.entries.peek();
        let drawn = self.drawn.peek();
        let is_same_count = entries.len() == drawn.len();
        let mut pairs = entries.iter().zip(drawn.iter());
        let is_same_list = is_same_count && pairs.all(|(new, old)| new.is_like(old));
        !is_same_list
    }

    /// Runs once all the items of a draw have joined it.
    fn end_draw(&self, window: &Window) {
        let is_new_list = self.has_new_entries();
        let is_first_draw = !self.has_drawn.get();
        self.has_drawn.set(true);
        if is_new_list || is_first_draw {
            // What the groups and the empty message show follows the items on the next frame.
            window.on_next_frame(|window, _| window.refresh());
        }
        let search = self.search.peek().clone();
        let has_new_search = *self.sorted_for.peek() != Some(search.clone());
        self.sorted_for.set(Some(search));
        let value = self.value.peek().clone();
        let entries = self.entries.peek().clone();
        let is_lost = !entries.iter().any(|entry| entry.value == value);
        if has_new_search || value.is_empty() || is_lost {
            self.select_first();
        }
    }

    /// The best matches come first in their group. The ones that do not match are not drawn.
    fn sorted(&self, group: usize, children: Vec<AnyElement>) -> Vec<Provide> {
        let slotted = children.into_iter().enumerate().map(|(turn, child)| {
            let slot = Slot { group, turn };
            (turn, provide(slot, child))
        });
        let mut slotted: Vec<(usize, Provide)> = slotted.collect();
        let search = self.search.get();
        if self.filters(&search) {
            let scores = self.scores_in(group, &search);
            slotted.sort_by(|(left, _), (right, _)| {
                let left = scores.get(left).copied().unwrap_or(f64::INFINITY);
                let right = scores.get(right).copied().unwrap_or(f64::INFINITY);
                right.total_cmp(&left)
            });
        }
        slotted.into_iter().map(|(_, child)| child).collect()
    }

    fn scores_in(&self, group: usize, search: &str) -> HashMap<usize, f64> {
        let drawn = self.drawn.peek();
        let mut scores = HashMap::new();
        for entry in drawn.iter().filter(|entry| entry.slot.group == group) {
            let score = entry.score(search);
            let best: &mut f64 = scores.entry(entry.slot.turn).or_insert(score);
            *best = best.max(score);
        }
        scores
    }
}

fn move_of(key: &str, modifiers: Modifiers, vim_bindings: bool) -> Option<Move> {
    let is_vim = vim_bindings && modifiers.control;
    let is_vim_down = is_vim && matches!(key, "n" | "j");
    let is_vim_up = is_vim && matches!(key, "p" | "k");
    if key == "down" || is_vim_down {
        return Some(vertical_move(modifiers, 1));
    }
    if key == "up" || is_vim_up {
        return Some(vertical_move(modifiers, -1));
    }
    match key {
        "home" => Some(Move::First),
        "end" => Some(Move::Last),
        _ => None,
    }
}

fn vertical_move(modifiers: Modifiers, delta: isize) -> Move {
    if modifiers.platform {
        if delta > 0 {
            return Move::Last;
        }
        return Move::First;
    }
    if modifiers.alt {
        return Move::Group(delta);
    }
    Move::Item(delta)
}

ndekoui_gpui::control! {
    /// The palette without a look of its own.
    CommandRoot as "command" {
        props {
            should_filter: bool = true,
            loops: bool = false,
            disable_pointer_selection: bool = false,
            vim_bindings: bool = true,
        }
        texts { label }
        events { on_value_change(String) }
    }
}

impl RenderOnce for CommandRoot {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = CommandState {
            search: use_signal(window, cx, String::new),
            value: use_signal(window, cx, String::new),
            entries: use_hook(window, cx, || CopyValue::new(Vec::new())),
            drawn: use_hook(window, cx, || CopyValue::new(Vec::new())),
            has_drawn: use_hook(window, cx, || CopyValue::new(false)),
            sorted_for: use_hook(window, cx, || CopyValue::new(None)),
            next_group: use_hook(window, cx, || CopyValue::new(NO_GROUP + 1)),
            on_value_change: use_hook(window, cx, || CopyValue::new(None)),
            label: use_hook(window, cx, || CopyValue::new(None)),
            input: use_hook(window, cx, || CopyValue::new(None)),
            scroll: use_hook(window, cx, || CopyValue::new(ScrollHandle::new())),
            reveals: use_hook(window, cx, || CopyValue::new(false)),
            should_filter: self.should_filter,
            loops: self.loops,
            disable_pointer_selection: self.disable_pointer_selection,
            vim_bindings: self.vim_bindings,
        };
        state.on_value_change.set(self.on_value_change);
        state.label.set(self.label);
        let last_entries = std::mem::take(&mut *state.entries.write());
        state.drawn.set(last_entries);
        let end = canvas(move |_, window, _| state.end_draw(window), |_, (), _, _| {});
        let root = self
            .attributes
            .draw(self.look)
            .on_key_down(move |event, window, cx| {
                let is_taken = window.default_prevented();
                if is_taken {
                    return;
                }
                let is_handled = state.key_down(event);
                if is_handled {
                    cx.stop_propagation();
                }
            })
            .children(self.children)
            .child(end.absolute().size_0());
        provide(state, root)
    }
}

fn command() -> Look {
    let theme = theme();
    Look::new()
        .relative()
        .flex()
        .size_full()
        .flex_col()
        .overflow_hidden()
        .rounded(theme.radius_xl)
        .bg(theme.popover)
        .text_color(theme.popover_foreground)
}

ndekoui_gpui::control! {
    Command as "command" {
        texts { label }
    }
}

impl RenderOnce for Command {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let root = CommandRoot::new()
            .attributes(self.attributes)
            .look(cn([command(), self.look]))
            .children(self.children);
        match self.label {
            Some(label) => root.label(label),
            None => root,
        }
    }
}

pub struct CommandDialog {
    key: Key,
    look: Look,
    children: Vec<AnyElement>,
    open: Option<bool>,
    title: Option<SharedString>,
    description: Option<SharedString>,
    on_open_change: Option<Callback<bool>>,
}

component!(CommandDialog);

#[allow(dead_code)]
impl CommandDialog {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            look: Look::new(),
            children: Vec::new(),
            open: None,
            title: None,
            description: None,
            on_open_change: None,
        }
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }

    pub fn open(mut self, open: bool) -> Self {
        self.open = Some(open);
        self
    }

    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = Some(title.into());
        self
    }

    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    pub fn on_open_change(mut self, on_open_change: impl Fn(bool) + 'static) -> Self {
        self.on_open_change = Some(Callback::new(on_open_change));
        self
    }
}

impl ParentElement for CommandDialog {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for CommandDialog {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let default_title = SharedString::from("Command palette");
        let default_description = SharedString::from("Search for a command to run.");
        let title = self.title.unwrap_or(default_title);
        let description = self.description.unwrap_or(default_description);
        let hidden = Look::new().sr_only();
        let content_look = Look::new().max_w(rems(32.0)).overflow_hidden().p_0();
        let command_look = Look::new()
            .rounded_none()
            .bg(transparent_black())
            .descendants("slot=command-input-wrapper", |look| look.h_12());
        let content = DialogContent::new()
            .show_close_button(false)
            .instant(true)
            .animate_size(false)
            .content_look(Look::new().gap_0())
            .look(cn([content_look, self.look]))
            .child(DialogTitle::new().look(hidden.clone()).child(title))
            .child(DialogDescription::new().look(hidden).child(description))
            .child(Command::new().look(command_look).children(self.children));
        let dialog = Dialog::new()
            .when_some(self.open, Dialog::open)
            .child(content);
        match self.on_open_change {
            Some(on_open_change) => {
                dialog.on_open_change(move |is_open| on_open_change.call(is_open))
            }
            None => dialog,
        }
    }
}

fn input_wrapper() -> Look {
    let theme = theme();
    Look::new()
        .flex()
        .h_10()
        .flex_shrink_0()
        .items_center()
        .gap_2()
        .border_color(theme.border)
        .hairline_b()
        .px_3()
}

fn input_text() -> Look {
    let theme = theme();
    Look::new()
        .flex()
        .h_full()
        .w_full()
        .min_w_0()
        .cursor_text()
        .items_center()
        .text_size(px(13.0))
        .placeholder(move |look| look.text_color(theme.muted_foreground.opacity(0.75)))
        .disabled(|look| look.cursor_not_allowed().opacity(0.5))
}

ndekoui_gpui::control! {
    CommandInput as "command-input" {
        props { disabled: bool = false }
        texts { value, placeholder }
        events {
            on_value_change(String),
            on_key_down(KeyDownEvent),
            on_mounted(FocusHandle),
        }
    }
}

impl RenderOnce for CommandInput {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = use_context::<CommandState>(window, cx);
        let given = self.value.map(String::from);
        let is_given = given.is_some();
        if let Some(given) = given {
            let is_same = *state.search.peek() == given;
            if !is_same {
                state.search.set(given);
            }
        }
        let on_value_change = self.on_value_change;
        let type_text = move |text: String| {
            if !is_given {
                state.search.set(text.clone());
            }
            if let Some(on_value_change) = &on_value_change {
                on_value_change.call(text);
            }
        };
        let on_key_down = self.on_key_down;
        let press_key = move |event: KeyDownEvent| {
            if let Some(on_key_down) = &on_key_down {
                let asked = asked_by(|| on_key_down.call(event.clone()));
                if asked.prevents_default {
                    control::prevent_default();
                    return;
                }
            }
            let is_handled = state.key_down(&event);
            if is_handled {
                control::prevent_default();
            }
        };
        let name = self.attributes.name();
        let label = self.attributes.label().or_else(|| state.label.get());
        let settings = TextSettings {
            value: Some(SharedString::from(state.search.get())),
            placeholder: self.placeholder.unwrap_or_default(),
            label,
            name: name.clone(),
            role: Some(Role::EditableComboBox),
            is_disabled: self.disabled,
            is_outside_field: true,
            on_value_change: Some(Callback::new(type_text)),
            on_key_down: Some(Callback::new(press_key)),
            on_mounted: self.on_mounted,
            ..TextSettings::default()
        };
        let text = use_text_field::<InputMode>(window, cx, settings);
        let input = text.focus.clone();
        state.input.set(Some(input.clone()));
        if let Some(name) = name {
            let take_focus = focus_act(&input);
            use_labelled(window, cx, name, move |window, cx| take_focus(window, cx));
        }
        let look = cn([input_text(), self.look]);
        paint_text(&text.state, &look, cx);
        let is_disabled = self.disabled;
        let editor = div().flex_1().min_w_0().child(text.state);
        let field = self
            .attributes
            .silent()
            .draw(look)
            .data("disabled", is_disabled)
            .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                let is_taken = window.default_prevented();
                if is_taken || is_disabled {
                    return;
                }
                window.prevent_default();
                input.focus(window, cx);
            })
            .child(editor);
        let icon_look = Look::new()
            .size_4()
            .flex_shrink_0()
            .text_color(theme().muted_foreground);
        div()
            .look(input_wrapper())
            .data("slot=command-input-wrapper", true)
            .child(SearchIcon::new().look(icon_look))
            .child(field)
    }
}

fn command_list() -> Look {
    Look::new()
        .flex()
        .max_h_80()
        .min_h_0()
        .flex_1()
        .flex_col()
        .overflow_y_scroll()
        .p_1()
}

ndekoui_gpui::control! { CommandList as "command-list" {} }

impl RenderOnce for CommandList {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = use_context::<CommandState>(window, cx);
        self.attributes.set_default_role(Role::ListBox);
        let label = SharedString::from("Suggestions");
        self.attributes.set_default_label(Some(label));
        self.attributes
            .draw(cn([command_list(), self.look]))
            .track_scroll(&state.scroll.get())
            .on_mouse_down(MouseButton::Left, move |_, window, _| {
                let is_taken = window.default_prevented();
                let input = state.input.get();
                let Some(input) = input.filter(|_| !is_taken) else {
                    return;
                };
                window.prevent_default();
                focus(&input);
            })
            .children(state.sorted(NO_GROUP, self.children))
    }
}

ndekoui_gpui::control! { CommandEmpty as "command-empty" {} }

impl RenderOnce for CommandEmpty {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = use_context::<CommandState>(window, cx);
        if !state.is_empty() {
            return nothing();
        }
        let message = Look::new()
            .py_6()
            .text_center()
            .text_size(px(13.0))
            .text_color(theme().muted_foreground);
        let look = cn([message, self.look]);
        let message = self.attributes.draw(look).children(self.children);
        message.into_any_element()
    }
}

fn group_heading() -> Look {
    Look::new()
        .px_2()
        .py_1p5()
        .text_size(rems(0.75))
        .line_height(relative(4.0 / 3.0))
        .font_weight(FontWeight::MEDIUM)
        .text_color(theme().muted_foreground)
}

ndekoui_gpui::control! {
    CommandGroup as "command-group" {
        props { force_mount: bool = false }
        texts { heading }
    }
}

impl RenderOnce for CommandGroup {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = use_context::<CommandState>(window, cx);
        let group = use_hook(window, cx, || {
            let group = state.next_group.get();
            state.next_group.set(group + 1);
            group
        });
        let context = GroupContext {
            force_mount: self.force_mount,
            has_heading: self.heading.is_some(),
        };
        let is_shown = state.shows_group(group, self.force_mount);
        let items = state.sorted(group, self.children);
        if !is_shown {
            // The items stay known, for the next search.
            let hidden = div().look(Look::new().hidden()).children(items);
            return provide(context, hidden);
        }
        self.attributes.set_default_role(Role::Group);
        self.attributes.set_default_label(self.heading.clone());
        let column = Look::new()
            .flex()
            .flex_shrink_0()
            .flex_col()
            .overflow_hidden()
            .text_color(theme().foreground);
        let heading = self.heading.map(|heading| {
            div()
                .look(group_heading())
                .data("cmdk-group-heading", true)
                .child(heading)
        });
        let drawn = self
            .attributes
            .draw(cn([column, self.look]))
            .children(heading)
            .children(items);
        provide(context, drawn)
    }
}

ndekoui_gpui::control! {
    CommandSeparator as "command-separator" {
        props { always_render: bool = false }
    }
}

impl RenderOnce for CommandSeparator {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = use_context::<CommandState>(window, cx);
        let has_search = !state.search.get().is_empty();
        let is_hidden = has_search && !self.always_render;
        if is_hidden {
            return nothing();
        }
        let look = cn([menu_separator().flex_shrink_0(), self.look]);
        self.attributes.draw(look).into_any_element()
    }
}

fn command_item() -> Look {
    let theme = theme();
    Look::new()
        .relative()
        .flex()
        .h_8()
        .flex_shrink_0()
        .cursor_default()
        .select_none()
        .items_center()
        .gap_2p5()
        .rounded(theme.radius_md)
        .px_2()
        .text_size(px(13.0))
        .when_data("selected", move |look| {
            look.bg(theme.foreground.opacity(0.05))
        })
        .when_data("disabled", |look| look.opacity(0.5))
        .svg_look(|look| look.flex_shrink_0())
        .svg_default(move |look| look.size_4().text_color(theme.muted_foreground))
}

ndekoui_gpui::control! {
    CommandItem as "command-item" {
        props {
            keywords: Vec<String> = Vec::new(),
            disabled: bool = false,
            force_mount: bool = false,
        }
        texts { value }
        events { on_select(String) }
    }
}

/// Goes in the selected item, to bring it into view when the keys reach it.
fn item_probe(state: CommandState, is_under_heading: bool) -> impl IntoElement {
    canvas(
        move |bounds: Bounds<Pixels>, window, _| {
            if !state.reveals.get() {
                return;
            }
            state.reveals.set(false);
            let mut wanted = bounds;
            if is_under_heading {
                wanted.origin.y -= HEADING_HEIGHT;
                wanted.size.height += HEADING_HEIGHT;
            }
            bring_into_view(&state.scroll.get(), wanted, window);
        },
        |_, (), _, _| {},
    )
    .absolute()
    .inset(px(0.0))
}

impl RenderOnce for CommandItem {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = use_context::<CommandState>(window, cx);
        let group = try_use_context::<GroupContext>(window, cx);
        let slot = use_context::<Slot>(window, cx);
        let text = text_of(&mut self.children);
        let value = self.value.or_else(|| text.clone()).unwrap_or_default();
        let is_forced = group.is_some_and(|group| group.force_mount);
        let has_heading = group.is_some_and(|group| group.has_heading);
        let keywords = self.keywords.iter();
        let entry = Entry {
            value: value.trim().to_string(),
            keywords: keywords.map(|word| word.trim().to_string()).collect(),
            slot,
            disabled: self.disabled,
            force_mount: self.force_mount || is_forced,
            on_select: self.on_select,
        };
        let last = state.entries.peek().last().map(|entry| entry.slot.group);
        let is_under_heading = has_heading && last != Some(slot.group);
        state.entries.write().push(entry.clone());
        let is_hidden = !state.shows(&entry, &state.search.get());
        if is_hidden {
            return nothing();
        }
        let selected = state.value.get();
        let is_selected = !selected.is_empty() && selected == entry.value;
        self.attributes.set_default_role(Role::ListBoxOption);
        let spoken = text.unwrap_or_else(|| SharedString::from(entry.value.clone()));
        self.attributes.set_default_label(Some(spoken));
        let is_enabled = !entry.disabled;
        let follows_pointer = is_enabled && !state.disable_pointer_selection;
        let pointed = entry.value.clone();
        self.attributes
            .draw(cn([command_item(), self.look]))
            .aria_selected(is_selected)
            .data("selected", is_selected)
            .data("disabled", entry.disabled)
            .children(self.children)
            .when(is_selected, |item| {
                item.aria_active_descendant()
                    .child(item_probe(state, is_under_heading))
            })
            .when(follows_pointer, |item| {
                item.on_mouse_move(move |_, _, _| state.select(pointed.clone(), false))
            })
            .when(is_enabled, |item| {
                item.on_click(move |_, _, _| state.run(&entry))
            })
            .into_any_element()
    }
}

fn command_shortcut() -> Look {
    Look::new()
        .keycap_3d()
        .ml_auto()
        .flex()
        .h_5()
        .min_w_5()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .rounded(px(5.0))
        .px_1()
        .font_family(FONT)
        .text_size(px(11.0))
        .font_weight(FontWeight::MEDIUM)
        .text_color(theme().muted_foreground)
}

ndekoui_gpui::control! { CommandShortcut as "command-shortcut" {} }

impl RenderOnce for CommandShortcut {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let look = cn([command_shortcut(), self.look]);
        self.attributes.draw(look).children(self.children)
    }
}
