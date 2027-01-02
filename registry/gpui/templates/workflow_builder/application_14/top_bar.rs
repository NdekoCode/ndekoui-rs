use gpui::Role;
use ndekoui_gpui::icons::{EllipsisIcon, PlayIcon};
use ndekoui_gpui::position::Align;
use ndekoui_gpui::prelude::*;

use crate::components::core::word_roll::WordRoll;
use crate::components::hooks::use_agent_run::use_now;
use crate::components::lib::demonstration::{pressed_quiet_of, pressed_solid_of};
use crate::components::lib::words::count_of;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::company_mark::{CompanyMark, CompanyMarkSize};
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuCheckboxItem, DropdownMenuContent, DropdownMenuItem,
    DropdownMenuTrigger,
};
use crate::components::ui::morph_button::{MorphButton, MorphLabels, MorphState};
use crate::components::ui::replay_button::ReplayButton;

use super::data::BRAND;
use super::flow::counts_of;
use super::model::Workflow;
use super::name_field::NameField;
use super::session::{SaveState, SaveStatus};

const MINUTE_MS: f64 = 60_000.0;

const SAVED_TICK_MS: u64 = 15_000;

const PUBLISH_WORDS: [&str; 2] = ["Draft", "Live"];

fn save_dot_look() -> Look {
    Look::new()
        .size_1p5()
        .flex_shrink_0()
        .rounded_full()
        .transition(Moves::COLORS, 200, Curve::Default)
}

fn track_look() -> Look {
    Look::new()
        .flex()
        .h_3()
        .w_5()
        .flex_shrink_0()
        .items_center()
        .rounded_full()
        .p_0p5()
        .transition(Moves::COLORS, 200, Curve::Default)
}

fn thumb_look() -> Look {
    Look::new()
        .bg(theme().primary_foreground)
        .size_2()
        .rounded_full()
        .transition(Moves::MOVE, 200, Curve::OutStrong)
}

fn counts_line_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .order(9999)
        .flex()
        .w_full()
        .min_w_0()
        .items_center()
        .gap_3()
        .pl(rems(2.375))
        .text_xs()
        .line_height(rems(1.0))
        .at_container(px(640.0), |look| look.order(0).w_auto().flex_1().pl_0())
}

const SAVE_PRESS: &str = "save";

const RUN_PRESS: &str = "run";

#[derive(Clone, Copy, PartialEq, Eq)]
enum SaveKind {
    Saving,
    Unsaved,
    Saved,
}

fn save_dot_of(kind: SaveKind) -> Look {
    match kind {
        SaveKind::Saving => Look::new().bg(theme().info).animate(Animation::Pulse),
        SaveKind::Unsaved => Look::new().bg(theme().warning),
        SaveKind::Saved => Look::new().bg(theme().success),
    }
}

fn run_labels() -> MorphLabels {
    MorphLabels::new("Test run", "Running", "Test run")
}

fn save_kind_of(save: SaveState, has_unsaved_changes: bool) -> SaveKind {
    if save.status == SaveStatus::Saving {
        return SaveKind::Saving;
    }
    if has_unsaved_changes {
        return SaveKind::Unsaved;
    }
    SaveKind::Saved
}

fn saved_line_of(at: Option<f64>, now: f64) -> String {
    let Some(at) = at else {
        return "Saved 2 min ago".to_string();
    };
    let elapsed = now - at;
    let minutes = (elapsed / MINUTE_MS).floor();
    if minutes < 1.0 {
        return "Saved just now".to_string();
    }
    format!("Saved {minutes} min ago")
}

fn save_line_of(kind: SaveKind, at: Option<f64>, now: f64) -> String {
    if kind == SaveKind::Saving {
        return "Saving".to_string();
    }
    if kind == SaveKind::Unsaved {
        return "Unsaved changes".to_string();
    }
    saved_line_of(at, now)
}

fn is_counting_of(kind: SaveKind, at: Option<f64>) -> bool {
    let is_saved = kind == SaveKind::Saved;
    let has_time = at.is_some();
    is_saved && has_time
}

struct SaveMark {
    key: Key,
    save: SaveState,
    has_unsaved_changes: bool,
}

component!(SaveMark);

impl SaveMark {
    #[track_caller]
    pub fn new(save: SaveState) -> Self {
        Self {
            key: Key::here(),
            save,
            has_unsaved_changes: false,
        }
    }

    pub fn has_unsaved_changes(mut self, has_unsaved_changes: bool) -> Self {
        self.has_unsaved_changes = has_unsaved_changes;
        self
    }
}

impl RenderOnce for SaveMark {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            save,
            has_unsaved_changes,
            ..
        } = self;

        let kind = save_kind_of(save, has_unsaved_changes);
        let is_counting = is_counting_of(kind, save.at);
        let now = use_now(window, cx, SAVED_TICK_MS, is_counting);
        let line = save_line_of(kind, save.at, now());
        let dot_look = cn([save_dot_look(), save_dot_of(kind)]);
        div()
            .look(Look::new().flex().flex_shrink_0().items_center().gap_1p5())
            .child(div().look(dot_look))
            .child(WordRoll::new().text(line))
    }
}

