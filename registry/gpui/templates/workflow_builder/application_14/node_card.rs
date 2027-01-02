use gpui::{ClickEvent, KeyDownEvent};
use ndekoui_gpui::control::{prevent_default, stop_propagation};
use ndekoui_gpui::icons::{CopyPlusIcon, EllipsisIcon, PencilIcon, Trash2Icon};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::{html, page};

use crate::components::lib::demonstration::pressed_quiet_of;
use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuItemVariant,
    DropdownMenuSeparator, DropdownMenuTrigger,
};

use super::layout::{NODE_HEIGHT, NODE_WIDTH};
use super::model::{Step, kind_word_of};
use super::name_field::RenameInput;
use super::node_tile::StepTile;
use super::run::{StepRun, StepStatus};
use super::state_mark::{StateMark, state_words_of};

fn card_look() -> Look {
    Look::new()
        .bg(theme().card)
        .relative()
        .flex()
        .h(px(NODE_HEIGHT as f32))
        .w(px(NODE_WIDTH as f32))
        .items_center()
        .rounded(theme().radius_xl)
        .transition(
            Moves::MOVE | Moves::SHADOW | Moves::OPACITY | Moves::COLORS,
            200,
            Curve::OutStrong,
        )
}

fn arrival_look() -> Look {
    Look::new().starting(|look| look.scale(0.95).opacity(0.0))
}

fn resting_look() -> Look {
    Look::new()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
}

fn lifted_look() -> Look {
    Look::new()
        .translate_y(px(-1.0))
        .shadow_css(&[BoxShadow::new(px(0.0), px(4.0), black().opacity(0.14))
            .blur_radius(px(10.0))
            .spread_radius(px(-3.0))])
}

fn note_fade_look() -> Look {
    Look::new()
        .transition(Moves::OPACITY, 300, Curve::Default)
        .starting(|look| look.opacity(0.0))
}

fn renaming_look() -> Look {
    Look::new()
        .ring(px(2.0), theme().primary.opacity(0.6))
        .gap_2p5()
        .px_2p5()
}

fn overline_look() -> Look {
    Look::new()
        .min_w_0()
        .flex_1()
        .truncate()
        .text_size(px(11.0))
        .line_height(rems(1.0))
}

fn menu_trigger_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .absolute()
        .right_1p5()
        .bottom_1p5()
        .size_6()
}

fn button_look() -> Look {
    Look::new()
        .flex()
        .h_full()
        .min_w_0()
        .flex_1()
        .cursor_pointer()
        .items_center()
        .gap_2p5()
        .rounded(theme().radius_xl)
        .px_2p5()
        .text_left()
        .focus_visible(|look| {
            look.ring(px(2.0), theme().ring)
                .ring_offset(px(2.0), theme().background)
        })
}

fn is_at_work(status: Option<StepStatus>) -> bool {
    let is_running = status == Some(StepStatus::Running);
    let is_retrying = status == Some(StepStatus::Retrying);
    is_running || is_retrying
}

fn ring_of(is_selected: bool, status: Option<StepStatus>) -> Look {
    if is_selected {
        return Look::new().ring(px(2.0), theme().primary.opacity(0.6));
    }
    if is_at_work(status) {
        return Look::new().ring(theme().hairline, theme().primary);
    }
    if status == Some(StepStatus::Failed) {
        return Look::new().ring(theme().hairline, theme().destructive.opacity(0.5));
    }
    if status == Some(StepStatus::Waiting) {
        return Look::new().ring(theme().hairline, theme().warning.opacity(0.7));
    }
    Look::new().ring(theme().hairline, theme().border)
}

fn lift_of(status: Option<StepStatus>) -> Look {
    if is_at_work(status) {
        return lifted_look();
    }
    resting_look()
}

fn note_fade_of(has_note: bool) -> Look {
    if has_note {
        return note_fade_look();
    }
    Look::new()
}

