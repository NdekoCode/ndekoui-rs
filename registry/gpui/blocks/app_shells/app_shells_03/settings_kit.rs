use gpui::{ClickEvent, FocusHandle, KeyDownEvent, Role};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::drawing::{RenderRoots, Roots, roots};
use ndekoui_gpui::effect::{on_cleanup, start_timeout, use_cleanup_effect};
use ndekoui_gpui::html::WebKey;
use ndekoui_gpui::icons::CheckIcon;
use ndekoui_gpui::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_row_presence, use_swap,
};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;
use ndekoui_gpui::{control, html};

use crate::components::lib::recipes::ControlSize;
use crate::components::ui::alert_dialog::{
    AlertDialog, AlertDialogAction, AlertDialogCancel, AlertDialogContent, AlertDialogDescription,
    AlertDialogFooter, AlertDialogHeader, AlertDialogTitle,
};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::input::Input;
use crate::components::ui::radio_group::{RadioGroup, RadioGroupItem};
use crate::components::ui::select::{
    ItemLabel, Select, SelectContent, SelectItem, SelectTrigger, SelectValue,
};
use crate::components::ui::switch::Switch;

pub fn settings_surface_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .children_look(|look| {
            look.not_last(|look| look.border_b(theme().hairline).border_color(theme().border))
        })
        .overflow_hidden()
        .rounded(theme().radius_xl)
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
}

fn row_look() -> Look {
    Look::new()
        .flex()
        .min_h(rems(3.5))
        .flex_col()
        .gap_3()
        .px_4()
        .py_3()
        .sm(|look| look.flex_row().items_center().justify_between().gap_6())
}

fn choice_look() -> Look {
    Look::new()
        .flex()
        .cursor_pointer()
        .items_start()
        .gap_3()
        .px_4()
        .py_3()
        .transition(Moves::COLORS, 150, Curve::Default)
}

fn picked_choice_look() -> Look {
    Look::new().bg(theme().primary.opacity(0.06))
}

fn consequences_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.03))
        .children_look(|look| {
            look.not_last(|look| look.border_b(theme().hairline).border_color(theme().border))
        })
        .flex()
        .flex_col()
        .rounded(theme().radius_lg)
}

const SAVED_NOTICE_MS: u64 = 1600;

const SWAP_TRANSITION: Transition = Transition::tween(0.15, CubicBezier::new(0.2, 0.0, 0.0, 1.0));

const SWAP_HIDDEN: Target = Target {
    opacity: Some(0.0),
    scale: Some(0.6),
    blur: Some(2.0),
    ..Target::NONE
};

const SWAP_VARIANTS: PresenceMotion = PresenceMotion {
    initial: SWAP_HIDDEN,
    animate: Target {
        opacity: Some(1.0),
        scale: Some(1.0),
        blur: Some(0.0),
        ..Target::NONE
    },
    exit: SWAP_HIDDEN,
    transition: SWAP_TRANSITION,
    delay: 0.0,
    exit_transition: SWAP_TRANSITION,
    exit_delay: 0.0,
};

const VIEW_VARIANTS: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        y: Some(4.0),
        ..Target::NONE
    },
    animate: Target {
        opacity: Some(1.0),
        y: Some(0.0),
        ..Target::NONE
    },
    exit: Target {
        opacity: Some(0.0),
        y: Some(-4.0),
        ..Target::NONE
    },
    transition: SWAP_TRANSITION,
    delay: 0.0,
    exit_transition: SWAP_TRANSITION,
    exit_delay: 0.0,
};

const FADE_HIDDEN: Target = Target {
    opacity: Some(0.0),
    ..Target::NONE
};

const FADE_VARIANTS: PresenceMotion = PresenceMotion {
    initial: FADE_HIDDEN,
    animate: Target {
        opacity: Some(1.0),
        ..Target::NONE
    },
    exit: FADE_HIDDEN,
    transition: SWAP_TRANSITION,
    delay: 0.0,
    exit_transition: SWAP_TRANSITION,
    exit_delay: 0.0,
};

