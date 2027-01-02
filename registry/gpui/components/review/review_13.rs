use std::collections::HashMap;

use gpui::{Empty, KeyDownEvent};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::html;
use ndekoui_gpui::html::WebKey;
use ndekoui_gpui::icons::{
    LinkIcon, PencilIcon, RotateCcwIcon, TriangleAlertIcon, UndoIcon, XIcon,
};
use ndekoui_gpui::motion::{
    PresenceMotion, PresenceRow, Target, use_presence, use_row_presence, use_swap,
};
use ndekoui_gpui::prelude::*;

use crate::components::core::motion_number::MotionNumber;
use crate::components::core::word_roll::{WordRoll, WordRollWord};
use crate::components::hooks::use_autoplay::{
    AutoplayOptions, AutoplayStep, TypingOptions, typing_steps, use_autoplay,
};
use crate::components::hooks::use_kept_height::use_kept_height;
use crate::components::hooks::use_timeouts::use_timeouts;
use crate::components::lib::agent_run::{SeriesSlot, series_color_of};
use crate::components::lib::demonstration::{
    PRESS_LEAD_MS, hold, pressed_quiet_of, pressed_solid_of, spoken_unless, use_press,
};
use crate::components::lib::motion_presets::{fade_presence, spring_of};
use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Fold;
use crate::components::ui::chip::Chip;
use crate::components::ui::drawn_check::{DrawnCheck, DrawnCheckEntrance, DrawnCheckTone};
use crate::components::ui::input::Input;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::mesh_tile::MeshTile;
use crate::components::ui::morph_button::{MorphButton, MorphLabels, MorphState};

use super::parts::settled_line::SettledLine;
use super::parts::use_focus_hand_off::use_focus_hand_off;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FieldKind {
    #[default]
    Text,
    Amount,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StagedField {
    pub id: &'static str,
    pub label: &'static str,
    pub value: &'static str,
    pub source: &'static str,
    pub kind: FieldKind,
    pub suffix: Option<&'static str>,
    pub is_optional: bool,
    pub is_wide: bool,
}

pub type StagedValues = HashMap<&'static str, String>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum StagedPhase {
    Editing,
    Approving,
    Confirmed,
    Done,
    Discarded,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StagedActionPress {
    Approve,
    Discard,
    Undo,
    Restage,
}

#[derive(Clone)]
struct StagedActions {
    approve: Callback<()>,
}

#[derive(Clone, Copy, PartialEq)]
pub struct StagedActionHandle {
    actions: CopyValue<Option<StagedActions>>,
}

impl StagedActionHandle {
    fn actions(&self) -> Option<StagedActions> {
        self.actions.cloned()
    }

    pub fn approve(&self) {
        let Some(actions) = self.actions() else {
            return;
        };
        actions.approve.call(());
    }
}

#[track_caller]
fn use_staged_action_handle(window: &mut Window, cx: &mut App) -> StagedActionHandle {
    let actions = use_hook(window, cx, || CopyValue::new(None));
    StagedActionHandle { actions }
}

const RUNNING_MS: u64 = 700;

const CONFIRMED_MS: u64 = 500;

const DISCARDED_TEXT: &str = "Discarded, nothing ran";

const STAGED_AGAIN: &str = "The action is staged again";

fn value_of(field: &StagedField, values: &StagedValues) -> String {
    let found = values.get(field.id);
    let Some(value) = found else {
        return field.value.to_string();
    };
    value.clone()
}

fn is_edited_field(field: &StagedField, values: &StagedValues) -> bool {
    let value = value_of(field, values);
    value != field.value
}

fn is_valid_amount(text: &str) -> bool {
    let parsed = text.parse::<f64>();
    let Ok(amount) = parsed else {
        return false;
    };
    amount.is_finite() && amount > 0.0
}

fn error_of(field: &StagedField, value: &str) -> String {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        if field.is_optional {
            return String::new();
        }
        return format!("{} is required", field.label);
    }
    let is_amount = field.kind == FieldKind::Amount;
    let is_bad_amount = is_amount && !is_valid_amount(trimmed);
    if is_bad_amount {
        return "Enter an amount above 0".to_string();
    }
    String::new()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum StagedView {
    Form,
    Done,
    Discarded,
}

fn view_of(phase: StagedPhase) -> StagedView {
    match phase {
        StagedPhase::Done => StagedView::Done,
        StagedPhase::Discarded => StagedView::Discarded,
        _ => StagedView::Form,
    }
}

fn view_key_of(view: &StagedView) -> &'static str {
    match view {
        StagedView::Form => "form",
        StagedView::Done => "done",
        StagedView::Discarded => "discarded",
    }
}