fn standing_of(status: Option<StepStatus>) -> Look {
    if status == Some(StepStatus::Skipped) {
        return Look::new().opacity(0.5);
    }
    Look::new().opacity(1.0)
}

fn arrival_of(is_arrived: bool) -> Look {
    if is_arrived {
        return arrival_look();
    }
    Look::new()
}

fn overline_tone_of(status: Option<StepStatus>) -> Look {
    if status == Some(StepStatus::Failed) {
        return Look::new().text_color(theme().destructive_ink);
    }
    if status == Some(StepStatus::Waiting) {
        return Look::new().text_color(theme().warning_foreground);
    }
    Look::new().text_color(theme().muted_foreground)
}

fn status_of(step_run: Option<&StepRun>) -> Option<StepStatus> {
    let step_run = step_run?;
    Some(step_run.status)
}

fn note_of(step_run: Option<&StepRun>) -> Option<String> {
    let step_run = step_run?;
    step_run.note.clone()
}

fn overline_of(step: &Step, note: Option<String>) -> String {
    if let Some(note) = note {
        return note;
    }
    let kind = kind_word_of(step.kind());
    kind.to_string()
}

fn name_of(
    step: &Step,
    position: usize,
    total: usize,
    branch_label: Option<&str>,
    step_run: Option<&StepRun>,
) -> String {
    let kind = kind_word_of(step.kind());
    let title = format!("{kind}: {}", step.name());
    let place = format!("step {position} of {total}");
    let mut parts = vec![title, place];
    if let Some(label) = branch_label {
        parts.push(format!("{label} branch"));
    }
    let state = state_words_of(step_run);
    parts.push(state);
    parts.join(", ")
}

fn is_remove_key(key: &str) -> bool {
    let is_delete = key == "Delete";
    let is_backspace = key == "Backspace";
    is_delete || is_backspace
}

struct NodeMenu {
    key: Key,
    name: String,
    on_rename: EventHandler<()>,
    on_duplicate: EventHandler<()>,
    on_remove: EventHandler<()>,
}

component!(NodeMenu);

impl NodeMenu {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            name: String::new(),
            on_rename: Callback::new(|_| {}),
            on_duplicate: Callback::new(|_| {}),
            on_remove: Callback::new(|_| {}),
        }
    }

    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = name.into();
        self
    }

    pub fn on_rename(mut self, on_rename: impl Fn(()) + 'static) -> Self {
        self.on_rename = Callback::new(on_rename);
        self
    }

    pub fn on_duplicate(mut self, on_duplicate: impl Fn(()) + 'static) -> Self {
        self.on_duplicate = Callback::new(on_duplicate);
        self
    }

    pub fn on_remove(mut self, on_remove: impl Fn(()) + 'static) -> Self {
        self.on_remove = Callback::new(on_remove);
        self
    }
}

impl RenderOnce for NodeMenu {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            name,
            on_rename,
            on_duplicate,
            on_remove,
            ..
        } = self;

        let trigger_label = format!("Actions for {name}");
        let look = button_variants(ButtonVariant::Ghost, ButtonSize::IconSm);
        let trigger_look = cn([look, menu_trigger_look()]);
        DropdownMenu::new()
            .child(
                DropdownMenuTrigger::new()
                    .look(trigger_look)
                    .aria_label(trigger_label)
                    .child(EllipsisIcon::new().look(Look::new().size_3p5())),
            )
            .child(
                DropdownMenuContent::new()
                    .look(Look::new().w(rems(11.0)))
                    .child(
                        DropdownMenuItem::new()
                            .on_click(move |_| on_rename.call(()))
                            .child(PencilIcon::new())
                            .child("Rename"),
                    )
                    .child(
                        DropdownMenuItem::new()
                            .on_click(move |_| on_duplicate.call(()))
                            .child(CopyPlusIcon::new())
                            .child("Duplicate"),
                    )
                    .child(DropdownMenuSeparator::new())
                    .child(
                        DropdownMenuItem::new()
                            .variant(DropdownMenuItemVariant::Destructive)
                            .on_click(move |_| on_remove.call(()))
                            .child(Trash2Icon::new())
                            .child("Delete"),
                    ),
            )
    }
}

