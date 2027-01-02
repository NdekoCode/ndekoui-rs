use gpui::{Empty, Role};
use ndekoui_gpui::icons::{CheckIcon, FileTextIcon, ReceiptIcon, UploadIcon, XIcon};
use ndekoui_gpui::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_presence_list, use_row_presence,
};
use ndekoui_gpui::prelude::*;

use crate::components::lib::motion_presets::row_presence_of;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::brand_tile::{BrandTile, BrandTileSize};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::{Fold, Swap};
use crate::components::ui::label::Label;
use crate::components::ui::switch::Switch;
use crate::components::ui::textarea::Textarea;
use crate::components::ui::toggle_group::{ToggleGroup, ToggleGroupItem};

use super::data::{AgentTool, INSTRUCTIONS_LIMIT, MODELS, ModelId, TOOLS};
use super::session::{BuilderAction, BuilderState, LiveFile, is_indexed, next_sample_file_of};

fn thumb_look() -> Look {
    Look::new()
        .bg(theme().card)
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.08)).blur_radius(px(2.0))])
        .ring(theme().hairline, theme().foreground.opacity(0.1))
        .dark(|look| {
            look.bg(theme().foreground.opacity(0.09))
                .ring_color(theme().foreground.opacity(0.15))
        })
}

fn model_group_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.04))
        .grid()
        .w_full()
        .grid_cols(2)
        .gap_1()
        .rounded(theme().radius_xl)
        .p_1()
        .at_container(px(576.0), |look| look.grid_cols(4))
}

fn model_item_look() -> Look {
    Look::new()
        .h_auto()
        .min_w_0()
        .justify_start()
        .gap_2()
        .rounded(theme().radius_lg)
        .px_2()
        .py_2()
        .text_left()
}

fn count_look() -> Look {
    Look::new()
        .text_xs()
        .line_height(rems(1.0))
        .tabular()
        .transition(Moves::COLORS, 200, Curve::Default)
}

fn tile_look() -> Look {
    Look::new()
        .keycap_3d()
        .text_color(theme().muted_foreground)
        .flex()
        .size_7()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .rounded(theme().radius_md)
}

fn progress_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.06))
        .mt_1()
        .h_1()
        .overflow_hidden()
        .rounded_full()
}

fn progress_fill_look() -> Look {
    Look::new()
        .bg(theme().primary)
        .h_full()
        .origin(0.0, 0.5)
        .rounded_full()
        .transition(Moves::MOVE, 500, Curve::OutStrong)
}

fn file_state_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .flex()
        .w(rems(4.5))
        .flex_shrink_0()
        .justify_end()
        .text_xs()
        .line_height(rems(1.0))
        .tabular()
}

const NEAR_LIMIT: usize = INSTRUCTIONS_LIMIT * 9 / 10;

fn count_tone_of(count: usize) -> Look {
    let is_near_limit = count >= NEAR_LIMIT;
    if is_near_limit {
        return Look::new().text_color(theme().warning_foreground);
    }
    Look::new().text_color(theme().muted_foreground)
}

fn fill_of(progress: u32) -> Look {
    let share = f64::from(progress) / 100.0;
    Look::new().scale_x(share as f32)
}

fn file_state_of(file: &LiveFile) -> String {
    if is_indexed(file) {
        return String::from("Indexed");
    }
    format!("{}%", file.progress)
}

fn pressed_quiet_of(is_pressed: bool) -> Look {
    if is_pressed {
        return Look::new().scale(0.94).bg(theme().foreground.opacity(0.07));
    }
    Look::new()
}

fn picked_model_of(next_values: &[String]) -> Option<ModelId> {
    let next_value = next_values.first()?;
    let model = MODELS
        .iter()
        .find(|candidate| candidate.id.value() == next_value.as_str())?;
    Some(model.id)
}

fn file_id_of(file: &LiveFile) -> &'static str {
    file.id
}

struct Section {
    key: Key,
    title: AnyElement,
    aside: Option<AnyElement>,
    children: Vec<AnyElement>,
}

component!(Section);

