use gpui::{ClickEvent, Empty, KeyDownEvent, Role};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::css::css_color;
use ndekoui_gpui::drawing::{RenderRoots, Roots, roots};
use ndekoui_gpui::effect::{Timer, start_timeout};
use ndekoui_gpui::html::PointerEvent;
use ndekoui_gpui::icons::{ArchiveIcon, ArchiveRestoreIcon, CheckIcon, LoaderIcon};
use ndekoui_gpui::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_layout_slide,
    use_row_presence, use_swap,
};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;
use ndekoui_gpui::{control, html};

use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::input::Input;
use crate::components::ui::switch::Switch;
use crate::components::ui::toggle_group::{ToggleGroup, ToggleGroupItem};

use super::parts::segments::{Segment, Segments};
use super::parts::swap::Swap;
use super::parts::team_tile::{TeamTile, TileSize};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SaveState {
    Idle,
    Saving,
    Saved,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum HoldState {
    Idle,
    Holding,
    Archived,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Swatch {
    id: &'static str,
    label: &'static str,
    color: &'static str,
}

const SWATCHES: [Swatch; 5] = [
    Swatch {
        id: "blue",
        label: "Blue",
        color: "var(--info)",
    },
    Swatch {
        id: "indigo",
        label: "Indigo",
        color: "var(--primary)",
    },
    Swatch {
        id: "green",
        label: "Green",
        color: "var(--success)",
    },
    Swatch {
        id: "amber",
        label: "Amber",
        color: "var(--warning)",
    },
    Swatch {
        id: "grey",
        label: "Grey",
        color: "var(--muted-foreground)",
    },
];

const VISIBILITY_SEGMENTS: [Segment; 2] = [("public", "Public"), ("private", "Private")];

const SAVE_DELAY_MS: u64 = 700;
const SAVED_RESET_MS: u64 = 1500;
const HOLD_DURATION_MS: u64 = 1600;
const HOLD_KEYS: [&str; 2] = [" ", "Enter"];

const MORPH: Transition = Transition::spring(0.3, 0.0);
const ARRIVE: Transition = Transition::tween(0.18, CubicBezier::new(0.23, 1.0, 0.32, 1.0));
const LEAVE: Transition = Transition::tween(0.12, CubicBezier::new(0.23, 1.0, 0.32, 1.0));

const BLUR_HIDDEN: Target = Target {
    opacity: Some(0.0),
    blur: Some(2.0),
    ..Target::NONE
};

const BLUR_VARIANTS: PresenceMotion = PresenceMotion {
    initial: BLUR_HIDDEN,
    animate: Target {
        opacity: Some(1.0),
        blur: Some(0.0),
        ..Target::NONE
    },
    exit: BLUR_HIDDEN,
    transition: ARRIVE,
    delay: 0.0,
    exit_transition: LEAVE,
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
    transition: ARRIVE,
    delay: 0.0,
    exit_transition: LEAVE,
    exit_delay: 0.0,
};

fn swatch_ring_look() -> Look {
    Look::new()
        .bg(transparent_black())
        .shadow_css(&[
            BoxShadow::new(px(0.0), px(0.0), theme().foreground.opacity(0.35))
                .spread_radius(px(1.5)),
        ])
}

fn hold_layer_look() -> Look {
    Look::new()
        .bg(theme().destructive)
        .pointer_events_none()
        .absolute()
        .inset_0()
        .flex()
        .items_center()
        .justify_center()
        .gap_2()
        .rounded_inherit()
        .text_color(white())
}

fn hold_fill_look() -> Look {
    Look::new()
        .clip(0.0, 1.0, 0.0, 0.0)
        .transition(Moves::OPACITY, 200, Curve::OutStrong)
        .group_data("button", "filled", |look| {
            look.clip(0.0, 0.0, 0.0, 0.0)
                .transition_duration(1600)
                .transition_curve(Curve::Linear)
        })
}

fn hold_fill_reduced_look() -> Look {
    Look::new()
        .opacity(0.0)
        .transition(Moves::OPACITY, 200, Curve::Default)
        .group_data("button", "filled", |look| {
            look.opacity(1.0)
                .transition_duration(1600)
                .transition_curve(Curve::Linear)
        })
}

fn row_look() -> Look {
    Look::new()
        .grid()
        .gap_x_6()
        .gap_y_2()
        .sm(|look| look.grid_columns(&[Track::Rem(8.0), Track::Fr(1.0)]))
}

fn row_label_look() -> Look {
    Look::new()
        .text_size(px(13.0))
        .font_weight(FontWeight::MEDIUM)
        .sm(|look| look.pt_1p5())
}

fn morph_of(should_reduce_motion: bool) -> Transition {
    if should_reduce_motion {
        return Transition::Instant;
    }
    MORPH
}

fn blur_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    BLUR_VARIANTS
}

fn hold_fill_of(should_reduce_motion: bool) -> Look {
    if should_reduce_motion {
        return hold_fill_reduced_look();
    }
    hold_fill_look()
}

fn save_label_of(state: SaveState) -> &'static str {
    match state {
        SaveState::Saving => "Saving",
        SaveState::Saved => "Saved",
        SaveState::Idle => "Save",
    }
}