#[derive(Clone, Copy, PartialEq)]
pub struct SelectOption {
    pub value: &'static str,
    pub label: &'static str,
}

#[derive(Clone, Copy, PartialEq)]
pub struct ChoiceOption {
    pub value: &'static str,
    pub label: &'static str,
    pub line: &'static str,
}

fn swap_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    SWAP_VARIANTS
}

fn view_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    VIEW_VARIANTS
}

pub struct SettingsPage {
    key: Key,
    title: &'static str,
    line: String,
    children: Vec<AnyElement>,
}

component!(SettingsPage);
ndekoui_gpui::default_new!(SettingsPage);

#[allow(dead_code)]
impl SettingsPage {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            title: "",
            line: String::new(),
            children: Vec::new(),
        }
    }

    pub fn title(mut self, title: &'static str) -> Self {
        self.title = title;
        self
    }

    pub fn line(mut self, line: impl Into<String>) -> Self {
        self.line = line.into();
        self
    }
}

impl ParentElement for SettingsPage {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for SettingsPage {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            title,
            line,
            children,
            ..
        } = self;

        div()
            .look(Look::new().min_h_0().flex_1().overflow_y_scroll())
            .child(
                div()
                    .look(
                        Look::new()
                            .mx_auto()
                            .flex()
                            .w_full()
                            .max_w(rems(42.0))
                            .flex_col()
                            .gap_8()
                            .px_4()
                            .py_8()
                            .md(|look| look.py_10()),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().gap_1())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_2xl()
                                            .line_height(rems(2.0))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .balance(),
                                    )
                                    .child(title),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_size(px(13.0)),
                                    )
                                    .child(line),
                            ),
                    )
                    .children(children),
            )
    }
}

pub struct SettingsSection {
    key: Key,
    title: String,
    line: Option<String>,
    children: Vec<AnyElement>,
}

component!(SettingsSection);
ndekoui_gpui::default_new!(SettingsSection);

#[allow(dead_code)]
impl SettingsSection {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            title: String::new(),
            line: None,
            children: Vec::new(),
        }
    }

    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = title.into();
        self
    }

    pub fn line(mut self, line: impl Into<String>) -> Self {
        self.line = Some(line.into());
        self
    }
}

impl ParentElement for SettingsSection {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for SettingsSection {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            title,
            line,
            children,
            ..
        } = self;

        div()
            .look(Look::new().flex().flex_col().gap_3())
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_0p5())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_sm()
                                    .line_height(rems(1.25))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(title),
                    )
                    .when_some(line, |parent, text| {
                        parent.child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .text_xs()
                                        .line_height(rems(1.0)),
                                )
                                .child(text),
                        )
                    }),
            )
            .child(div().look(settings_surface_look()).children(children))
    }
}

#[allow(dead_code)]
struct SettingsRow {
    key: Key,
    label: &'static str,
    line: &'static str,
    label_id: Option<String>,
    line_id: Option<String>,
    children: Vec<AnyElement>,
}

component!(SettingsRow);

#[allow(dead_code)]
impl SettingsRow {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            label: "",
            line: "",
            label_id: None,
            line_id: None,
            children: Vec::new(),
        }
    }

    pub fn label(mut self, label: &'static str) -> Self {
        self.label = label;
        self
    }

    pub fn line(mut self, line: &'static str) -> Self {
        self.line = line;
        self
    }

    pub fn label_id(mut self, label_id: impl Into<String>) -> Self {
        self.label_id = Some(label_id.into());
        self
    }

    pub fn line_id(mut self, line_id: impl Into<String>) -> Self {
        self.line_id = Some(line_id.into());
        self
    }
}

impl ParentElement for SettingsRow {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for SettingsRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            label,
            line,
            children,
            ..
        } = self;

        div()
            .look(row_look())
            .child(
                div()
                    .look(Look::new().flex().min_w_0().flex_col().gap_0p5())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(label),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(line),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_shrink_0().items_center().gap_2())
                    .children(children),
            )
    }
}

fn flag_key_of(flag: &bool) -> bool {
    *flag
}

