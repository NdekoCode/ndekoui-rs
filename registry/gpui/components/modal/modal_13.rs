use std::borrow::Cow;

use gpui::{Empty, Role};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::icons::{
    CircleCheckIcon, ClockIcon, CreditCardIcon, DownloadIcon, FolderIcon, LayersIcon,
    RotateCcwIcon, Trash2Icon, UsersIcon,
};
use ndekoui_gpui::motion::use_presence;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;
use ndekoui_gpui::{control, html};

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chip::Chip;
use crate::components::ui::input::Input;

use super::parts::action_button::{ActionButton, ActionLabels, ActionState, use_timed_action};
use super::parts::modal_frame::{
    ModalCloseButton, ModalDescription, ModalFooter, ModalHeader, ModalPreview, ModalSize,
    ModalTitle,
};
use super::parts::motion::row_variants_of;
use super::parts::people::WORKSPACE_NAME;
use super::parts::swap::Swap;

struct Consequence {
    id: &'static str,
    glyph: fn(Look) -> AnyElement,
    text: &'static str,
}

fn folder_glyph(look: Look) -> AnyElement {
    FolderIcon::new().look(look).into_any_element()
}

fn users_glyph(look: Look) -> AnyElement {
    UsersIcon::new().look(look).into_any_element()
}

fn clock_glyph(look: Look) -> AnyElement {
    ClockIcon::new().look(look).into_any_element()
}

fn credit_card_glyph(look: Look) -> AnyElement {
    CreditCardIcon::new().look(look).into_any_element()
}

const CONSEQUENCES: [Consequence; 4] = [
    Consequence {
        id: "projects",
        glyph: folder_glyph,
        text: "12 projects and their 1,240 tasks are deleted",
    },
    Consequence {
        id: "members",
        glyph: users_glyph,
        text: "18 members lose access at once",
    },
    Consequence {
        id: "time",
        glyph: clock_glyph,
        text: "Time logs, timesheets and reports are erased",
    },
    Consequence {
        id: "billing",
        glyph: credit_card_glyph,
        text: "The Team plan stops at the end of the billing period",
    },
];

const DELETE_LABELS: ActionLabels = ActionLabels {
    idle: Cow::Borrowed("Delete workspace"),
    working: Cow::Borrowed("Deleting"),
    done: Cow::Borrowed("Deleted"),
};

const EXPORT_LABELS: ActionLabels = ActionLabels {
    idle: Cow::Borrowed("Export the data first"),
    working: Cow::Borrowed("Preparing the export"),
    done: Cow::Borrowed("Export sent by e-mail"),
};

fn workspace_gem_look() -> Look {
    Look::new().var("gem", theme().primary)
}

fn consequence_glyph_look() -> Look {
    Look::new()
        .text_color(theme().destructive_ink.opacity(0.8))
        .mt_0p5()
        .size_4()
        .flex_shrink_0()
}

fn shown_state_of(state: ActionState, is_deleted: bool) -> ActionState {
    if is_deleted {
        return ActionState::Done;
    }
    state
}

struct WorkspaceCard {
    key: Key,
}

component!(WorkspaceCard);

impl WorkspaceCard {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for WorkspaceCard {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(
                Look::new()
                    .bg(theme().card)
                    .ring(theme().hairline, theme().border)
                    .flex()
                    .items_center()
                    .gap_3()
                    .rounded(theme().radius_xl)
                    .p_3()
                    .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04))
                        .blur_radius(px(2.0))]),
            )
            .child(
                div()
                    .look(cn([
                        workspace_gem_look(),
                        Look::new()
                            .using(|look, vars| {
                                look.gem_plate(vars.color_or("gem", vars.current()))
                            })
                            .flex()
                            .size_10()
                            .flex_shrink_0()
                            .items_center()
                            .justify_center()
                            .rounded(theme().radius_lg),
                    ]))
                    .child(
                        LayersIcon::new()
                            .look(Look::new().size_5())
                            .stroke_width(2.0),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().min_w_0().flex_col().gap_0p5())
                    .child(
                        div()
                            .look(Look::new().flex().items_center().gap_2())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .truncate()
                                            .text_sm()
                                            .line_height(rems(1.25))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(WORKSPACE_NAME),
                            )
                            .child(Chip::new().color(theme().primary).child("Team plan")),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .truncate()
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .tabular(),
                            )
                            .child("18 members · 12 projects · since March 2024"),
                    ),
            )
    }
}

struct ConsequenceList {
    key: Key,
}

component!(ConsequenceList);

impl ConsequenceList {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for ConsequenceList {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(
                Look::new()
                    .bg(theme().destructive.opacity(0.05))
                    .flex()
                    .flex_col()
                    .gap_2p5()
                    .rounded(theme().radius_xl)
                    .p_3p5(),
            )
            .role(Role::List)
            .aria_label("What deleting does")
            .children(CONSEQUENCES.iter().map(|consequence| {
                div()
                    .id(consequence.id)
                    .look(
                        Look::new()
                            .flex()
                            .items_start()
                            .gap_2p5()
                            .text_size(px(13.0)),
                    )
                    .child((consequence.glyph)(consequence_glyph_look()))
                    .child(consequence.text)
            }))
    }
}

struct DeleteWorkspaceContent {
    key: Key,
}

component!(DeleteWorkspaceContent);