fn save_key_of(state: SaveState) -> &'static str {
    match state {
        SaveState::Saving => "saving",
        SaveState::Saved => "saved",
        SaveState::Idle => "idle",
    }
}

fn save_glyph_of(state: SaveState) -> AnyElement {
    match state {
        SaveState::Saving => LoaderIcon::new()
            .look(Look::new().animate(Animation::Spin))
            .into_any_element(),
        SaveState::Saved => CheckIcon::new().into_any_element(),
        SaveState::Idle => Empty.into_any_element(),
    }
}

fn visibility_hint_of(visibility: &str) -> &'static str {
    if visibility == "private" {
        return "Only the people you invite can see and join this team";
    }
    "Anyone in Fernhall can find this team and ask to join"
}

fn approval_hint_of(is_private: bool) -> &'static str {
    if is_private {
        return "Private teams only take people you invite";
    }
    "A manager approves each request before someone joins"
}

fn swatch_by_id(swatch_id: &str) -> Swatch {
    let found = SWATCHES.iter().find(|swatch| swatch.id == swatch_id);
    if let Some(swatch) = found {
        return *swatch;
    }
    SWATCHES[0]
}

fn is_hold_key(key: &str) -> bool {
    HOLD_KEYS.contains(&key)
}

fn filled_of(is_filled: bool) -> Option<&'static str> {
    if is_filled {
        return Some("true");
    }
    None
}

#[derive(Clone, Copy, PartialEq)]
struct Schedule {
    timer: CopyValue<Option<Timer>>,
}

impl Schedule {
    fn cancel(self) {
        let timer = self.timer;
        let running = std::mem::take(&mut *timer.write());
        if let Some(running) = running {
            running.clear();
        }
    }

    fn run(self, task: impl FnOnce() + 'static, delay_ms: u64) {
        self.cancel();
        let timer = self.timer;
        let started = start_timeout(
            {
                let timer = timer.clone();
                move || {
                    timer.set(None);
                    task();
                }
            },
            delay_ms,
        );
        timer.set(Some(started));
    }
}

#[track_caller]
fn use_schedule(window: &mut Window, cx: &mut App) -> Schedule {
    let timer = use_hook(window, cx, || CopyValue::new(None::<Timer>));
    Schedule { timer }
}

struct NameField {
    key: Key,
    saved_name: Signal<String>,
}

component!(NameField);

impl NameField {
    #[track_caller]
    pub fn new(saved_name: Signal<String>) -> Self {
        Self {
            key: Key::here(),
            saved_name,
        }
    }
}