fn approve_state_of(phase: StagedPhase) -> MorphState {
    match phase {
        StagedPhase::Approving => MorphState::Busy,
        StagedPhase::Confirmed => MorphState::Done,
        _ => MorphState::Idle,
    }
}

fn is_locked_phase(phase: StagedPhase) -> bool {
    let is_approving = phase == StagedPhase::Approving;
    let is_confirmed = phase == StagedPhase::Confirmed;
    is_approving || is_confirmed
}

fn edited_ring_of(is_edited: bool) -> Look {
    if is_edited {
        return Look::new().ring_color(theme().primary.opacity(0.45));
    }
    Look::new()
}

fn suffix_room_of(has_suffix: bool) -> Look {
    if has_suffix {
        return Look::new().pr_12();
    }
    Look::new()
}

fn hidden_unless(is_shown: bool) -> Look {
    if is_shown {
        return Look::new();
    }
    Look::new().hidden()
}

fn hand_off_of(is_first: bool) -> Option<&'static str> {
    if is_first {
        return Some("");
    }
    None
}

fn wide_look_of(is_wide: bool) -> Look {
    if is_wide {
        return Look::new().at_container(px(384.0), |look| look.col_span(2));
    }
    Look::new()
}

const HIDDEN_CHIP: Target = Target {
    opacity: Some(0.0),
    scale: Some(0.85),
    ..Target::NONE
};

const SHOWN_CHIP: Target = Target {
    opacity: Some(1.0),
    scale: Some(1.0),
    ..Target::NONE
};

const HIDDEN_RESET: Target = Target {
    opacity: Some(0.0),
    ..Target::NONE
};

const SHOWN_RESET: Target = Target {
    opacity: Some(1.0),
    ..Target::NONE
};

fn chip_motion_of(should_reduce_motion: bool) -> PresenceMotion {
    let pop = spring_of(should_reduce_motion);
    PresenceMotion {
        initial: HIDDEN_CHIP,
        animate: SHOWN_CHIP,
        exit: HIDDEN_CHIP,
        transition: pop,
        delay: 0.0,
        exit_transition: pop,
        exit_delay: 0.0,
    }
}

fn reset_motion_of(should_reduce_motion: bool) -> PresenceMotion {
    let pop = spring_of(should_reduce_motion);
    PresenceMotion {
        initial: HIDDEN_RESET,
        animate: SHOWN_RESET,
        exit: HIDDEN_RESET,
        transition: pop,
        delay: 0.0,
        exit_transition: pop,
        exit_delay: 0.0,
    }
}

fn edited_words_of(count: usize) -> Vec<WordRollWord> {
    if count == 0 {
        return vec!["None".into(), "edited".into()];
    }
    let value = count as f64;
    let count_word = WordRollWord::node(
        "count",
        count.to_string(),
        MotionNumber::new().value(value).into_any_element(),
    );
    vec![count_word, "edited".into()]
}

struct FieldRow {
    key: Key,
    field: StagedField,
    value: String,
    agent_name: &'static str,
    is_first: bool,
    is_shown: bool,
    is_locked: bool,
    on_value_change: EventHandler<(&'static str, String)>,
    on_activate: EventHandler<&'static str>,
    on_deactivate: EventHandler<&'static str>,
}

component!(FieldRow);

impl FieldRow {
    #[track_caller]
    pub fn new(field: StagedField) -> Self {
        Self {
            key: Key::here(),
            field,
            value: String::new(),
            agent_name: "",
            is_first: false,
            is_shown: false,
            is_locked: false,
            on_value_change: Callback::new(|_| {}),
            on_activate: Callback::new(|_| {}),
            on_deactivate: Callback::new(|_| {}),
        }
    }

    pub fn value(mut self, value: impl Into<String>) -> Self {
        self.value = value.into();
        self
    }

    pub fn agent_name(mut self, agent_name: &'static str) -> Self {
        self.agent_name = agent_name;
        self
    }

    pub fn is_first(mut self, is_first: bool) -> Self {
        self.is_first = is_first;
        self
    }