pub struct NodeCard {
    key: Key,
    step: Step,
    position: usize,
    total: usize,
    branch_label: Option<String>,
    step_run: Option<StepRun>,
    is_selected: bool,
    is_arrived: bool,
    is_pressed: bool,
    is_renaming: bool,
    on_select: EventHandler<(String, bool)>,
    on_reveal: EventHandler<String>,
    on_remove: EventHandler<String>,
    on_duplicate: EventHandler<String>,
    on_start_rename: EventHandler<String>,
    on_settle_rename: EventHandler<(String, Option<String>, bool)>,
}

component!(NodeCard);

#[allow(dead_code)]
impl NodeCard {
    #[track_caller]
    pub fn new(step: Step) -> Self {
        Self {
            key: Key::here(),
            step,
            position: 0,
            total: 0,
            branch_label: None,
            step_run: None,
            is_selected: false,
            is_arrived: false,
            is_pressed: false,
            is_renaming: false,
            on_select: Callback::new(|_| {}),
            on_reveal: Callback::new(|_| {}),
            on_remove: Callback::new(|_| {}),
            on_duplicate: Callback::new(|_| {}),
            on_start_rename: Callback::new(|_| {}),
            on_settle_rename: Callback::new(|_| {}),
        }
    }

    pub fn position(mut self, position: usize) -> Self {
        self.position = position;
        self
    }

    pub fn total(mut self, total: usize) -> Self {
        self.total = total;
        self
    }

    pub fn branch_label(mut self, branch_label: impl Into<String>) -> Self {
        self.branch_label = Some(branch_label.into());
        self
    }

    pub fn step_run(mut self, step_run: StepRun) -> Self {
        self.step_run = Some(step_run);
        self
    }

    pub fn is_selected(mut self, is_selected: bool) -> Self {
        self.is_selected = is_selected;
        self
    }

    pub fn is_arrived(mut self, is_arrived: bool) -> Self {
        self.is_arrived = is_arrived;
        self
    }

    pub fn is_pressed(mut self, is_pressed: bool) -> Self {
        self.is_pressed = is_pressed;
        self
    }

    pub fn is_renaming(mut self, is_renaming: bool) -> Self {
        self.is_renaming = is_renaming;
        self
    }

    pub fn on_select(mut self, on_select: impl Fn((String, bool)) + 'static) -> Self {
        self.on_select = Callback::new(on_select);
        self
    }

    pub fn on_reveal(mut self, on_reveal: impl Fn(String) + 'static) -> Self {
        self.on_reveal = Callback::new(on_reveal);
        self
    }

    pub fn on_remove(mut self, on_remove: impl Fn(String) + 'static) -> Self {
        self.on_remove = Callback::new(on_remove);
        self
    }

    pub fn on_duplicate(mut self, on_duplicate: impl Fn(String) + 'static) -> Self {
        self.on_duplicate = Callback::new(on_duplicate);
        self
    }

    pub fn on_start_rename(mut self, on_start_rename: impl Fn(String) + 'static) -> Self {
        self.on_start_rename = Callback::new(on_start_rename);
        self
    }

    pub fn on_settle_rename(
        mut self,
        on_settle_rename: impl Fn((String, Option<String>, bool)) + 'static,
    ) -> Self {
        self.on_settle_rename = Callback::new(on_settle_rename);
        self
    }
}