fn counts_line_of(workflow: &Workflow) -> String {
    let counts = counts_of(workflow);
    let steps = count_of(counts.steps, "step", Some("steps"));
    if counts.branches == 0 {
        return steps;
    }
    let branches = count_of(counts.branches, "branch", Some("branches"));
    format!("{steps}, {branches}")
}

fn publish_word_of(is_live: bool) -> &'static str {
    if is_live {
        return "Live";
    }
    "Draft"
}

fn track_of(is_live: bool) -> Look {
    if is_live {
        return Look::new().bg(theme().success);
    }
    Look::new().bg(theme().foreground.opacity(0.2))
}

fn thumb_of(is_live: bool) -> Look {
    if is_live {
        return Look::new().translate_x(rems(0.5));
    }
    Look::new().translate_x(px(0.0))
}

fn publish_labels() -> Vec<String> {
    let words = PUBLISH_WORDS.map(String::from);
    Vec::from(words)
}

struct PublishSwitch {
    key: Key,
    is_live: bool,
    on_publish: EventHandler<bool>,
    look: Look,
}

component!(PublishSwitch);

impl PublishSwitch {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            is_live: false,
            on_publish: Callback::new(|_| {}),
            look: Look::new(),
        }
    }

    pub fn is_live(mut self, is_live: bool) -> Self {
        self.is_live = is_live;
        self
    }

    pub fn on_publish(mut self, on_publish: impl Fn(bool) + 'static) -> Self {
        self.on_publish = Callback::new(on_publish);
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl RenderOnce for PublishSwitch {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            is_live,
            on_publish,
            look,
            ..
        } = self;

        let word = publish_word_of(is_live);
        let label = format!("{word}, publish the workflow");
        let own_track_look = cn([track_look(), track_of(is_live)]);
        let own_thumb_look = cn([thumb_look(), thumb_of(is_live)]);
        Button::new()
            .look(look)
            .r#type("button")
            .variant(ButtonVariant::Outline)
            .size(ButtonSize::Sm)
            .role(Role::Switch)
            .aria_checked(is_live)
            .aria_label(label)
            .on_click(move |_| on_publish.call(!is_live))
            .child(div().look(own_track_look).child(div().look(own_thumb_look)))
            .child(WordRoll::new().text(word).labels(publish_labels()))
    }
}

fn run_state_of(is_running: bool) -> MorphState {
    if is_running {
        return MorphState::Busy;
    }
    MorphState::Idle
}

fn can_save_of(save: SaveState, has_unsaved_changes: bool) -> bool {
    let is_saving = save.status == SaveStatus::Saving;
    has_unsaved_changes && !is_saving
}

pub struct TopBar {
    key: Key,
    workflow: Workflow,
    save: SaveState,
    has_unsaved_changes: bool,
    is_live: bool,
    is_running: bool,
    pressed: Option<&'static str>,
    can_replay: bool,
    on_replay: EventHandler<()>,
    on_rename: EventHandler<String>,
    on_save: EventHandler<()>,
    on_publish: EventHandler<bool>,
    on_run: EventHandler<()>,
}

component!(TopBar);

#[allow(dead_code)]
impl TopBar {
    #[track_caller]
    pub fn new(workflow: Workflow, save: SaveState) -> Self {
        Self {
            key: Key::here(),
            workflow,
            save,
            has_unsaved_changes: false,
            is_live: false,
            is_running: false,
            pressed: None,
            can_replay: false,
            on_replay: Callback::new(|_| {}),
            on_rename: Callback::new(|_| {}),
            on_save: Callback::new(|_| {}),
            on_publish: Callback::new(|_| {}),
            on_run: Callback::new(|_| {}),
        }
    }

    pub fn has_unsaved_changes(mut self, has_unsaved_changes: bool) -> Self {
        self.has_unsaved_changes = has_unsaved_changes;
        self
    }

    pub fn is_live(mut self, is_live: bool) -> Self {
        self.is_live = is_live;
        self
    }

    pub fn is_running(mut self, is_running: bool) -> Self {
        self.is_running = is_running;
        self
    }

    pub fn pressed(mut self, pressed: Option<&'static str>) -> Self {
        self.pressed = pressed;
        self
    }

    pub fn can_replay(mut self, can_replay: bool) -> Self {
        self.can_replay = can_replay;
        self
    }

    pub fn on_replay(mut self, on_replay: impl Fn(()) + 'static) -> Self {
        self.on_replay = Callback::new(on_replay);
        self
    }

    pub fn on_rename(mut self, on_rename: impl Fn(String) + 'static) -> Self {
        self.on_rename = Callback::new(on_rename);
        self
    }