    pub fn is_shown(mut self, is_shown: bool) -> Self {
        self.is_shown = is_shown;
        self
    }

    pub fn is_locked(mut self, is_locked: bool) -> Self {
        self.is_locked = is_locked;
        self
    }

    pub fn on_value_change(
        mut self,
        on_value_change: impl Fn((&'static str, String)) + 'static,
    ) -> Self {
        self.on_value_change = Callback::new(on_value_change);
        self
    }

    pub fn on_activate(mut self, on_activate: impl Fn(&'static str) + 'static) -> Self {
        self.on_activate = Callback::new(on_activate);
        self
    }

    pub fn on_deactivate(mut self, on_deactivate: impl Fn(&'static str) + 'static) -> Self {
        self.on_deactivate = Callback::new(on_deactivate);
        self
    }
}

impl RenderOnce for FieldRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            field,
            value,
            agent_name,
            is_first,
            is_shown,
            is_locked,
            on_value_change,
            on_activate,
            on_deactivate,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let input_id = use_id(window, cx);
        let source_id = use_id(window, cx);
        let is_edited = value != field.value;
        let error = error_of(&field, &value);
        let has_error = !error.is_empty();
        let shows_error = has_error && !is_shown;
        let has_suffix = field.suffix.is_some();
        let is_open = !is_locked;
        let shows_reset = is_edited && is_open;
        let reduces = should_reduce_motion();
        let chip = use_presence(window, cx, is_edited, chip_motion_of(reduces));
        let reset_presence = use_presence(window, cx, shows_reset, reset_motion_of(reduces));
        let reset_from_key = {
            let field = field.clone();
            let is_edited = is_edited.clone();
            let on_value_change = on_value_change.clone();
            move |event: KeyDownEvent| {
                let is_escape = html::key_of(&event) == WebKey::Escape;
                let can_reset = is_escape && is_edited;
                if !can_reset {
                    return;
                }
                prevent_default();
                on_value_change.call((field.id, field.value.to_string()));
            }
        };
        let ring = edited_ring_of(is_edited);
        let room = suffix_room_of(has_suffix);
        let input_look = cn([
            Look::new().transition(Moves::COLORS | Moves::SHADOW, 150, Curve::Default),
            ring,
            room,
        ]);
        let hidden = hidden_unless(shows_error);
        let error_look = cn([
            Look::new()
                .text_color(theme().destructive_ink)
                .flex()
                .items_center()
                .gap_1()
                .pt_1p5()
                .text_xs()
                .line_height(rems(1.0)),
            hidden,
        ]);
        let reset_label = format!("Reset {} to {}", field.label, field.value);
        let row_look = cn([
            Look::new().flex().min_w_0().flex_col(),
            wide_look_of(field.is_wide),
        ]);
        let label_for = input_id.clone();
        div()
            .look(row_look)
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .h_6()
                            .items_center()
                            .justify_between()
                            .gap_2()
                            .pb_1p5(),
                    )
                    .child(
                        html::label()
                            .look(
                                Look::new()
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .r#for(label_for)
                            .child(field.label),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().items_center().gap_1())
                            .when(chip.is_mounted(), |parent| {
                                parent.child(
                                    div()
                                        .look(chip.look())
                                        .child(
                                            Chip::new()
                                                .color(theme().primary)
                                                .child(PencilIcon::new())
                                                .child("Edited"),
                                        )
                                        .carried(chip),
                                )
                            })
                            .when(reset_presence.is_mounted(), |parent| {
                                parent.child(
                                    div()
                                        .look(reset_presence.look())
                                        .child(
                                            Button::new()
                                                .look(
                                                    Look::new()
                                                        .text_color(theme().muted_foreground)
                                                        .h_5()
                                                        .px_1p5(),
                                                )
                                                .r#type("button")
                                                .variant(ButtonVariant::Ghost)
                                                .size(ButtonSize::Sm)
                                                .on_click({
                                                    let field = field.clone();
                                                    let on_value_change = on_value_change.clone();
                                                    move |_| {
                                                        on_value_change.call((
                                                            field.id,
                                                            field.value.to_string(),
                                                        ))
                                                    }
                                                })
                                                .aria_label(reset_label)
                                                .child(
                                                    RotateCcwIcon::new().look(Look::new().size_3()),
                                                )
                                                .child("Reset"),
                                        )
                                        .carried(reset_presence),
                                )
                            }),
                    ),
            )
            .child(
                div()
                    .look(Look::new().relative())
                    .child(
                        Input::new()
                            .look(input_look)
                            .id(input_id)
                            .value(value)
                            .disabled(is_locked)
                            .aria_invalid(shows_error)
                            .data("hand-off", hand_off_of(is_first).is_some())
                            .on_value_change({
                                let field = field.clone();
                                move |text: String| on_value_change.call((field.id, text))
                            })
                            .on_focus({
                                let field = field.clone();
                                move |_| on_activate.call(field.id)
                            })
                            .on_blur({
                                let field = field.clone();
                                move |_| on_deactivate.call(field.id)
                            })
                            .on_key_down(reset_from_key),
                    )
                    .when_some(field.suffix, |parent, unit| {
                        parent.child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .pointer_events_none()
                                        .absolute()
                                        .top_0()
                                        .bottom_0()
                                        .right_2p5()
                                        .flex()
                                        .items_center()
                                        .text_xs()
                                        .line_height(rems(1.0)),
                                )
                                .data("aria-hidden", true)
                                .child(unit),
                        )
                    }),
            )
            .child(div().look(error_look).child(error))
            .child(
                Fold::new().open(is_shown).id(source_id).child(
                    div()
                        .look(
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .flex()
                                .flex_col()
                                .gap_0p5()
                                .pt_1p5()
                                .text_xs()
                                .line_height(rems(1.25)),
                        )
                        .child(
                            div()
                                .look(Look::new().flex().items_start().gap_1p5())
                                .child(
                                    LinkIcon::new()
                                        .look(Look::new().mt_0p5().size_3p5().flex_shrink_0()),
                                )
                                .child(field.source),
                        )
                        .when(is_edited, |parent| {
                            parent.child(
                                html::inline()
                                    .look(Look::new().pl_5())
                                    .child(format!("{agent_name} wrote "))
                                    .child(div().look(Look::new().tabular()).child(field.value)),
                            )
                        }),
                ),
            )
    }
}