impl Section {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            title: Empty.into_any_element(),
            aside: None,
            children: Vec::new(),
        }
    }

    pub fn title(mut self, title: impl IntoElement) -> Self {
        self.title = title.into_any_element();
        self
    }

    pub fn aside(mut self, aside: impl IntoElement) -> Self {
        self.aside = Some(aside.into_any_element());
        self
    }
}

impl ParentElement for Section {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Section {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            title,
            aside,
            children,
            ..
        } = self;

        div()
            .look(Look::new().flex().flex_col().gap_2())
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .min_h_5()
                            .items_center()
                            .justify_between()
                            .gap_3(),
                    )
                    .child(title)
                    .children(aside),
            )
            .children(children)
    }
}

struct ToolTile {
    key: Key,
    tool: AgentTool,
}

component!(ToolTile);

impl ToolTile {
    #[track_caller]
    pub fn new(tool: AgentTool) -> Self {
        Self {
            key: Key::here(),
            tool,
        }
    }
}

impl RenderOnce for ToolTile {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { tool, .. } = self;

        if let Some(brand) = tool.brand {
            return BrandTile::new()
                .brand(brand)
                .size(BrandTileSize::Lg)
                .into_any_element();
        }
        div()
            .look(tile_look())
            .data("aria-hidden", true)
            .child(ReceiptIcon::new().look(Look::new().size_4()))
            .into_any_element()
    }
}

struct ToolRow {
    key: Key,
    tool: AgentTool,
    is_on: bool,
    on_action: EventHandler<BuilderAction>,
}

component!(ToolRow);

impl ToolRow {
    #[track_caller]
    pub fn new(tool: AgentTool) -> Self {
        Self {
            key: Key::here(),
            tool,
            is_on: false,
            on_action: Callback::new(|_| {}),
        }
    }

    pub fn is_on(mut self, is_on: bool) -> Self {
        self.is_on = is_on;
        self
    }

    pub fn on_action(mut self, on_action: impl Fn(BuilderAction) + 'static) -> Self {
        self.on_action = Callback::new(on_action);
        self
    }
}

impl RenderOnce for ToolRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            tool,
            is_on,
            on_action,
            ..
        } = self;

        let set_on = {
            let tool = tool.clone();
            move |is_on: bool| {
                on_action.call(BuilderAction::ToolSet { id: tool.id, is_on });
            }
        };

        div()
            .look(Look::new().flex().items_center().gap_3().py_2())
            .child(ToolTile::new(tool))
            .child(
                div()
                    .look(Look::new().flex().min_w_0().flex_1().flex_col().gap_0p5())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_size(px(13.0))
                                    .line_height(rems(1.25))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(tool.name),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(tool.allows),
                    ),
            )
            .child(
                Switch::new()
                    .checked(is_on)
                    .on_checked_change(set_on)
                    .aria_label(tool.name),
            )
    }
}

struct FileRow {
    key: Key,
    file: LiveFile,
    on_remove: EventHandler<&'static str>,
}

component!(FileRow);

impl FileRow {
    #[track_caller]
    pub fn new(file: LiveFile) -> Self {
        Self {
            key: Key::here(),
            file,
            on_remove: Callback::new(|_| {}),
        }
    }