impl RenderOnce for NameField {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { saved_name, .. } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let reduce = should_reduce_motion();
        let input_id = use_id(window, cx);
        let draft = use_signal(window, cx, || saved_name.peek().clone());
        let save_state = use_signal(window, cx, || SaveState::Idle);
        let schedule = use_schedule(window, cx);
        let slide = use_layout_slide(window, cx);
        let state = save_state();
        slide.follow(save_key_of(state), &morph_of(reduce), reduce);
        let text = draft();
        let trimmed = text.trim().to_string();
        let is_empty = trimmed.is_empty();
        let is_dirty = trimmed != saved_name();
        let can_save = is_dirty && !is_empty;
        let is_busy = state != SaveState::Idle;
        let is_save_disabled = !can_save && !is_busy;
        let submit = move |_: FormEvent| {
            prevent_default();
            if !can_save {
                return;
            }
            save_state.set(SaveState::Saving);
            let saved = trimmed.clone();
            let name = saved_name;
            let finish_saving = {
                let save_state = save_state.clone();
                let schedule = schedule.clone();
                move || {
                    name.set(saved);
                    save_state.set(SaveState::Saved);
                    schedule.run(
                        {
                            let save_state = save_state.clone();
                            move || save_state.set(SaveState::Idle)
                        },
                        SAVED_RESET_MS,
                    );
                }
            };
            schedule.run(finish_saving, SAVE_DELAY_MS);
        };
        let label_for = input_id.clone();
        control::form(
            submit,
            div()
                .look(row_look())
                .child(
                    html::label()
                        .look(row_label_look())
                        .r#for(label_for)
                        .child("Name"),
                )
                .child(
                    div()
                        .look(Look::new().flex().gap_2())
                        .child(
                            Input::new()
                                .look(Look::new().flex_1())
                                .id(input_id)
                                .value(text)
                                .on_value_change(move |next: String| draft.set(next))
                                .aria_invalid(is_empty),
                        )
                        .child(
                            Button::new()
                                .r#type("submit")
                                .variant(ButtonVariant::Outline)
                                .disabled(is_save_disabled)
                                .child(Swap::new().swap_key(save_key_of(state)).content({
                                    let state = state.clone();
                                    move || save_glyph_of(state)
                                }))
                                .child(div().child(save_label_of(state))),
                        ),
                ),
        )
    }
}

struct ColourField {
    key: Key,
    swatch_id: Signal<&'static str>,
}

component!(ColourField);

impl ColourField {
    #[track_caller]
    pub fn new(swatch_id: Signal<&'static str>) -> Self {
        Self {
            key: Key::here(),
            swatch_id,
        }
    }
}

impl RenderOnce for ColourField {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { swatch_id, .. } = self;

        let swatch_id = swatch_id;
        let pressed_values = vec![swatch_id().to_string()];
        let change_value = move |next_values: Vec<String>| {
            let Some(next_value) = next_values.first() else {
                return;
            };
            let found = SWATCHES
                .iter()
                .find(|candidate| candidate.id == next_value.as_str());
            if let Some(swatch) = found {
                swatch_id.set(swatch.id);
            }
        };
        div()
            .look(row_look())
            .child(div().look(row_label_look()).child("Colour"))
            .child(
                ToggleGroup::new()
                    .look(Look::new().gap_1())
                    .value(pressed_values)
                    .on_value_change(change_value)
                    .travel(true)
                    .indicator_look(swatch_ring_look())
                    .children(SWATCHES.into_iter().map(|swatch| {
                        ToggleGroupItem::new()
                            .key(swatch.id)
                            .look(
                                Look::new()
                                    .size_8()
                                    .min_w_8()
                                    .rounded_full()
                                    .p_0()
                                    .hover(|look| look.bg(transparent_black()))
                                    .when_data("pressed", |look| look.bg(transparent_black())),
                            )
                            .value(swatch.id)
                            .aria_label(swatch.label)
                            .child(
                                div()
                                    .look(cn([
                                        Look::new().var("gem", css_color(swatch.color)),
                                        Look::new()
                                            .using(|look, vars| {
                                                look.gem_plate(vars.color_or("gem", vars.current()))
                                            })
                                            .block()
                                            .size_5()
                                            .rounded_full(),
                                    ]))
                                    .data("aria-hidden", true),
                            )
                    })),
            )
    }
}