struct FaceRow {
    key: Key,
    content: AnyElement,
    presence: PresenceRow,
}

component!(FaceRow);

impl FaceRow {
    #[track_caller]
    pub fn new(presence: PresenceRow) -> Self {
        Self {
            key: Key::here(),
            content: Empty.into_any_element(),
            presence,
        }
    }

    pub fn content(mut self, content: impl IntoElement) -> Self {
        self.content = content.into_any_element();
        self
    }
}

impl RenderOnce for FaceRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            content, presence, ..
        } = self;

        let presence = use_row_presence(window, cx, presence, fade_presence());
        div().look(presence.look()).child(content).carried(presence)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StagedAgent {
    pub name: &'static str,
    pub series: SeriesSlot,
}

fn has_errors_in(fields: &[StagedField], values: &StagedValues) -> bool {
    fields.iter().any(|field| {
        let value = value_of(field, values);
        let error = error_of(field, &value);
        !error.is_empty()
    })
}

fn edited_count_in(fields: &[StagedField], values: &StagedValues) -> usize {
    fields
        .iter()
        .filter(|field| is_edited_field(field, values))
        .count()
}

struct StagedAction {
    key: Key,
    agent: StagedAgent,
    title: &'static str,
    fields: Vec<StagedField>,
    values: StagedValues,
    on_value_change: EventHandler<(&'static str, String)>,
    describe_result: Callback<StagedValues, String>,
    pointed_id: Option<&'static str>,
    reset_token: u32,
    handle: StagedActionHandle,
    pressed: Option<StagedActionPress>,
    is_demonstrating: bool,
}

component!(StagedAction);

impl StagedAction {
    #[track_caller]
    pub fn new(
        agent: StagedAgent,
        fields: Vec<StagedField>,
        describe_result: impl Fn(StagedValues) -> String + 'static,
        handle: StagedActionHandle,
    ) -> Self {
        Self {
            key: Key::here(),
            agent,
            title: "",
            fields,
            values: Default::default(),
            on_value_change: Callback::new(|_| {}),
            describe_result: Callback::new(describe_result),
            pointed_id: None,
            reset_token: 0,
            handle,
            pressed: None,
            is_demonstrating: false,
        }
    }

    pub fn title(mut self, title: &'static str) -> Self {
        self.title = title;
        self
    }

    pub fn values(mut self, values: StagedValues) -> Self {
        self.values = values;
        self
    }