    pub fn on_save(mut self, on_save: impl Fn(()) + 'static) -> Self {
        self.on_save = Callback::new(on_save);
        self
    }

    pub fn on_publish(mut self, on_publish: impl Fn(bool) + 'static) -> Self {
        self.on_publish = Callback::new(on_publish);
        self
    }

    pub fn on_run(mut self, on_run: impl Fn(()) + 'static) -> Self {
        self.on_run = Callback::new(on_run);
        self
    }
}

impl RenderOnce for TopBar {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            workflow,
            save,
            has_unsaved_changes,
            is_live,
            is_running,
            pressed,
            can_replay,
            on_replay,
            on_rename,
            on_save,
            on_publish,
            on_run,
            ..
        } = self;

        let can_save = can_save_of(save, has_unsaved_changes);
        let is_save_pressed = pressed == Some(SAVE_PRESS);
        let quiet = pressed_quiet_of(is_save_pressed);
        let save_look = cn([
            Look::new()
                .hidden()
                .at_container(px(640.0), |look| look.flex()),
            quiet.clone(),
        ]);
        let more_look = button_variants(ButtonVariant::Ghost, ButtonSize::IconSm);
        let more_look = cn([
            more_look,
            Look::new()
                .text_color(theme().muted_foreground)
                .at_container(px(640.0), |look| look.hidden()),
            quiet,
        ]);
        let is_run_pressed = pressed == Some(RUN_PRESS);
        let run_look = pressed_solid_of(is_run_pressed);
        let counts_line = counts_line_of(&workflow);
        let run_state = run_state_of(is_running);
        div()
            .look(Look::new().container().flex_shrink_0().px_3().py_2())
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .gap_x_3()
                            .gap_y_1(),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .min_w_0()
                                    .flex_1()
                                    .items_center()
                                    .gap_2p5()
                                    .at_container(px(640.0), |look| {
                                        look.max_w(relative(0.45)).flex_none()
                                    }),
                            )
                            .child(
                                CompanyMark::new()
                                    .seed(BRAND.name)
                                    .size(CompanyMarkSize::Lg)
                                    .title(BRAND.name),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .flex()
                                            .min_w_0()
                                            .text_sm()
                                            .line_height(rems(1.25)),
                                    )
                                    .child(
                                        NameField::new()
                                            .value(workflow.name.clone())
                                            .label("Workflow name")
                                            .action("Rename the workflow")
                                            .on_rename(move |event| on_rename.call(event)),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .look(counts_line_look())
                            .child(
                                div()
                                    .look(Look::new().min_w_0().truncate().tabular())
                                    .child(WordRoll::new().text(counts_line)),
                            )
                            .child(SaveMark::new(save).has_unsaved_changes(has_unsaved_changes)),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().flex_shrink_0().items_center().gap_1p5())
                            .child(
                                ReplayButton::new()
                                    .is_shown(can_replay)
                                    .on_replay(move |event| on_replay.call(event))
                                    .label("Replay"),
                            )
                            .child(
                                Button::new()
                                    .look(save_look)
                                    .r#type("button")
                                    .variant(ButtonVariant::Outline)
                                    .size(ButtonSize::Sm)
                                    .disabled(!can_save)
                                    .on_click({
                                        let on_save = on_save.clone();
                                        move |_| on_save.call(())
                                    })
                                    .child("Save"),
                            )
                            .child(
                                PublishSwitch::new()
                                    .look(
                                        Look::new()
                                            .hidden()
                                            .at_container(px(640.0), |look| look.flex()),
                                    )
                                    .is_live(is_live)
                                    .on_publish({
                                        let on_publish = on_publish.clone();
                                        move |event| on_publish.call(event)
                                    }),
                            )
                            .child(
                                DropdownMenu::new()
                                    .child(
                                        DropdownMenuTrigger::new()
                                            .look(more_look)
                                            .aria_label("More actions")
                                            .child(EllipsisIcon::new()),
                                    )
                                    .child(
                                        DropdownMenuContent::new()
                                            .look(Look::new().w_48())
                                            .align(Align::End)
                                            .child(
                                                DropdownMenuItem::new()
                                                    .disabled(!can_save)
                                                    .on_click(move |_| on_save.call(()))
                                                    .child("Save"),
                                            )
                                            .child(
                                                DropdownMenuCheckboxItem::new()
                                                    .checked(is_live)
                                                    .on_checked_change(move |checked: bool| {
                                                        on_publish.call(checked)
                                                    })
                                                    .child("Live"),
                                            ),
                                    ),
                            )
                            .child(
                                MorphButton::new()
                                    .look(run_look)
                                    .r#type("button")
                                    .size(ButtonSize::Sm)
                                    .state(run_state)
                                    .labels(run_labels())
                                    .idle_icon(move || PlayIcon::new().into_any_element())
                                    .on_click(move |_| on_run.call(())),
                            ),
                    ),
            )
    }
}