fn edit_text_of(is_saved: bool) -> &'static str {
    if is_saved {
        return "Saved";
    }
    "Edit"
}

pub fn focus_mounted(event: FocusHandle) {
    spawn(async move {
        control::focus(&event);
    });
}

fn stop_editing(error: Signal<Option<&'static str>>, is_editing: Signal<bool>) {
    error.set(None);
    is_editing.set(false);
}

fn change_draft(draft: Signal<String>, error: Signal<Option<&'static str>>, next: String) {
    draft.set(next);
    error.set(None);
}

fn cancel_on_escape(
    event: KeyDownEvent,
    error: Signal<Option<&'static str>>,
    is_editing: Signal<bool>,
) {
    if html::key_of(&event) != WebKey::Escape {
        return;
    }
    prevent_default();
    stop_editing(error, is_editing);
}

fn save_draft(
    draft: Signal<String>,
    error: Signal<Option<&'static str>>,
    is_editing: Signal<bool>,
    is_saved: Signal<bool>,
    validate: Callback<String, Option<&'static str>>,
    on_save: EventHandler<String>,
) {
    let trimmed = draft.peek().trim().to_string();
    let problem = validate.call(trimmed.clone());
    if let Some(problem) = problem {
        error.set(Some(problem));
        return;
    }
    on_save.call(trimmed);
    is_editing.set(false);
    is_saved.set(true);
}

struct EditLabelRow {
    key: Key,
    is_saved: bool,
    presence: PresenceRow,
    motion: PresenceMotion,
}

component!(EditLabelRow);

impl EditLabelRow {
    #[track_caller]
    pub fn new(presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            is_saved: false,
            presence,
            motion,
        }
    }

    pub fn is_saved(mut self, is_saved: bool) -> Self {
        self.is_saved = is_saved;
        self
    }
}

impl RenderOnce for EditLabelRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            is_saved,
            presence,
            motion,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        let text = edit_text_of(is_saved);
        div()
            .look(cn([
                Look::new().flex().items_center().gap_1p5(),
                presence.look(),
            ]))
            .when(is_saved, |parent| {
                parent.child(
                    CheckIcon::new().look(
                        Look::new()
                            .text_color(theme().success_foreground)
                            .size_3p5(),
                    ),
                )
            })
            .child(text)
            .carried(presence)
    }
}

struct EditLabel {
    key: Key,
    is_saved: bool,
}

roots!(EditLabel);

impl EditLabel {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            is_saved: false,
        }
    }

    pub fn is_saved(mut self, is_saved: bool) -> Self {
        self.is_saved = is_saved;
        self
    }
}

impl RenderRoots for EditLabel {
    fn render_roots(self, window: &mut Window, cx: &mut App) -> Roots {
        let Self { is_saved, .. } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let motion = swap_variants_of(should_reduce_motion());
        let labels = use_swap(window, cx, &is_saved, flag_key_of);
        let rows = labels.rows();
        Roots::new().children(rows.into_iter().map(|row| {
            EditLabelRow::new(row.presence, motion)
                .key(row.key.to_string())
                .is_saved(row.item)
        }))
    }
}

struct InlineView {
    key: Key,
    presence: PresenceRow,
    motion: PresenceMotion,
    children: Vec<AnyElement>,
}

component!(InlineView);

impl InlineView {
    #[track_caller]
    pub fn new(presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            presence,
            motion,
            children: Vec::new(),
        }
    }
}

impl ParentElement for InlineView {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for InlineView {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            presence,
            motion,
            children,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        div()
            .look(cn([
                Look::new()
                    .flex()
                    .min_w_0()
                    .flex_col()
                    .gap_1p5()
                    .sm(|look| look.items_end()),
                presence.look(),
            ]))
            .children(children)
            .carried(presence)
    }
}

pub struct InlineTextRow {
    key: Key,
    label: &'static str,
    line: &'static str,
    value: String,
    input_type: &'static str,
    validate: Callback<String, Option<&'static str>>,
    on_save: EventHandler<String>,
}

