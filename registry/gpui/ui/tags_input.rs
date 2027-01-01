#![allow(dead_code, reason = "a project uses only some of the parts")]

use gpui::{Context, CursorStyle, Entity, KeyDownEvent, Role, Subscription};
use gpui_base::input::{Input, InputAccessibility, InputEvent, InputState};
use ndekoui_gpui::icons::{PlusIcon, XIcon};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::paint_text;
use ndekoui_gpui::theme::theme;

use crate::components::lib::recipes::control_recipe;
use crate::components::ui::label::{Label, use_labelled};
use crate::components::ui::live_region::LiveRegion;

const SHOWN_SUGGESTIONS: usize = 5;

fn field_box() -> Look {
    let edge = theme().foreground.opacity(0.3);
    let night_edge = theme().foreground.opacity(0.25);
    let halo = theme().ring.opacity(0.25);
    Look::new()
        .flex()
        .flex_wrap()
        .min_h_8()
        .cursor(CursorStyle::IBeam)
        .items_center()
        .gap_1()
        .p_1()
        .focus_within(move |look| look.border_color(edge).ring(px(3.0), halo))
        .dark(move |look| look.focus_within(move |look| look.border_color(night_edge)))
}

fn box_invalid() -> Look {
    let night_line = theme().destructive.opacity(0.4);
    Look::new()
        .border_color(theme().destructive.opacity(0.6))
        .ring_color(theme().destructive.opacity(0.2))
        .dark(move |look| look.ring_color(night_line))
}

fn tag_look() -> Look {
    Look::new()
        .flex()
        .h_6()
        .max_w_full()
        .items_center()
        .gap(px(2.0))
        .rounded(theme().radius_sm)
        .bg(theme().foreground.opacity(0.06))
        .pl_2()
        .pr(px(2.0))
        .text_size(px(13.0))
        .text_color(theme().foreground)
        .transition(Moves::MOVE | Moves::OPACITY, 150, Curve::OutStrong)
        .starting(|look| look.scale(0.95).opacity(0.0))
        .motion_reduce(|look| look.no_transition())
}

fn remove_look() -> Look {
    let wash = theme().foreground.opacity(0.1);
    let ink = theme().foreground;
    let halo = theme().ring.opacity(0.4);
    Look::new()
        .flex()
        .size_5()
        .flex_shrink_0()
        .cursor_pointer()
        .items_center()
        .justify_center()
        .rounded(theme().radius_sm)
        .text_color(theme().muted_foreground)
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(move |look| look.bg(wash).text_color(ink))
        .focus_visible(move |look| look.ring(px(2.0), halo))
}

fn suggestion_look() -> Look {
    let wash = theme().foreground.opacity(0.05);
    let ink = theme().foreground;
    let halo = theme().ring.opacity(0.25);
    Look::new()
        .flex()
        .h_6()
        .cursor_pointer()
        .items_center()
        .gap_1()
        .rounded(theme().radius_sm)
        .px(px(6.0))
        .text_size(px(12.0))
        .line_height(px(16.0))
        .text_color(theme().muted_foreground)
        .ring(theme().hairline, theme().border)
        .transition(Moves::COLORS | Moves::MOVE, 150, Curve::Default)
        .hover(move |look| look.bg(wash).text_color(ink))
        .focus_visible(move |look| look.ring(px(3.0), halo))
        .active(|look| look.scale(0.97))
}

fn small_text(color: Hsla) -> Look {
    Look::new()
        .text_size(px(12.0))
        .line_height(px(16.0))
        .text_color(color)
}

fn same_tag(left: &str, right: &str) -> bool {
    left.to_lowercase() == right.to_lowercase()
}

fn holds(tags: &[String], tag: &str) -> bool {
    tags.iter().any(|held| same_tag(held, tag))
}

fn problem_of(tags: &[String], tag: &str, max: Option<usize>) -> Option<String> {
    if holds(tags, tag) {
        return Some(format!("{tag} is already in the list."));
    }
    let limit = max?;
    if tags.len() < limit {
        return None;
    }
    Some(format!(
        "{limit} is the most you can add. Remove one first."
    ))
}

