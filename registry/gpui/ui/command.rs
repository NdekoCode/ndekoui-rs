use gpui::{Bounds, FocusHandle, KeyDownEvent, Pixels, Role, canvas};
use gpui_base::input::InputMode;
use ndekoui_gpui::command::{CommandState, Entry, GroupContext, NO_GROUP, Slot};
use ndekoui_gpui::control::{self, asked_by, focus, nothing, text_of};
use ndekoui_gpui::icons::SearchIcon;
use ndekoui_gpui::layer::bring_into_view;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::{TextSettings, focus_act, paint_text, use_text_field};

pub use ndekoui_gpui::command::CommandRoot;

use crate::components::lib::recipes::menu_separator;
use crate::components::ui::dialog::{Dialog, DialogContent, DialogDescription, DialogTitle};
use crate::components::ui::label::use_labelled;

const HEADING_HEIGHT: Pixels = px(28.0);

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
ndekoui_gpui::default_new!(CommandDialog);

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