    pub fn on_remove(mut self, on_remove: impl Fn(&'static str) + 'static) -> Self {
        self.on_remove = Callback::new(on_remove);
        self
    }
}

impl RenderOnce for FileRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            file, on_remove, ..
        } = self;

        let is_done = is_indexed(&file);
        let is_uploading = !is_done;
        let state_word = file_state_of(&file);
        let state_key = is_done.to_string();
        let fill = fill_of(file.progress);
        let progress_label = format!("Uploading {}", file.name);
        let remove_label = format!("Remove {}", file.name);
        let id = file.id;

        div()
            .look(Look::new().flex().items_center().gap_3().px_1().py_1p5())
            .child(
                div()
                    .look(tile_look())
                    .data("aria-hidden", true)
                    .child(FileTextIcon::new().look(Look::new().size_4())),
            )
            .child(
                div()
                    .look(Look::new().flex().min_w_0().flex_1().flex_col())
                    .child(
                        div()
                            .look(Look::new().flex().items_baseline().gap_2())
                            .child(
                                div()
                                    .look(Look::new().truncate().text_size(px(13.0)))
                                    .child(file.name),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .flex_shrink_0()
                                            .text_xs()
                                            .line_height(rems(1.0))
                                            .tabular(),
                                    )
                                    .child(file.size),
                            ),
                    )
                    .child(
                        Fold::new().open(is_uploading).child(
                            div()
                                .look(progress_look())
                                .role(Role::ProgressIndicator)
                                .aria_label(progress_label)
                                .aria_min_numeric_value(0f64)
                                .aria_max_numeric_value(100f64)
                                .aria_numeric_value((file.progress) as f64)
                                .child(div().look(cn([fill, progress_fill_look()]))),
                        ),
                    ),
            )
            .child(
                div()
                    .look(file_state_look())
                    .child(Swap::new().swap_key(state_key).content(move || {
                        div()
                            .look(Look::new().flex().items_center().gap_1())
                            .when(is_done, |parent| {
                                parent.child(
                                    CheckIcon::new().look(
                                        Look::new()
                                            .text_color(theme().success_foreground)
                                            .size_3p5(),
                                    ),
                                )
                            })
                            .child(state_word.clone())
                    })),
            )
            .child(
                Button::new()
                    .look(Look::new().text_color(theme().muted_foreground))
                    .r#type("button")
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::IconSm)
                    .aria_label(remove_label)
                    .on_click(move |_| on_remove.call(id))
                    .child(XIcon::new()),
            )
    }
}

struct FileItem {
    key: Key,
    file: LiveFile,
    presence: PresenceRow,
    motion: PresenceMotion,
    on_remove: EventHandler<&'static str>,
}

component!(FileItem);

impl FileItem {
    #[track_caller]
    pub fn new(file: LiveFile, presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            file,
            presence,
            motion,
            on_remove: Callback::new(|_| {}),
        }
    }

    pub fn on_remove(mut self, on_remove: impl Fn(&'static str) + 'static) -> Self {
        self.on_remove = Callback::new(on_remove);
        self
    }
}

impl RenderOnce for FileItem {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            file,
            presence,
            motion,
            on_remove,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        div()
            .look(cn([Look::new().overflow_hidden(), presence.look()]))
            .child(FileRow::new(file).on_remove(move |event| on_remove.call(event)))
            .carried(presence)
    }
}

pub struct Configure {
    key: Key,
    state: BuilderState,
    pressed: Option<&'static str>,
    on_action: EventHandler<BuilderAction>,
    on_add_file: EventHandler<()>,
}

component!(Configure);

#[allow(dead_code)]
impl Configure {
    #[track_caller]
    pub fn new(state: BuilderState) -> Self {
        Self {
            key: Key::here(),
            state,
            pressed: None,
            on_action: Callback::new(|_| {}),
            on_add_file: Callback::new(|_| {}),
        }
    }

    pub fn pressed(mut self, pressed: Option<&'static str>) -> Self {
        self.pressed = pressed;
        self
    }

    pub fn on_action(mut self, on_action: impl Fn(BuilderAction) + 'static) -> Self {
        self.on_action = Callback::new(on_action);
        self
    }

    pub fn on_add_file(mut self, on_add_file: impl Fn(()) + 'static) -> Self {
        self.on_add_file = Callback::new(on_add_file);
        self
    }
}