    pub fn on_value_change(
        mut self,
        on_value_change: impl Fn((&'static str, String)) + 'static,
    ) -> Self {
        self.on_value_change = Callback::new(on_value_change);
        self
    }

    pub fn pointed_id(mut self, pointed_id: &'static str) -> Self {
        self.pointed_id = Some(pointed_id);
        self
    }

    pub fn reset_token(mut self, reset_token: u32) -> Self {
        self.reset_token = reset_token;
        self
    }

    pub fn pressed(mut self, pressed: StagedActionPress) -> Self {
        self.pressed = Some(pressed);
        self
    }

    pub fn is_demonstrating(mut self, is_demonstrating: bool) -> Self {
        self.is_demonstrating = is_demonstrating;
        self
    }
}

impl RenderOnce for StagedAction {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            agent,
            title,
            fields,
            values,
            on_value_change,
            describe_result,
            pointed_id,
            reset_token,
            handle,
            pressed,
            is_demonstrating,
            ..
        } = self;

        let phase = use_signal(window, cx, || StagedPhase::Editing);
        let active_id = use_signal(window, cx, || None::<&'static str>);
        let approved_values = use_signal(window, cx, StagedValues::new);
        let notice = use_signal(window, cx, String::new);
        let seen_token = use_signal(window, cx, || reset_token);
        let timeouts = use_timeouts(window, cx);
        let view = view_of(phase());
        let view_key = view_key_of(&view).to_string();
        let hand_off = use_focus_hand_off(window, cx, view_key);
        let shown_id = active_id().or(pointed_id);
        let is_locked = is_locked_phase(phase());
        let edited_count = edited_count_in(&fields, &values);
        let edited_words = edited_words_of(edited_count);
        let has_errors = has_errors_in(&fields, &values);
        use_reactive_effect(window, cx, (reset_token,), {
            let active_id = active_id.clone();
            let phase = phase.clone();
            let timeouts = timeouts.clone();
            move |(reset_token,)| {
                let seen = *seen_token.peek();
                if seen == reset_token {
                    return;
                }
                seen_token.set(reset_token);
                timeouts.clear_all();
                phase.set(StagedPhase::Editing);
                active_id.set(None);
            }
        });
        let approved_now = values.clone();
        let approve = use_callback(window, cx, {
            let active_id = active_id.clone();
            let approved_values = approved_values.clone();
            let describe_result = describe_result.clone();
            let hand_off = hand_off.clone();
            let has_errors = has_errors.clone();
            let notice = notice.clone();
            let phase = phase.clone();
            move |_: ()| {
                let is_editing = *phase.peek() == StagedPhase::Editing;
                if !is_editing {
                    return;
                }
                if has_errors {
                    notice.set("Fix the fields marked as missing first".to_string());
                    return;
                }
                let approved = approved_now.clone();
                approved_values.set(approved.clone());
                active_id.set(None);
                phase.set(StagedPhase::Approving);
                timeouts.schedule(
                    {
                        let phase = phase.clone();
                        move || phase.set(StagedPhase::Confirmed)
                    },
                    RUNNING_MS,
                );
                let finish = {
                    let describe_result = describe_result.clone();
                    let hand_off = hand_off.clone();
                    let notice = notice.clone();
                    let phase = phase.clone();
                    move || {
                        hand_off.mark_if_focus_inside();
                        phase.set(StagedPhase::Done);
                        let result = describe_result.call(approved);
                        notice.set(result);
                    }
                };
                timeouts.schedule(finish, RUNNING_MS + CONFIRMED_MS);
            }
        });
        let discard = use_callback(window, cx, {
            let active_id = active_id.clone();
            let hand_off = hand_off.clone();
            let notice = notice.clone();
            let phase = phase.clone();
            move |_: ()| {
                let is_editing = *phase.peek() == StagedPhase::Editing;
                if !is_editing {
                    return;
                }
                hand_off.mark_if_focus_inside();
                active_id.set(None);
                phase.set(StagedPhase::Discarded);
                notice.set(DISCARDED_TEXT.to_string());
            }
        });
        let undo = use_callback(window, cx, {
            let hand_off = hand_off.clone();
            let notice = notice.clone();
            let phase = phase.clone();
            move |_: ()| {
                hand_off.mark_if_focus_inside();
                phase.set(StagedPhase::Editing);
                notice.set(STAGED_AGAIN.to_string());
            }
        });
        let originals = fields.clone();
        let restage = use_callback(window, cx, {
            let hand_off = hand_off.clone();
            let notice = notice.clone();
            let on_value_change = on_value_change.clone();
            let phase = phase.clone();
            move |_: ()| {
                hand_off.mark_if_focus_inside();
                for field in &originals {
                    on_value_change.call((field.id, field.value.to_string()));
                }
                phase.set(StagedPhase::Editing);
                notice.set(STAGED_AGAIN.to_string());
            }
        });
        let activate = {
            let active_id = active_id.clone();
            move |field_id: &'static str| active_id.set(Some(field_id))
        };
        let checked_fields = fields.clone();
        let checked_values = values.clone();
        let deactivate = use_callback(window, cx, {
            let notice = notice.clone();
            move |field_id: &'static str| {
                let is_active = *active_id.peek() == Some(field_id);
                if is_active {
                    active_id.set(None);
                }
                let found = checked_fields.iter().find(|entry| entry.id == field_id);
                let Some(field) = found else {
                    return;
                };
                let value = value_of(field, &checked_values);
                let error = error_of(field, &value);
                if !error.is_empty() {
                    notice.set(error);
                }
            }
        });
        let kept = handle.actions;
        kept.set(Some(StagedActions {
            approve: approve.clone(),
        }));
        let faces = use_swap(window, cx, &view, view_key_of);
        let rows = faces.rows();
        let is_restage_pressed = pressed == Some(StagedActionPress::Restage);
        let is_undo_pressed = pressed == Some(StagedActionPress::Undo);
        let is_approve_pressed = pressed == Some(StagedActionPress::Approve);
        let approve_look = pressed_solid_of(is_approve_pressed);
        let is_discard_pressed = pressed == Some(StagedActionPress::Discard);
        let discard_look = pressed_quiet_of(is_discard_pressed);
        let approve_state = approve_state_of(phase());
        let approve_labels = MorphLabels::new("Approve", "Running", "Done");
        let agent_color = series_color_of(agent.series);
        let shown_values = approved_values();
        let result = describe_result.call(shown_values);
        let current_notice = notice();
        let message = spoken_unless(is_demonstrating, &current_notice).to_string();
        let content_of = move |face: StagedView| match face {
            StagedView::Done => SettledLine::new()
                .icon(
                    DrawnCheck::new()
                        .tone(DrawnCheckTone::Success)
                        .entrance(DrawnCheckEntrance::Draw)
                        .into_any_element(),
                )
                .action_label("Stage again")
                .action_icon(RotateCcwIcon::new().into_any_element())
                .on_action({
                    let restage = restage.clone();
                    move |event| restage.call(event)
                })
                .is_action_pressed(is_restage_pressed)
                .child(
                    div()
                        .look(Look::new().font_weight(FontWeight::MEDIUM))
                        .child(result.clone()),
                )
                .into_any_element(),
            StagedView::Discarded => SettledLine::new()
                .icon(
                    XIcon::new()
                        .look(Look::new().text_color(theme().muted_foreground).size_4())
                        .into_any_element(),
                )
                .action_label("Undo")
                .action_icon(UndoIcon::new().into_any_element())
                .on_action({
                    let undo = undo.clone();
                    move |event| undo.call(event)
                })
                .is_action_pressed(is_undo_pressed)
                .child(
                    div()
                        .look(Look::new().text_color(theme().muted_foreground))
                        .child(DISCARDED_TEXT),
                )
                .into_any_element(),
            StagedView::Form => div()
                .look(Look::new().flex().flex_col().gap_3p5().p_4())
                .child(
                    div()
                        .look(Look::new().flex().items_center().justify_between().gap_3())
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .flex()
                                        .min_w_0()
                                        .items_center()
                                        .gap_2()
                                        .text_xs()
                                        .line_height(rems(1.0)),
                                )
                                .child(MeshTile::new().seed(agent.name).color(agent_color))
                                .child(
                                    html::sentence()
                                        .look(Look::new().min_w_0().truncate())
                                        .child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .text_color(theme().foreground)
                                                        .font_weight(FontWeight::MEDIUM),
                                                )
                                                .child(agent.name),
                                        )
                                        .child(" staged this from the conversation"),
                                ),
                        )
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .flex_shrink_0()
                                        .text_xs()
                                        .line_height(rems(1.0)),
                                )
                                .child(WordRoll::new().words(edited_words.clone())),
                        ),
                )
                .child(
                    div()
                        .look(
                            Look::new()
                                .text_sm()
                                .line_height(rems(1.25))
                                .font_weight(FontWeight::MEDIUM)
                                .balance(),
                        )
                        .child(title),
                )
                .child(
                    div()
                        .look(
                            Look::new()
                                .grid()
                                .grid_cols(1)
                                .gap_x_3()
                                .gap_y_3()
                                .at_container(px(384.0), |look| look.grid_cols(2)),
                        )
                        .children(fields.iter().copied().enumerate().map(|(index, field)| {
                            FieldRow::new(field)
                                .key(field.id)
                                .value(value_of(&field, &values))
                                .agent_name(agent.name)
                                .is_first(index == 0)
                                .is_shown(shown_id == Some(field.id))
                                .is_locked(is_locked)
                                .on_value_change({
                                    let on_value_change = on_value_change.clone();
                                    move |event| on_value_change.call(event)
                                })
                                .on_activate(activate)
                                .on_deactivate({
                                    let deactivate = deactivate.clone();
                                    move |event| deactivate.call(event)
                                })
                        })),
                )
                .child(
                    div()
                        .look(Look::new().flex().flex_wrap().items_center().gap_2())
                        .child(
                            MorphButton::new()
                                .look(approve_look.clone())
                                .r#type("button")
                                .size(ButtonSize::Sm)
                                .state(approve_state)
                                .labels(approve_labels.clone())
                                .disabled(has_errors)
                                .on_click({
                                    let approve = approve.clone();
                                    move |_| approve.call(())
                                }),
                        )
                        .child(
                            Button::new()
                                .look(discard_look.clone())
                                .r#type("button")
                                .size(ButtonSize::Sm)
                                .variant(ButtonVariant::Outline)
                                .disabled(is_locked)
                                .on_click({
                                    let discard = discard.clone();
                                    move |_| discard.call(())
                                })
                                .child("Discard"),
                        )
                        .map(|parent| {
                            if has_errors {
                                return parent.child(
                                    div()
                                        .look(
                                            Look::new()
                                                .text_color(theme().warning_foreground)
                                                .flex()
                                                .items_center()
                                                .gap_1p5()
                                                .text_xs()
                                                .line_height(rems(1.0)),
                                        )
                                        .child(
                                            TriangleAlertIcon::new().look(Look::new().size_3p5()),
                                        )
                                        .child("Fill the empty fields to approve"),
                                );
                            }
                            parent.child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .hidden()
                                            .text_xs()
                                            .line_height(rems(1.0))
                                            .at_container(px(448.0), |look| look.block()),
                                    )
                                    .child("Nothing runs until you approve"),
                            )
                        }),
                )
                .into_any_element(),
        };
        div()
            .look(
                Look::new()
                    .surface_raised()
                    .container()
                    .overflow_hidden()
                    .rounded(theme().radius_xl),
            )
            .track_focus(&hand_off.focus_scope())
            .child(AnimatedSize::new().children(rows.into_iter().map(|row| {
                FaceRow::new(row.presence)
                    .key(row.key)
                    .content(content_of(row.item))
            })))
            .child(LiveRegion::new().message(message))
    }
}