component!(InlineTextRow);

#[allow(dead_code)]
impl InlineTextRow {
    #[track_caller]
    pub fn new(validate: impl Fn(String) -> Option<&'static str> + 'static) -> Self {
        Self {
            key: Key::here(),
            label: "",
            line: "",
            value: String::new(),
            input_type: "text",
            validate: Callback::new(validate),
            on_save: Callback::new(|_| {}),
        }
    }

    pub fn label(mut self, label: &'static str) -> Self {
        self.label = label;
        self
    }

    pub fn line(mut self, line: &'static str) -> Self {
        self.line = line;
        self
    }

    pub fn value(mut self, value: impl Into<String>) -> Self {
        self.value = value.into();
        self
    }

    pub fn input_type(mut self, input_type: &'static str) -> Self {
        self.input_type = input_type;
        self
    }

    pub fn on_save(mut self, on_save: impl Fn(String) + 'static) -> Self {
        self.on_save = Callback::new(on_save);
        self
    }
}

impl RenderOnce for InlineTextRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            label,
            line,
            value,
            input_type,
            validate,
            on_save,
            ..
        } = self;

        let is_editing = use_signal(window, cx, || false);
        let draft = use_signal(window, cx, || value.clone());
        let error = use_signal(window, cx, || None::<&'static str>);
        let is_saved = use_signal(window, cx, || false);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let motion = view_variants_of(should_reduce_motion());
        let current_error = error();
        let has_error = current_error.is_some();
        let error_text = current_error.unwrap_or_default();
        let current_editing = is_editing();
        let views = use_swap(window, cx, &current_editing, flag_key_of);
        let rows = views.rows();
        let lower_label = label.to_lowercase();
        let edit_label = format!("Edit {lower_label}");
        use_cleanup_effect(window, cx, {
            let is_saved = is_saved.clone();
            move || {
                if !is_saved() {
                    return;
                }
                let timer = start_timeout(
                    {
                        let is_saved = is_saved.clone();
                        move || is_saved.set(false)
                    },
                    SAVED_NOTICE_MS,
                );
                on_cleanup(move || timer.clear());
            }
        });
        let saved_value = value.clone();
        let start_editing = {
            let draft = draft.clone();
            let error = error.clone();
            let is_editing = is_editing.clone();
            let is_saved = is_saved.clone();
            move |_: ClickEvent| {
                let shown = saved_value.clone();
                draft.set(shown);
                error.set(None);
                is_saved.set(false);
                is_editing.set(true);
            }
        };
        div()
            .look(row_look())
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .min_w_0()
                            .flex_shrink_0()
                            .flex_col()
                            .gap_0p5(),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(label),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(line),
                    ),
            )
            .children(rows.into_iter().map(|row| {
                InlineView::new(row.presence, motion)
                    .key(row.key.to_string())
                    .map(|parent| {
                        if row.item {
                            return parent
                                .child(control::form(
                                    {
                                        let draft = draft.clone();
                                        let error = error.clone();
                                        let is_editing = is_editing.clone();
                                        let is_saved = is_saved.clone();
                                        let on_save = on_save.clone();
                                        let validate = validate.clone();
                                        move |_: FormEvent| {
                                            prevent_default();
                                            save_draft(
                                                draft,
                                                error,
                                                is_editing,
                                                is_saved,
                                                validate.clone(),
                                                on_save.clone(),
                                            );
                                        }
                                    },
                                    div()
                                        .look(Look::new().flex().items_center().gap_2())
                                        .child(
                                            Input::new()
                                                .look(Look::new().w_full().sm(|look| look.w_56()))
                                                .r#type(input_type)
                                                .size(ControlSize::Sm)
                                                .value(draft())
                                                .aria_label(label)
                                                .aria_invalid(has_error)
                                                .on_value_change({
                                                    let draft = draft.clone();
                                                    let error = error.clone();
                                                    move |next: String| {
                                                        change_draft(draft, error, next)
                                                    }
                                                })
                                                .on_key_down({
                                                    let error = error.clone();
                                                    let is_editing = is_editing.clone();
                                                    move |event: KeyDownEvent| {
                                                        cancel_on_escape(event, error, is_editing)
                                                    }
                                                })
                                                .on_mounted(focus_mounted),
                                        )
                                        .child(
                                            Button::new()
                                                .r#type("button")
                                                .variant(ButtonVariant::Ghost)
                                                .size(ButtonSize::Sm)
                                                .on_click({
                                                    let error = error.clone();
                                                    let is_editing = is_editing.clone();
                                                    move |_| stop_editing(error, is_editing)
                                                })
                                                .child("Cancel"),
                                        )
                                        .child(
                                            Button::new()
                                                .r#type("submit")
                                                .size(ButtonSize::Sm)
                                                .child("Save"),
                                        ),
                                ))
                                .when(has_error, |parent| {
                                    parent.child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().destructive_ink)
                                                    .text_xs()
                                                    .line_height(rems(1.0)),
                                            )
                                            .child(error_text),
                                    )
                                });
                        }
                        parent.child(
                            div()
                                .look(Look::new().flex().min_w_0().items_center().gap_2())
                                .child(
                                    div()
                                        .look(Look::new().min_w_0().truncate().text_size(px(13.0)))
                                        .child(value.clone()),
                                )
                                .child(
                                    Button::new()
                                        .look(Look::new().text_color(theme().muted_foreground))
                                        .variant(ButtonVariant::Ghost)
                                        .size(ButtonSize::Sm)
                                        .aria_label(edit_label.clone())
                                        .on_click(start_editing.clone())
                                        .children(
                                            EditLabel::new().is_saved(is_saved()).roots(window, cx),
                                        ),
                                ),
                        )
                    })
            }))
    }
}