struct HintRow {
    key: Key,
    visibility: &'static str,
    presence: PresenceRow,
    motion: PresenceMotion,
}

component!(HintRow);

impl HintRow {
    #[track_caller]
    pub fn new(presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            visibility: "",
            presence,
            motion,
        }
    }

    pub fn visibility(mut self, visibility: &'static str) -> Self {
        self.visibility = visibility;
        self
    }
}

impl RenderOnce for HintRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            visibility,
            presence,
            motion,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        div()
            .look(cn([
                Look::new()
                    .text_color(theme().muted_foreground)
                    .text_xs()
                    .line_height(rems(1.0)),
                presence.look(),
            ]))
            .child(visibility_hint_of(visibility))
            .carried(presence)
    }
}

struct VisibilityField {
    key: Key,
    visibility: Signal<&'static str>,
}

component!(VisibilityField);

impl VisibilityField {
    #[track_caller]
    pub fn new(visibility: Signal<&'static str>) -> Self {
        Self {
            key: Key::here(),
            visibility,
        }
    }
}

impl RenderOnce for VisibilityField {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { visibility, .. } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let visibility = visibility;
        let motion = blur_of(should_reduce_motion());
        let current = visibility();
        let hints = use_swap(window, cx, &current, |value: &&'static str| *value);
        let rows = hints.rows();
        div()
            .look(row_look())
            .child(div().look(row_label_look()).child("Visibility"))
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_2())
                    .child(
                        Segments::new(&VISIBILITY_SEGMENTS)
                            .look(Look::new().w_48())
                            .value(current)
                            .on_value_change(move |value: &'static str| visibility.set(value))
                            .label("Visibility"),
                    )
                    .child(
                        AnimatedSize::new().child(div().look(Look::new().relative()).children(
                            rows.into_iter().map(|row| {
                                HintRow::new(row.presence, motion)
                                    .key(row.key)
                                    .visibility(row.item)
                            }),
                        )),
                    ),
            )
    }
}

struct ApprovalField {
    key: Key,
    is_private: bool,
    is_required: Signal<bool>,
}

component!(ApprovalField);

impl ApprovalField {
    #[track_caller]
    pub fn new(is_required: Signal<bool>) -> Self {
        Self {
            key: Key::here(),
            is_private: false,
            is_required,
        }
    }

    pub fn is_private(mut self, is_private: bool) -> Self {
        self.is_private = is_private;
        self
    }
}

impl RenderOnce for ApprovalField {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            is_private,
            is_required,
            ..
        } = self;

        let is_required = is_required;
        let is_on = is_required() && !is_private;
        div()
            .look(row_look())
            .child(div().look(row_label_look()).child("Join requests"))
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .items_start()
                            .gap_3()
                            .sm(|look| look.pt_1()),
                    )
                    .child(
                        Switch::new()
                            .checked(is_on)
                            .disabled(is_private)
                            .on_checked_change(move |checked: bool| is_required.set(checked)),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(approval_hint_of(is_private)),
                    ),
            )
    }
}

struct HoldLabel {
    key: Key,
}

roots!(HoldLabel);