impl RenderOnce for NodeCard {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            step,
            position,
            total,
            branch_label,
            step_run,
            is_selected,
            is_arrived,
            is_pressed,
            is_renaming,
            on_select,
            on_reveal,
            on_remove,
            on_duplicate,
            on_start_rename,
            on_settle_rename,
            ..
        } = self;

        let id = step.id().to_string();
        let kind_word = kind_word_of(step.kind());
        let name = step.name().to_string();
        if is_renaming {
            let rename_label = format!("Name of the step {name}");
            let own_renaming_look = cn([card_look(), renaming_look()]);
            let settled_id = id.clone();
            return html::tag()
                .look(own_renaming_look)
                .on_pointer_down(|_| stop_propagation())
                .child(StepTile::new(step.clone()))
                .child(
                    div()
                        .look(Look::new().flex().min_w_0().flex_1().flex_col())
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .text_size(px(11.0))
                                        .line_height(rems(1.0)),
                                )
                                .child(kind_word),
                        )
                        .child(
                            RenameInput::new()
                                .look(Look::new().mx_neg_1().h_5().font_weight(FontWeight::MEDIUM))
                                .value(name.clone())
                                .label(rename_label)
                                .on_settle(move |(next, is_from_key): (Option<String>, bool)| {
                                    on_settle_rename.call((settled_id.clone(), next, is_from_key));
                                }),
                        ),
                )
                .into_any_element();
        }
        let status = status_of(step_run.as_ref());
        let note = note_of(step_run.as_ref());
        let has_note = note.is_some();
        let overline = overline_of(&step, note);
        let label = name_of(
            &step,
            position,
            total,
            branch_label.as_deref(),
            step_run.as_ref(),
        );
        let own_card_look = cn([
            card_look(),
            ring_of(is_selected, status),
            lift_of(status),
            standing_of(status),
            arrival_of(is_arrived),
            pressed_quiet_of(is_pressed),
        ]);
        let own_overline_look = cn([
            overline_look(),
            overline_tone_of(status),
            note_fade_of(has_note),
        ]);
        let overlines = std::iter::once(overline);
        let select_id = id.clone();
        let reveal_id = id.clone();
        let keys_id = id.clone();
        let rename_id = id.clone();
        let duplicate_id = id.clone();
        let remove_id = id.clone();
        html::tag()
            .look(own_card_look)
            .on_pointer_down(|_| stop_propagation())
            .child(
                html::button()
                    .look(button_look())
                    .data(format!("node={id}"), true)
                    .aria_label(label)
                    .aria_pressed(is_selected)
                    .aria_keyshortcuts("F2 Delete")
                    .on_click(move |event: ClickEvent| {
                        on_select.call((select_id.clone(), event.is_keyboard()));
                    })
                    .on_focus(move |_| {
                        if page::is_focus_visible() {
                            on_reveal.call(reveal_id.clone());
                        }
                    })
                    .on_key_down({
                        let on_remove = on_remove.clone();
                        let on_start_rename = on_start_rename.clone();
                        move |event: KeyDownEvent| {
                            let key = html::key_of(&event).to_string();
                            if is_remove_key(&key) {
                                prevent_default();
                                on_remove.call(keys_id.clone());
                                return;
                            }
                            if key == "F2" {
                                prevent_default();
                                on_start_rename.call(keys_id.clone());
                            }
                        }
                    })
                    .child(StepTile::new(step.clone()))
                    .child(
                        div()
                            .look(Look::new().flex().min_w_0().flex_1().flex_col())
                            .child(
                                div()
                                    .look(Look::new().flex().h_4().items_center().gap_1p5())
                                    .children(overlines.map(|text| {
                                        div()
                                            .id(text.clone())
                                            .look(own_overline_look.clone())
                                            .child(text)
                                    }))
                                    .child(
                                        StateMark::new()
                                            .when_some(step_run.clone(), |parent, step_run| {
                                                parent.step_run(step_run)
                                            }),
                                    ),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .truncate()
                                            .pr_6()
                                            .text_size(px(13.0))
                                            .line_height(rems(1.25))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(name.clone()),
                            ),
                    ),
            )
            .child(
                NodeMenu::new()
                    .name(name.clone())
                    .on_rename(move |_| on_start_rename.call(rename_id.clone()))
                    .on_duplicate(move |_| on_duplicate.call(duplicate_id.clone()))
                    .on_remove(move |_| on_remove.call(remove_id.clone())),
            )
            .into_any_element()
    }
}