fn pieces_of(text: &str) -> (Vec<String>, String) {
    let mut pieces: Vec<String> = text.split(',').map(str::to_string).collect();
    let rest = pieces.pop().unwrap_or_default();
    (pieces, rest.trim_start().to_string())
}

fn offers_of(suggestions: &[String], tags: &[String], draft: &str) -> Vec<String> {
    let wanted = draft.trim().to_lowercase();
    let free = suggestions.iter().filter(|offer| !holds(tags, offer));
    let matching = free.filter(|offer| offer.to_lowercase().contains(&wanted));
    matching.take(SHOWN_SUGGESTIONS).cloned().collect()
}

fn state_of(is_invalid: bool, is_disabled: bool) -> Look {
    if is_disabled {
        return Look::new().opacity(0.5);
    }
    if is_invalid {
        return box_invalid();
    }
    Look::new()
}

type Validate = Callback<String, Option<String>>;

/// The list and the word being typed, as the keys, the clicks and the suggestions change them.
#[derive(Clone, Copy)]
struct TagList {
    draft: Signal<String>,
    problem: Signal<Option<String>>,
    announcement: Signal<String>,
    tags: CopyValue<Vec<String>>,
    max: CopyValue<Option<usize>>,
    validate: CopyValue<Option<Validate>>,
    on_value_change: CopyValue<Option<Callback<Vec<String>>>>,
}

impl TagList {
    fn change(&self, tags: Vec<String>) {
        self.tags.set(tags.clone());
        let on_value_change = self.on_value_change.get();
        if let Some(on_value_change) = on_value_change {
            on_value_change.call(tags);
        }
    }

    fn refusal_of(&self, tags: &[String], tag: &str) -> Option<String> {
        let own_problem = problem_of(tags, tag, self.max.get());
        if own_problem.is_some() {
            return own_problem;
        }
        let validate = self.validate.get()?;
        validate.call(tag.to_string())
    }

    fn add(&self, raw: &str) -> bool {
        let tag = raw.trim().to_string();
        if tag.is_empty() {
            return true;
        }
        let mut tags = self.tags.get();
        let refusal = self.refusal_of(&tags, &tag);
        if refusal.is_some() {
            self.problem.set(refusal);
            return false;
        }
        self.announcement.set(format!("{tag} added"));
        self.problem.set(None);
        tags.push(tag);
        self.change(tags);
        true
    }

    /// Adds the word and empties the field, unless the word is refused.
    fn take(&self, raw: &str) {
        let is_added = self.add(raw);
        if is_added {
            self.draft.set(String::new());
        }
    }

    fn remove(&self, index: usize) {
        let mut tags = self.tags.get();
        let is_known = index < tags.len();
        if !is_known {
            return;
        }
        let gone = tags.remove(index);
        self.announcement.set(format!("{gone} removed"));
        self.problem.set(None);
        self.change(tags);
    }

    fn remove_last(&self) {
        let count = self.tags.peek().len();
        if count > 0 {
            self.remove(count - 1);
        }
    }

    fn type_text(&self, text: &str) {
        self.problem.set(None);
        let (pieces, rest) = pieces_of(text);
        let mut kept = rest;
        for piece in pieces {
            let is_added = self.add(&piece);
            if !is_added {
                kept = piece;
            }
        }
        self.draft.set(kept);
    }
}

#[track_caller]
fn use_tag_list(window: &mut Window, cx: &mut App) -> TagList {
    TagList {
        draft: use_signal(window, cx, String::new),
        problem: use_signal(window, cx, || None),
        announcement: use_signal(window, cx, String::new),
        tags: use_hook(window, cx, || CopyValue::new(Vec::new())),
        max: use_hook(window, cx, || CopyValue::new(None)),
        validate: use_hook(window, cx, || CopyValue::new(None)),
        on_value_change: use_hook(window, cx, || CopyValue::new(None)),
    }
}

struct TagField {
    state: Entity<InputState>,
    _typing: Subscription,
}