impl HoldLabel {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderRoots for HoldLabel {
    fn render_roots(self, _: &mut Window, _: &mut App) -> Roots {
        Roots::new()
            .child(ArchiveIcon::new())
            .child("Hold to archive")
    }
}

struct HoldButton {
    key: Key,
    hold_state: Signal<HoldState>,
    schedule: Schedule,
}

roots!(HoldButton);

impl HoldButton {
    #[track_caller]
    pub fn new(hold_state: Signal<HoldState>, schedule: Schedule) -> Self {
        Self {
            key: Key::here(),
            hold_state,
            schedule,
        }
    }
}

impl RenderRoots for HoldButton {
    fn render_roots(self, window: &mut Window, cx: &mut App) -> Roots {
        let Self {
            hold_state,
            schedule,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let hold_state = hold_state;
        let is_filled = filled_of(hold_state() == HoldState::Holding);
        let fill_look = cn([hold_layer_look(), hold_fill_of(should_reduce_motion())]);
        let start_hold = {
            let hold_state = hold_state.clone();
            let schedule = schedule.clone();
            move || {
                if *hold_state.peek() != HoldState::Idle {
                    return;
                }
                hold_state.set(HoldState::Holding);
                schedule.run(
                    {
                        let hold_state = hold_state.clone();
                        move || hold_state.set(HoldState::Archived)
                    },
                    HOLD_DURATION_MS,
                );
            }
        };
        let cancel_hold = move || {
            if *hold_state.peek() != HoldState::Holding {
                return;
            }
            schedule.cancel();
            hold_state.set(HoldState::Idle);
        };
        let press_pointer = {
            let start_hold = start_hold.clone();
            move |event: PointerEvent| {
                let pressed = event.trigger_button();
                let is_main_button = pressed == Some(MouseButton::Left);
                if is_main_button {
                    start_hold();
                }
            }
        };
        let press_key = move |event: KeyDownEvent| {
            let key = html::key_of(&event).to_string();
            if !is_hold_key(&key) {
                return;
            }
            prevent_default();
            if !event.is_held {
                start_hold();
            }
        };
        let release_key = {
            let cancel_hold = cancel_hold.clone();
            move |event: KeyDownEvent| {
                let key = html::key_of(&event).to_string();
                if is_hold_key(&key) {
                    cancel_hold();
                }
            }
        };
        Roots::new()
            .child(
                Button::new()
                    .look(Look::new())
                    .variant(ButtonVariant::Outline)
                    .data("filled", is_filled.is_some())
                    .data("filled=true", is_filled.is_some())
                    .on_pointer_down(press_pointer)
                    .on_pointer_up({
                        let cancel_hold = cancel_hold.clone();
                        move |_| cancel_hold()
                    })
                    .on_pointer_leave({
                        let cancel_hold = cancel_hold.clone();
                        move |_| cancel_hold()
                    })
                    .on_pointer_cancel({
                        let cancel_hold = cancel_hold.clone();
                        move |_| cancel_hold()
                    })
                    .on_key_down(press_key)
                    .on_key_up(release_key)
                    .on_blur(move |_| cancel_hold())
                    .on_context_menu(move |_: ClickEvent| prevent_default())
                    .children(HoldLabel::new().roots(window, cx))
                    .child(
                        div()
                            .look(fill_look)
                            .data("aria-hidden", true)
                            .children(HoldLabel::new().roots(window, cx)),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child("Tasks and time stay readable. Nobody can add to the team"),
            )
    }
}

fn archive_content_of(
    window: &mut Window,
    cx: &mut App,
    is_archived: bool,
    hold_state: Signal<HoldState>,
    schedule: Schedule,
) -> Roots {
    if !is_archived {
        return HoldButton::new(hold_state, schedule).roots(window, cx);
    }
    let restored = hold_state;
    Roots::new().child(
        div()
            .look(Look::new().flex().flex_wrap().items_center().gap_3())
            .child(
                div()
                    .look(Look::new().text_size(px(13.0)))
                    .child("The team is archived"),
            )
            .child(
                Button::new()
                    .size(ButtonSize::Sm)
                    .variant(ButtonVariant::Outline)
                    .on_click(move |_| restored.set(HoldState::Idle))
                    .child(ArchiveRestoreIcon::new())
                    .child("Restore"),
            ),
    )
}

struct ArchiveRow {
    key: Key,
    is_archived: bool,
    presence: PresenceRow,
    motion: PresenceMotion,
    hold_state: Signal<HoldState>,
    schedule: Schedule,
}

component!(ArchiveRow);

impl ArchiveRow {
    #[track_caller]
    pub fn new(
        presence: PresenceRow,
        motion: PresenceMotion,
        hold_state: Signal<HoldState>,
        schedule: Schedule,
    ) -> Self {
        Self {
            key: Key::here(),
            is_archived: false,
            presence,
            motion,
            hold_state,
            schedule,
        }
    }

    pub fn is_archived(mut self, is_archived: bool) -> Self {
        self.is_archived = is_archived;
        self
    }
}

impl RenderOnce for ArchiveRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            is_archived,
            presence,
            motion,
            hold_state,
            schedule,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        div()
            .look(cn([
                Look::new().flex().flex_col().items_start().gap_2(),
                presence.look(),
            ]))
            .children(archive_content_of(
                window,
                cx,
                is_archived,
                hold_state,
                schedule,
            ))
            .carried(presence)
    }
}

struct ArchiveField {
    key: Key,
}

component!(ArchiveField);

impl ArchiveField {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for ArchiveField {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let hold_state = use_signal(window, cx, || HoldState::Idle);
        let schedule = use_schedule(window, cx);
        let motion = blur_of(should_reduce_motion());
        let is_archived = hold_state() == HoldState::Archived;
        let list = use_swap(window, cx, &is_archived, |archived: &bool| *archived);
        let rows = list.rows();
        div()
            .look(row_look())
            .child(div().look(row_label_look()).child("Archive"))
            .child(
                AnimatedSize::new().child(div().look(Look::new().relative()).children(
                    rows.into_iter().map(|row| {
                        ArchiveRow::new(row.presence, motion, hold_state, schedule)
                            .key(row.key.to_string())
                            .is_archived(row.item)
                    }),
                )),
            )
    }
}

pub struct Teams06 {
    key: Key,
}

component!(Teams06);
ndekoui_gpui::default_new!(Teams06);

#[allow(dead_code)]
impl Teams06 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Teams06 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let name = use_signal(window, cx, || "Atlas Redesign".to_string());
        let swatch_id = use_signal(window, cx, || SWATCHES[0].id);
        let visibility = use_signal(window, cx, || "public");
        let is_approval_required = use_signal(window, cx, || true);
        let swatch = swatch_by_id(swatch_id());
        let is_private = visibility() == "private";
        let team_name = name();
        let tile_key = format!("{}-{team_name}", swatch.id);
        div()
            .look(
                Look::new()
                    .bg(theme().card)
                    .ring(theme().hairline, theme().border)
                    .flex()
                    .w_full()
                    .max_w(rems(34.0))
                    .flex_col()
                    .gap_6()
                    .rounded(theme().radius_xl)
                    .p_5()
                    .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04))
                        .blur_radius(px(2.0))]),
            )
            .role(Role::Region)
            .aria_label(format!("Settings of {team_name}"))
            .child(
                div()
                    .look(Look::new().flex().items_center().gap_3())
                    .child(Swap::new().swap_key(tile_key).content({
                        let team_name = team_name.clone();
                        move || {
                            TeamTile::new()
                                .name(team_name.clone())
                                .color(swatch.color)
                                .size(TileSize::Lg)
                        }
                    }))
                    .child(
                        div()
                            .look(Look::new().min_w_0())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .truncate()
                                            .text_sm()
                                            .line_height(rems(1.25))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(team_name),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child("Team settings"),
                            ),
                    ),
            )
            .child(NameField::new(name))
            .child(ColourField::new(swatch_id))
            .child(VisibilityField::new(visibility))
            .child(ApprovalField::new(is_approval_required).is_private(is_private))
            .child(ArchiveField::new())
    }
}