const PLANNER: StagedAgent = StagedAgent {
    name: "Planner",
    series: SeriesSlot::One,
};

const fn text_field(
    id: &'static str,
    label: &'static str,
    value: &'static str,
    source: &'static str,
) -> StagedField {
    StagedField {
        id,
        label,
        value,
        source,
        kind: FieldKind::Text,
        suffix: None,
        is_optional: false,
        is_wide: false,
    }
}

const FIELDS: [StagedField; 4] = [
    text_field(
        "order",
        "Order",
        "ORD-48217",
        "Your message at 14:02 names this order",
    ),
    text_field(
        "customer",
        "Customer",
        "Grace Mbuyi",
        "The customer on order ORD-48217",
    ),
    StagedField {
        kind: FieldKind::Amount,
        suffix: Some("EUR"),
        ..text_field(
            "amount",
            "Amount",
            "48.00",
            "Price of the cracked item, line 2 of the order",
        )
    },
    text_field(
        "reason",
        "Reason",
        "Item arrived damaged",
        "Customer email of 12 November",
    ),
];

const EDITED_AMOUNT: &str = "36.00";

fn original_values() -> StagedValues {
    FIELDS
        .iter()
        .map(|field| (field.id, field.value.to_string()))
        .collect()
}

fn initial_values_of(is_resting: bool) -> StagedValues {
    let mut values = original_values();
    if is_resting {
        values.insert("amount", EDITED_AMOUNT.to_string());
    }
    values
}