impl RenderOnce for Configure {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            state,
            pressed,
            on_action,
            on_add_file,
            ..
        } = self;

        let instructions_id = use_id(window, cx);
        let label_for = instructions_id.clone();
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let motion = row_presence_of(should_reduce_motion());
        let model_values = vec![state.model_id.value().to_string()];
        let count = state.instructions.chars().count();
        let own_count_look = cn([count_look(), count_tone_of(count)]);
        let has_no_files = state.files.is_empty();
        let next_file = next_sample_file_of(&state);
        let cannot_add_file = next_file.is_none();
        let list = use_presence_list(window, cx, &state.files, file_id_of, PresenceMode::Sync);
        let rows = list.rows();
        let is_add_pressed = pressed == Some("add-file");
        let add_look = cn([Look::new().self_start(), pressed_quiet_of(is_add_pressed)]);
        let tools = state.tools;
        let change_model = {
            let on_action = on_action.clone();
            move |next_values: Vec<String>| {
                let Some(picked) = picked_model_of(&next_values) else {
                    return;
                };
                on_action.call(BuilderAction::Model(picked));
            }
        };
        let remove_file = {
            let on_action = on_action.clone();
            move |id: &'static str| on_action.call(BuilderAction::FileRemoved(id))
        };

        div()
            .look(Look::new().flex().flex_col().gap_6())
            .child(
                Section::new()
                    .title(
                        div()
                            .look(
                                Look::new()
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child("Model")
                            .into_any_element(),
                    )
                    .aside(
                        Badge::new()
                            .variant(BadgeVariant::Secondary)
                            .child("Illustrative hints")
                            .into_any_element(),
                    )
                    .child(
                        ToggleGroup::new()
                            .look(model_group_look())
                            .aria_label("Model")
                            .value(model_values)
                            .on_value_change(change_model)
                            .travel(true)
                            .indicator_look(thumb_look())
                            .children(MODELS.iter().copied().map(|model| {
                                ToggleGroupItem::new()
                                    .key(model.name)
                                    .look(model_item_look())
                                    .value(model.id.value())
                                    .child(BrandTile::new().brand(model.brand))
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .flex()
                                                    .min_w_0()
                                                    .flex_col()
                                                    .line_height(relative(1.25)),
                                            )
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .text_color(theme().foreground)
                                                            .truncate()
                                                            .text_size(px(13.0)),
                                                    )
                                                    .child(model.name),
                                            )
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .text_color(theme().muted_foreground)
                                                            .truncate()
                                                            .text_size(px(11.0))
                                                            .font_weight(FontWeight::NORMAL),
                                                    )
                                                    .child(model.hint),
                                            ),
                                    )
                            })),
                    ),
            )
            .child(
                Section::new()
                    .title(
                        Label::new()
                            .r#for(label_for)
                            .child("Instructions")
                            .into_any_element(),
                    )
                    .aside(
                        div()
                            .look(own_count_look)
                            .child(format!("{count} of {INSTRUCTIONS_LIMIT} characters"))
                            .into_any_element(),
                    )
                    .child(
                        Textarea::new()
                            .look(Look::new().min_h_24())
                            .id(instructions_id)
                            .maxlength(INSTRUCTIONS_LIMIT)
                            .value(state.instructions.clone())
                            .on_value_change({
                                let on_action = on_action.clone();
                                move |text: String| on_action.call(BuilderAction::Instructed(text))
                            }),
                    ),
            )
            .child(
                Section::new()
                    .title(
                        div()
                            .look(
                                Look::new()
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child("What it may use")
                            .into_any_element(),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().flex_col())
                            .role(Role::List)
                            .children(TOOLS.iter().copied().map(|tool| {
                                ToolRow::new(tool)
                                    .key(tool.name)
                                    .is_on(tools.is_on(tool.id))
                                    .on_action({
                                        let on_action = on_action.clone();
                                        move |event| on_action.call(event)
                                    })
                            })),
                    ),
            )
            .child(
                Section::new()
                    .title(
                        div()
                            .look(
                                Look::new()
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child("Knowledge")
                            .into_any_element(),
                    )
                    .when(has_no_files, |parent| {
                        parent.child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .text_size(px(13.0)),
                                )
                                .child(
                                    "No file yet. The agent answers from its instructions alone.",
                                ),
                        )
                    })
                    .child(
                        div()
                            .look(Look::new().mx_neg_1().flex().flex_col())
                            .role(Role::List)
                            .children(rows.into_iter().map(|row| {
                                FileItem::new(row.item, row.presence, motion)
                                    .key(row.key)
                                    .on_remove(remove_file.clone())
                            })),
                    )
                    .child(
                        Button::new()
                            .look(add_look)
                            .r#type("button")
                            .variant(ButtonVariant::Outline)
                            .size(ButtonSize::Sm)
                            .disabled(cannot_add_file)
                            .on_click(move |_| on_add_file.call(()))
                            .child(UploadIcon::new())
                            .child("Add a sample file"),
                    ),
            )
    }
}