pub struct SwitchRow {
    key: Key,
    label: &'static str,
    line: &'static str,
    checked: bool,
    on_checked_change: EventHandler<bool>,
}

component!(SwitchRow);
ndekoui_gpui::default_new!(SwitchRow);

#[allow(dead_code)]
impl SwitchRow {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            label: "",
            line: "",
            checked: false,
            on_checked_change: Callback::new(|_| {}),
        }
    }

    pub fn label(mut self, label: &'static str) -> Self {
        self.label = label;
        self
    }

    pub fn line(mut self, line: &'static str) -> Self {
        self.line = line;
        self
    }

    pub fn checked(mut self, checked: bool) -> Self {
        self.checked = checked;
        self
    }

    pub fn on_checked_change(mut self, on_checked_change: impl Fn(bool) + 'static) -> Self {
        self.on_checked_change = Callback::new(on_checked_change);
        self
    }
}

impl RenderOnce for SwitchRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            label,
            line,
            checked,
            on_checked_change,
            ..
        } = self;

        let label_id = use_id(window, cx);
        let line_id = use_id(window, cx);
        SettingsRow::new()
            .label(label)
            .line(line)
            .label_id(label_id)
            .line_id(line_id)
            .child(
                Switch::new()
                    .checked(checked)
                    .on_checked_change(move |event| on_checked_change.call(event)),
            )
    }
}

pub fn select_labels_of(options: &'static [SelectOption]) -> Vec<ItemLabel> {
    let labels = options
        .iter()
        .map(|option| ItemLabel::new(option.value.to_string(), option.label));
    labels.collect()
}

pub struct SelectRow {
    key: Key,
    label: &'static str,
    line: &'static str,
    value: &'static str,
    options: &'static [SelectOption],
    on_value_change: EventHandler<&'static str>,
}

component!(SelectRow);

#[allow(dead_code)]
impl SelectRow {
    #[track_caller]
    pub fn new(options: &'static [SelectOption]) -> Self {
        Self {
            key: Key::here(),
            label: "",
            line: "",
            value: "",
            options,
            on_value_change: Callback::new(|_| {}),
        }
    }

    pub fn label(mut self, label: &'static str) -> Self {
        self.label = label;
        self
    }

    pub fn line(mut self, line: &'static str) -> Self {
        self.line = line;
        self
    }