impl DeleteWorkspaceContent {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for DeleteWorkspaceContent {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let typed_name = use_signal(window, cx, String::new);
        let is_deleted = use_signal(window, cx, || false);
        let deletion = use_timed_action(window, cx);
        let exporting = use_timed_action(window, cx);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let row_variants = row_variants_of(should_reduce_motion());
        let field_id = use_id(window, cx);
        let is_match = typed_name.read().trim() == WORKSPACE_NAME;
        let match_key = is_match.to_string();
        let is_idle = deletion.state() == ActionState::Idle;
        let is_delete_disabled = is_idle && !is_match;
        let is_locked = deletion.is_busy() || is_deleted();
        let shown_state = shown_state_of(deletion.state(), is_deleted());
        let deleted = use_presence(window, cx, is_deleted(), row_variants);
        let change_typed_name = {
            let typed_name = typed_name.clone();
            move |value: String| typed_name.set(value)
        };
        let mark_deleted = {
            let is_deleted = is_deleted.clone();
            move || is_deleted.set(true)
        };
        let delete_workspace = {
            let is_deleted = is_deleted.clone();
            let is_match = is_match.clone();
            move |_: FormEvent| {
                prevent_default();
                let is_still_there = !*is_deleted.peek();
                let can_delete = is_match && is_still_there;
                if !can_delete {
                    return;
                }
                deletion.run(mark_deleted);
            }
        };
        let export_data = {
            let exporting = exporting.clone();
            move |_| exporting.run(|| {})
        };
        let restore = {
            let typed_name = typed_name.clone();
            move |_| {
                is_deleted.set(false);
                typed_name.set(String::new());
            }
        };
        let title = format!("Delete the {WORKSPACE_NAME} workspace");
        let deleted_text = format!(
            "{WORKSPACE_NAME} is deleted. It stays restorable from Settings until 5 December"
        );
        control::form(
            delete_workspace,
            div()
                .look(Look::new().flex().flex_col().gap_4())
                .child(
                    ModalHeader::new()
                        .child(ModalTitle::new().child(title))
                        .child(
                            ModalDescription::new()
                                .child(
                                    "It goes for everyone in it. Owners can restore it for 30 days, then it is gone for good",
                                ),
                        ),
                )
                .child(WorkspaceCard::new())
                .child(ConsequenceList::new())
                .child(
                    ActionButton::new(exporting.state(), EXPORT_LABELS)
                        .look(Look::new().ml_neg_1().self_start().px_1())
                        .r#type("button")
                        .variant(ButtonVariant::Link)
                        .size(ButtonSize::Sm)
                        .idle_icon(|| DownloadIcon::new().into_any_element())
                        .on_click(export_data),
                )
                .child(
                    div()
                        .look(Look::new().flex().flex_col().gap_1p5())
                        .child(
                            html::label()
                                .look(Look::new().text_size(px(13.0)))
                                .r#for(field_id.clone())
                                .child("Type ")
                                .child(
                                    div()
                                        .look(Look::new().font_weight(FontWeight::MEDIUM))
                                        .child(WORKSPACE_NAME),
                                )
                                .child(" to confirm"),
                        )
                        .child(
                            div()
                                .look(Look::new().relative())
                                .child(
                                    Input::new()
                                        .look(Look::new().pr_9())
                                        .id(field_id)
                                        .value(typed_name.to_string())
                                        .disabled(is_locked)
                                        .placeholder(WORKSPACE_NAME)
                                        .on_value_change(change_typed_name),
                                )
                                .child(
                                    Swap::new()
                                        .look(
                                            Look::new()
                                                .pointer_events_none()
                                                .absolute()
                                                .top_1_2()
                                                .right_2p5()
                                                .translate_y(relative(-0.5)),
                                        )
                                        .swap_key(match_key)
                                        .content(move || {
                                            if is_match {
                                                CircleCheckIcon::new()
                                                    .look(
                                                        Look::new().text_color(theme().success_foreground).size_4(),
                                                    )
                                                    .into_any_element()
                                            } else {
                                                Empty.into_any_element()
                                            }
                                        }),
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
                                .child("The name is case sensitive"),
                        ),
                )
                .when(
                    deleted.is_mounted(),
                    |parent| {
                        parent
                            .child(
                                div()
                                    .look(deleted.look())
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .bg(theme().foreground.opacity(0.03))
                                                    .flex()
                                                    .items_center()
                                                    .gap_3()
                                                    .rounded(theme().radius_xl)
                                                    .p_3(),
                                            )
                                            .child(
                                                div()
                                                    .look(Look::new().min_w_0().flex_1().text_size(px(13.0)))
                                                    .child(deleted_text),
                                            )
                                            .child(
                                                Button::new()
                                                    .variant(ButtonVariant::Outline)
                                                    .size(ButtonSize::Sm)
                                                    .on_click(restore)
                                                    .child(RotateCcwIcon::new())
                                                    .child("Restore"),
                                            ),
                                    )
                                    .carried(deleted),
                            )
                    },
                )
                .child(
                    ModalFooter::new()
                        .child(
                            ModalCloseButton::new()
                                .r#type("button")
                                .variant(ButtonVariant::Ghost)
                                .child("Cancel"),
                        )
                        .child(
                            ActionButton::new(shown_state, DELETE_LABELS)
                                .r#type("submit")
                                .variant(ButtonVariant::Destructive)
                                .idle_icon(|| Trash2Icon::new().into_any_element())
                                .disabled(is_delete_disabled),
                        ),
                ),
        )
    }
}

fn delete_workspace(_: ()) -> AnyElement {
    DeleteWorkspaceContent::new().into_any_element()
}

pub struct Modal13 {
    key: Key,
}

component!(Modal13);
ndekoui_gpui::default_new!(Modal13);

#[allow(dead_code)]
impl Modal13 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Modal13 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        ModalPreview::new(delete_workspace)
            .trigger_label("Open delete workspace")
            .size(ModalSize::Md)
    }
}