impl TagField {
    fn new(
        list: TagList,
        placeholder: SharedString,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let state = cx.new(|cx| InputState::new(window, cx).placeholder(placeholder));
        let typing = cx.subscribe(
            &state,
            move |_, state, event: &InputEvent, cx| match event {
                InputEvent::Change => {
                    let text = state.read(cx).value();
                    list.type_text(&text);
                }
                InputEvent::PressEnter { .. } => {
                    let text = state.read(cx).value();
                    list.take(&text);
                }
                _ => {}
            },
        );
        Self {
            state,
            _typing: typing,
        }
    }
}

fn show_draft(state: &Entity<InputState>, draft: &str, window: &mut Window, cx: &mut App) {
    let shown = state.read(cx).value();
    let is_same = shown == draft;
    let is_composing = state.read(cx).is_composing();
    if is_same || is_composing {
        return;
    }
    let draft = draft.to_string();
    state.update(cx, |state, cx| state.set_value(draft, window, cx));
}

struct Tag {
    key: Key,
    label: SharedString,
    disabled: bool,
    on_remove: Option<Callback<()>>,
}

component!(Tag);

impl Tag {
    #[track_caller]
    fn new() -> Self {
        Self {
            key: Key::here(),
            label: SharedString::default(),
            disabled: false,
            on_remove: None,
        }
    }

    fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }

    fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    fn on_remove(mut self, on_remove: impl Fn(()) + 'static) -> Self {
        self.on_remove = Some(Callback::new(on_remove));
        self
    }
}

impl RenderOnce for Tag {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let name = self.label.clone();
        let on_remove = self.on_remove;
        let is_enabled = !self.disabled;
        let remove = div()
            .id("remove")
            .role(Role::Button)
            .aria_label(format!("Remove {}", self.label))
            .when(is_enabled, |button| {
                button.tab_index(0).on_click(move |_, _, _| {
                    if let Some(on_remove) = &on_remove {
                        on_remove.call(());
                    }
                })
            })
            .look(remove_look())
            .child(XIcon::new().look(Look::new().size_3()));
        div()
            .look(tag_look())
            .child(div().min_w_0().truncate().child(name))
            .child(remove)
    }
}

struct Suggestion {
    key: Key,
    label: SharedString,
    disabled: bool,
    on_pick: Option<Callback<()>>,
}

component!(Suggestion);

impl Suggestion {
    #[track_caller]
    fn new() -> Self {
        Self {
            key: Key::here(),
            label: SharedString::default(),
            disabled: false,
            on_pick: None,
        }
    }

    fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }

    fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    fn on_pick(mut self, on_pick: impl Fn(()) + 'static) -> Self {
        self.on_pick = Some(Callback::new(on_pick));
        self
    }
}

impl RenderOnce for Suggestion {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let on_pick = self.on_pick;
        let is_enabled = !self.disabled;
        div()
            .id("suggestion")
            .role(Role::Button)
            .when(is_enabled, |button| {
                button.tab_index(0).on_click(move |_, _, _| {
                    if let Some(on_pick) = &on_pick {
                        on_pick.call(());
                    }
                })
            })
            .look(suggestion_look())
            .child(PlusIcon::new().look(Look::new().size_3()))
            .child(self.label)
    }
}

pub struct TagsInput {
    key: Key,
    label: SharedString,
    value: Vec<String>,
    on_value_change: Option<Callback<Vec<String>>>,
    placeholder: SharedString,
    hint: Option<SharedString>,
    max: Option<usize>,
    suggestions: Vec<String>,
    validate: Option<Callback<String, Option<String>>>,
    disabled: bool,
    look: Look,
}

component!(TagsInput);
ndekoui_gpui::default_new!(TagsInput);