fn initial_pointed_of(is_resting: bool) -> Option<&'static str> {
    if is_resting {
        return Some("amount");
    }
    None
}

fn describe_refund(values: &StagedValues) -> String {
    let amount = values.get("amount").cloned().unwrap_or_default();
    let customer = values.get("customer").cloned().unwrap_or_default();
    format!("Refund created: {amount} EUR to {customer}")
}

const PRESS_LEAD: f64 = PRESS_LEAD_MS as f64;

struct StagedDemo {
    key: Key,
    is_resting: bool,
}

component!(StagedDemo);

impl StagedDemo {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            is_resting: false,
        }
    }

    pub fn is_resting(mut self, is_resting: bool) -> Self {
        self.is_resting = is_resting;
        self
    }
}

impl RenderOnce for StagedDemo {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { is_resting, .. } = self;

        let values = use_signal(window, cx, || initial_values_of(is_resting));
        let pointed_id = use_signal(window, cx, || initial_pointed_of(is_resting));
        let round = use_signal(window, cx, || 0_u32);
        let card = use_staged_action_handle(window, cx);
        let describe_result =
            use_callback(window, cx, |values: StagedValues| describe_refund(&values));
        let (pressed, press) = use_press::<StagedActionPress>(window, cx);
        let change_value = {
            let values = values.clone();
            move |(field_id, value): (&'static str, String)| {
                values.with_mut(|current| {
                    current.insert(field_id, value);
                });
            }
        };
        let type_amount = {
            let change_value = change_value.clone();
            move |typed: String| change_value(("amount", typed))
        };
        let reset_demo = {
            let pointed_id = pointed_id.clone();
            let round = round.clone();
            let values = values.clone();
            move || {
                values.set(original_values());
                pointed_id.set(None);
                *round.write() += 1;
            }
        };
        let typing = TypingOptions {
            start_after: 1100.0,
            character_ms: 130.0,
        };
        let mut steps = vec![AutoplayStep::new(1500.0, {
            let pointed_id = pointed_id.clone();
            move || pointed_id.set(Some("amount"))
        })];
        steps.extend(typing_steps(EDITED_AMOUNT, type_amount, typing));
        steps.extend([
            AutoplayStep::new(1500.0, move || press.call(StagedActionPress::Approve)),
            AutoplayStep::new(PRESS_LEAD, {
                let pointed_id = pointed_id.clone();
                move || pointed_id.set(None)
            }),
            AutoplayStep::new(0.0, {
                let card = card.clone();
                move || card.approve()
            }),
            AutoplayStep::new(3600.0, hold),
        ]);
        let options = AutoplayOptions::new()
            .loop_after(2000.0)
            .on_reset(reset_demo);
        let demo = use_autoplay(window, cx, steps, options);
        let kept = use_kept_height(window, cx);
        div()
            .look(cn([
                Look::new()
                    .flex()
                    .min_h(rems(23.0))
                    .w_full()
                    .max_w(rems(30.0))
                    .flex_col()
                    .gap_2(),
                Look::new().min_h(kept.min_height()),
            ]))
            .child(
                StagedAction::new(
                    PLANNER,
                    FIELDS.to_vec(),
                    move |event| describe_result.call(event),
                    card,
                )
                .title("Create a refund")
                .values(values())
                .on_value_change(change_value)
                .when_some(pointed_id(), |parent, pointed_id| {
                    parent.pointed_id(pointed_id)
                })
                .reset_token(round())
                .when_some(pressed(), |parent, pressed| parent.pressed(pressed))
                .is_demonstrating(demo.is_autoplaying()),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .px_1()
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child("Illustrative refund on sample data"),
            )
            .child(demo.probe())
            .child(kept.probe())
    }
}

pub struct Review13 {
    key: Key,
}

component!(Review13);
ndekoui_gpui::default_new!(Review13);

#[allow(dead_code)]
impl Review13 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Review13 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let is_resting = should_reduce_motion();
        StagedDemo::new()
            .key(is_resting.to_string())
            .is_resting(is_resting)
    }
}