    pub fn value(mut self, value: &'static str) -> Self {
        self.value = value;
        self
    }

    pub fn on_value_change(mut self, on_value_change: impl Fn(&'static str) + 'static) -> Self {
        self.on_value_change = Callback::new(on_value_change);
        self
    }
}

impl RenderOnce for SelectRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            label,
            line,
            value,
            options,
            on_value_change,
            ..
        } = self;

        let label_id = use_id(window, cx);
        let picked = Some(value.to_string());
        let change_value = {
            let options = options;
            move |next: Option<String>| {
                let Some(next) = next else {
                    return;
                };
                let found = options.iter().find(|option| option.value == next);
                if let Some(option) = found {
                    on_value_change.call(option.value);
                }
            }
        };
        SettingsRow::new()
            .label(label)
            .line(line)
            .label_id(label_id)
            .child(
                Select::new()
                    .items(select_labels_of(options))
                    .value(picked)
                    .on_value_change(change_value)
                    .child(
                        SelectTrigger::new()
                            .look(Look::new().w_full().sm(|look| look.w_48()))
                            .child(SelectValue::new()),
                    )
                    .child(SelectContent::new().children(options.iter().map(|option| {
                        SelectItem::new()
                            .key(option.value)
                            .value(option.value)
                            .child(option.label)
                    }))),
            )
    }
}

fn choice_look_of(option: &ChoiceOption, value: &str) -> Look {
    let is_picked = option.value == value;
    if is_picked {
        return cn([choice_look(), picked_choice_look()]);
    }
    choice_look()
}

pub struct ChoiceCards {
    key: Key,
    label: &'static str,
    value: &'static str,
    options: &'static [ChoiceOption],
    on_value_change: EventHandler<&'static str>,
}

component!(ChoiceCards);

#[allow(dead_code)]
impl ChoiceCards {
    #[track_caller]
    pub fn new(options: &'static [ChoiceOption]) -> Self {
        Self {
            key: Key::here(),
            label: "",
            value: "",
            options,
            on_value_change: Callback::new(|_| {}),
        }
    }

    pub fn label(mut self, label: &'static str) -> Self {
        self.label = label;
        self
    }

    pub fn value(mut self, value: &'static str) -> Self {
        self.value = value;
        self
    }

    pub fn on_value_change(mut self, on_value_change: impl Fn(&'static str) + 'static) -> Self {
        self.on_value_change = Callback::new(on_value_change);
        self
    }
}

impl RenderOnce for ChoiceCards {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            label,
            value,
            options,
            on_value_change,
            ..
        } = self;

        let change_value = {
            let options = options;
            move |next: String| {
                let found = options.iter().find(|option| option.value == next);
                if let Some(option) = found {
                    on_value_change.call(option.value);
                }
            }
        };
        let looks = cn([settings_surface_look(), Look::new().gap_0()]);
        RadioGroup::new()
            .look(looks)
            .value(value)
            .on_value_change(change_value)
            .aria_label(label)
            .children(options.iter().map(|option| {
                html::label()
                    .key(option.value)
                    .look(choice_look_of(option, value))
                    .child(
                        RadioGroupItem::new()
                            .look(Look::new().mt_0p5())
                            .value(option.value),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().min_w_0().flex_col().gap_0p5())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_size(px(13.0))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(option.label),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child(option.line),
                            ),
                    )
            }))
    }
}

fn is_name_typed_of(typed: &str, name: &str) -> bool {
    typed.trim() == name
}

pub struct DangerRow {
    key: Key,
    label: &'static str,
    line: &'static str,
    dialog_title: String,
    action_label: &'static str,
    object_name: String,
    consequences: &'static [&'static str],
    scheduled_line: &'static str,
}

component!(DangerRow);