impl TagsInput {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            label: SharedString::default(),
            value: Vec::new(),
            on_value_change: None,
            placeholder: SharedString::default(),
            hint: None,
            max: None,
            suggestions: Vec::new(),
            validate: None,
            disabled: false,
            look: Look::new(),
        }
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }

    pub fn value(mut self, value: Vec<String>) -> Self {
        self.value = value;
        self
    }

    pub fn on_value_change(mut self, on_value_change: impl Fn(Vec<String>) + 'static) -> Self {
        self.on_value_change = Some(Callback::new(on_value_change));
        self
    }

    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    pub fn hint(mut self, hint: impl Into<SharedString>) -> Self {
        self.hint = Some(hint.into());
        self
    }

    pub fn max(mut self, max: impl Into<Option<usize>>) -> Self {
        self.max = max.into();
        self
    }

    pub fn suggestions(mut self, suggestions: Vec<String>) -> Self {
        self.suggestions = suggestions;
        self
    }

    pub fn validate(mut self, validate: impl Fn(String) -> Option<String> + 'static) -> Self {
        self.validate = Some(Callback::new(validate));
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

fn note_of(problem: Option<String>, hint: Option<SharedString>) -> Option<AnyElement> {
    if let Some(problem) = problem {
        let note = div()
            .id("problem")
            .role(Role::Alert)
            .look(small_text(theme().destructive_ink))
            .child(problem);
        return Some(note.into_any_element());
    }
    let hint = hint?;
    let note = div().look(small_text(theme().muted_foreground)).child(hint);
    Some(note.into_any_element())
}

impl RenderOnce for TagsInput {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let list = use_tag_list(window, cx);
        let is_disabled = self.disabled;
        let value = self.value;
        list.tags.set(value.clone());
        list.max.set(self.max);
        list.validate.set(self.validate);
        list.on_value_change.set(self.on_value_change);
        let placeholder = self.placeholder;
        let field = window.use_keyed_state("field", cx, |window, cx| {
            TagField::new(list, placeholder, window, cx)
        });
        let state = field.read(cx).state.clone();
        let draft = list.draft.get();
        show_draft(&state, &draft, window, cx);
        let problem = list.problem.get();
        let is_invalid = problem.is_some();
        let accessibility =
            InputAccessibility::new(Some(Role::TextInput)).with_label(Some(self.label.clone()));
        state.update(cx, |state, cx| {
            state.set_disabled(is_disabled, cx);
            state.set_accessibility(accessibility);
        });
        let focused_state = state.clone();
        let focus_field = move |window: &mut Window, cx: &mut App| {
            if is_disabled {
                return;
            }
            focused_state.update(cx, |state, cx| state.focus(window, cx));
        };
        let field_id = use_id(window, cx);
        use_labelled(window, cx, field_id.clone(), focus_field.clone());
        let label = Label::new().r#for(field_id).child(self.label);
        let tags = value.iter().enumerate().map(|(index, tag)| {
            Tag::new()
                .key(SharedString::from(tag.clone()))
                .label(tag.clone())
                .disabled(is_disabled)
                .on_remove(move |()| list.remove(index))
        });
        let input = div()
            .flex()
            .flex_1()
            .h_6()
            .min_w_24()
            .items_center()
            .px(px(6.0))
            .child(Input::new(&state));
        let look = cn([
            control_recipe(),
            field_box(),
            state_of(is_invalid, is_disabled),
        ]);
        paint_text(&state, &look, cx);
        let field = div()
            .id("box")
            .look(look)
            .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                let has_taken_focus = window.default_prevented();
                if has_taken_focus {
                    return;
                }
                window.prevent_default();
                focus_field(window, cx);
            })
            .on_key_down(move |event: &KeyDownEvent, _, _| {
                let is_backspace = event.keystroke.key == "backspace";
                let is_empty = list.draft.peek().is_empty();
                if is_backspace && is_empty {
                    list.remove_last();
                }
            })
            .children(tags)
            .child(input);
        let offers = offers_of(&self.suggestions, &value, &draft);
        let has_offers = !offers.is_empty();
        let buttons = offers.into_iter().map(|offer| {
            let picked = offer.clone();
            Suggestion::new()
                .key(SharedString::from(offer.clone()))
                .label(offer)
                .disabled(is_disabled)
                .on_pick(move |()| list.take(&picked))
        });
        let suggestions = div()
            .id("suggestions")
            .role(Role::Group)
            .aria_label("Suggestions")
            .flex()
            .flex_wrap()
            .gap_1()
            .children(buttons);
        let look = Look::new().flex().flex_col().w_full().gap(px(6.0));
        div()
            .look(cn([look, self.look]))
            .child(label)
            .child(field)
            .child(div().children(note_of(problem, self.hint)))
            .when(has_offers, |stack| stack.child(suggestions))
            .child(LiveRegion::new().message(list.announcement.get()))
    }
}
