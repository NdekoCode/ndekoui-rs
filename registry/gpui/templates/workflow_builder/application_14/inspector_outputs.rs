use gpui::{FocusHandle, Role};
use ndekoui_gpui::icons::{PlusIcon, Trash2Icon};
use ndekoui_gpui::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_presence_list, use_row_presence,
};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::{control, html};

use crate::components::lib::motion_presets::row_presence_of;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::input::Input;
use crate::components::ui::label::label_recipe;

use super::model::{BRANCH_MIN_OUTPUTS, BranchOutput, BranchStep};

fn add_output_look() -> Look {
    Look::new()
        .hairline_border()
        .text_color(theme().muted_foreground)
        .border_color(theme().foreground.opacity(0.2))
        .flex()
        .h_8()
        .w_full()
        .cursor_pointer()
        .items_center()
        .justify_center()
        .gap_1p5()
        .rounded(theme().radius_md)
        .border_dashed()
        .text_size(px(13.0))
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| {
            look.border_color(theme().foreground.opacity(0.35))
                .text_color(theme().foreground)
        })
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
        .active(|look| look.scale(0.97))
}

fn output_id_of(output: &BranchOutput) -> String {
    output.id.clone()
}

fn live_output_of(outputs: &[BranchOutput], kept: &BranchOutput) -> BranchOutput {
    let found = outputs.iter().find(|output| output.id == kept.id);
    let shown = found.unwrap_or(kept);
    shown.clone()
}

fn rank_of(outputs: &[BranchOutput], id: &str, kept: usize) -> usize {
    let found = outputs.iter().position(|output| output.id == id);
    let Some(index) = found else {
        return kept;
    };
    index + 1
}

fn focus_node(node: FocusHandle) {
    spawn(async move {
        control::focus(&node);
    });
}

struct OutputRow {
    key: Key,
    output: BranchOutput,
    rank: usize,
    can_remove: bool,
    on_rename: EventHandler<(String, String)>,
    on_remove: EventHandler<String>,
    presence: PresenceRow,
    motion: PresenceMotion,
}

component!(OutputRow);

impl OutputRow {
    #[track_caller]
    pub fn new(output: BranchOutput, presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            output,
            rank: 0,
            can_remove: false,
            on_rename: Callback::new(|_| {}),
            on_remove: Callback::new(|_| {}),
            presence,
            motion,
        }
    }

    pub fn rank(mut self, rank: usize) -> Self {
        self.rank = rank;
        self
    }

    pub fn can_remove(mut self, can_remove: bool) -> Self {
        self.can_remove = can_remove;
        self
    }

    pub fn on_rename(mut self, on_rename: impl Fn((String, String)) + 'static) -> Self {
        self.on_rename = Callback::new(on_rename);
        self
    }

    pub fn on_remove(mut self, on_remove: impl Fn(String) + 'static) -> Self {
        self.on_remove = Callback::new(on_remove);
        self
    }
}

impl RenderOnce for OutputRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            output,
            rank,
            can_remove,
            on_rename,
            on_remove,
            presence,
            motion,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        let rename_id = output.id.clone();
        let remove_id = output.id.clone();
        let name_label = format!("Name of output {rank}");
        let remove_label = format!("Remove the output {}", output.label);
        div()
            .look(cn([
                Look::new().mx_neg_1().overflow_hidden().px_1(),
                presence.look(),
            ]))
            .child(
                div()
                    .look(Look::new().flex().items_center().gap_1p5().py_1())
                    .child(
                        Input::new()
                            .value(output.label.clone())
                            .aria_label(name_label)
                            .on_value_change(move |label: String| {
                                on_rename.call((rename_id.clone(), label))
                            }),
                    )
                    .child(
                        Button::new()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .flex_shrink_0(),
                            )
                            .r#type("button")
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::IconSm)
                            .aria_label(remove_label)
                            .disabled(!can_remove)
                            .on_click(move |_| on_remove.call(remove_id.clone()))
                            .child(Trash2Icon::new()),
                    ),
            )
            .carried(presence)
    }
}

pub struct BranchFields {
    key: Key,
    step: BranchStep,
    on_add: EventHandler<()>,
    on_rename: EventHandler<(String, String)>,
    on_remove: EventHandler<String>,
}

component!(BranchFields);

#[allow(dead_code)]
impl BranchFields {
    #[track_caller]
    pub fn new(step: BranchStep) -> Self {
        Self {
            key: Key::here(),
            step,
            on_add: Callback::new(|_| {}),
            on_rename: Callback::new(|_| {}),
            on_remove: Callback::new(|_| {}),
        }
    }

    pub fn on_add(mut self, on_add: impl Fn(()) + 'static) -> Self {
        self.on_add = Callback::new(on_add);
        self
    }

    pub fn on_rename(mut self, on_rename: impl Fn((String, String)) + 'static) -> Self {
        self.on_rename = Callback::new(on_rename);
        self
    }

    pub fn on_remove(mut self, on_remove: impl Fn(String) + 'static) -> Self {
        self.on_remove = Callback::new(on_remove);
        self
    }
}

impl RenderOnce for BranchFields {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            step,
            on_add,
            on_rename,
            on_remove,
            ..
        } = self;

        let add_node = use_signal(window, cx, || None::<FocusHandle>);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let motion = row_presence_of(should_reduce_motion());
        let can_remove = step.outputs.len() > BRANCH_MIN_OUTPUTS;
        let list = use_presence_list(window, cx, &step.outputs, output_id_of, PresenceMode::Sync);
        let rows = list.rows();
        let outputs = step.outputs;
        let remove = {
            let add_node = add_node.clone();
            move |output_id: String| {
                on_remove.call(output_id);
                if let Some(node) = add_node() {
                    focus_node(node);
                }
            }
        };
        div()
            .look(Look::new().flex().flex_col().gap_2())
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_0p5())
                    .child(div().look(label_recipe()).child("Outputs"))
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(
                                "A run takes the output named like its topic, or the last one. A branch keeps at least two",
                            ),
                    ),
            )
            .child(
                div()
                    .look(Look::new().my_neg_1().flex().flex_col())
                    .role(Role::List)
                    .children(
                        rows
                            .into_iter()
                            .enumerate()
                            .map(|(index, row)| {
                                OutputRow::new(
                                        live_output_of(&outputs, &row.item),
                                        row.presence,
                                        motion,
                                    )
                                    .key(row.key.clone())
                                    .rank(rank_of(&outputs, &row.key, index + 1))
                                    .can_remove(can_remove)
                                    .on_rename({
                                        let on_rename = on_rename.clone();
                                        move |event| on_rename.call(event)
                                    })
                                    .on_remove(remove.clone())
                            }),
                    ),
            )
            .child(
                html::button()
                    .look(add_output_look())
                    .on_mounted(move |event| add_node.set(Some(event)))
                    .on_click(move |_| on_add.call(()))
                    .child(PlusIcon::new().look(Look::new().size_3p5()))
                    .child("Add an output"),
            )
    }
}