#[allow(dead_code)]
impl DangerRow {
    #[track_caller]
    pub fn new(consequences: &'static [&'static str]) -> Self {
        Self {
            key: Key::here(),
            label: "",
            line: "",
            dialog_title: String::new(),
            action_label: "",
            object_name: String::new(),
            consequences,
            scheduled_line: "",
        }
    }

    pub fn label(mut self, label: &'static str) -> Self {
        self.label = label;
        self
    }

    pub fn line(mut self, line: &'static str) -> Self {
        self.line = line;
        self
    }

    pub fn dialog_title(mut self, dialog_title: impl Into<String>) -> Self {
        self.dialog_title = dialog_title.into();
        self
    }

    pub fn action_label(mut self, action_label: &'static str) -> Self {
        self.action_label = action_label;
        self
    }

    pub fn object_name(mut self, object_name: impl Into<String>) -> Self {
        self.object_name = object_name.into();
        self
    }

    pub fn scheduled_line(mut self, scheduled_line: &'static str) -> Self {
        self.scheduled_line = scheduled_line;
        self
    }
}

impl RenderOnce for DangerRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            label,
            line,
            dialog_title,
            action_label,
            object_name,
            consequences,
            scheduled_line,
            ..
        } = self;

        let is_open = use_signal(window, cx, || false);
        let typed_name = use_signal(window, cx, String::new);
        let is_scheduled = use_signal(window, cx, || false);
        let confirm_field_id = use_id(window, cx);
        let label_for = confirm_field_id.clone();
        let is_name_typed = is_name_typed_of(&typed_name.read(), &object_name);
        let is_name_missing = !is_name_typed;
        if is_scheduled() {
            return SettingsRow::new()
                .label(label)
                .line(scheduled_line)
                .child(
                    Button::new()
                        .variant(ButtonVariant::Outline)
                        .on_click(move |_| is_scheduled.set(false))
                        .child("Cancel deletion"),
                )
                .into_any_element();
        }
        let open_confirmation = {
            let is_open = is_open.clone();
            let typed_name = typed_name.clone();
            move |_: ClickEvent| {
                typed_name.set(String::new());
                is_open.set(true);
            }
        };
        SettingsRow::new()
            .label(label)
            .line(line)
            .child(
                Button::new()
                    .look(Look::new().text_color(theme().destructive_ink))
                    .variant(ButtonVariant::Outline)
                    .on_click(open_confirmation)
                    .child(action_label),
            )
            .child(
                AlertDialog::new()
                    .open(is_open())
                    .on_open_change(move |next: bool| is_open.set(next))
                    .child(
                        AlertDialogContent::new()
                            .child(
                                AlertDialogHeader::new()
                                    .child(AlertDialogTitle::new().child(dialog_title))
                                    .child(
                                        AlertDialogDescription::new().child(
                                            "This cannot be undone once the grace period ends",
                                        ),
                                    ),
                            )
                            .child(div().look(consequences_look()).role(Role::List).children(
                                consequences.iter().map(|consequence| {
                                    div()
                                        .id(*consequence)
                                        .look(Look::new().px_3().py_2().text_size(px(13.0)))
                                        .child(*consequence)
                                }),
                            ))
                            .child(
                                div()
                                    .look(Look::new().flex().flex_col().gap_1p5())
                                    .child(
                                        html::label()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .text_xs()
                                                    .line_height(rems(1.0)),
                                            )
                                            .r#for(label_for)
                                            .child("Type ")
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .text_color(theme().foreground)
                                                            .font_weight(FontWeight::MEDIUM),
                                                    )
                                                    .child(object_name),
                                            )
                                            .child(" to confirm"),
                                    )
                                    .child(
                                        Input::new()
                                            .id(confirm_field_id)
                                            .value(typed_name())
                                            .on_value_change(move |name: String| {
                                                typed_name.set(name)
                                            }),
                                    ),
                            )
                            .child(
                                AlertDialogFooter::new()
                                    .child(AlertDialogCancel::new().child("Keep it"))
                                    .child(
                                        AlertDialogAction::new()
                                            .variant(ButtonVariant::Destructive)
                                            .disabled(is_name_missing)
                                            .on_click(move |_| is_scheduled.set(true))
                                            .child(action_label),
                                    ),
                            ),
                    ),
            )
            .into_any_element()
    }
}
