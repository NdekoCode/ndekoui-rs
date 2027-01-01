use gpui::{Empty, FocusHandle, KeyDownEvent, Role};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::html::WebKey;
use ndekoui_gpui::icons::{EllipsisIcon, PencilIcon, TrashIcon};
use ndekoui_gpui::position::Align;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;
use ndekoui_gpui::{control, html, page};

use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuItemVariant,
    DropdownMenuSeparator, DropdownMenuTrigger,
};
use crate::components::ui::textarea::Textarea;

use super::parts::comment_model::{CommentItem, comment_of};
use super::parts::comment_parts::{CommentBlock, CommentText, text_action_look};
use super::parts::motion_parts::Swap;
use super::parts::people::CURRENT_USER_ID;
use super::parts::time::NOW;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Mode {
    Reading,
    Editing,
    Deleted,
}

fn context() -> CommentItem {
    comment_of(
        "e1",
        "mei",
        "2026-11-05T09:48:00",
        "Which date does the file name use, the start of the range or the day of the export?",
    )
}

fn mine() -> CommentItem {
    comment_of(
        "e2",
        CURRENT_USER_ID,
        "2026-11-05T10:20:00",
        "The day of the export, so two exports of the same range never overwrite each other.",
    )
}

fn is_save_key(event: &KeyDownEvent) -> bool {
    let modifiers = event.keystroke.modifiers;
    let is_command = modifiers.platform || modifiers.control;
    let is_enter = html::key_of(&event) == WebKey::Enter;
    is_command && is_enter
}

fn edited_mark_of(comment: &CommentItem) -> String {
    if comment.edited_at.is_none() {
        return "original".to_string();
    }
    "edited".to_string()
}

fn focus_mounted(event: FocusHandle) {
    spawn(async move {
        control::focus(&event);
    });
}

struct EditForm {
    key: Key,
    initial_body: String,
    on_save: EventHandler<String>,
    on_cancel: EventHandler<()>,
}

component!(EditForm);

impl EditForm {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            initial_body: String::new(),
            on_save: Callback::new(|_| {}),
            on_cancel: Callback::new(|_| {}),
        }
    }

    pub fn initial_body(mut self, initial_body: impl Into<String>) -> Self {
        self.initial_body = initial_body.into();
        self
    }

    pub fn on_save(mut self, on_save: impl Fn(String) + 'static) -> Self {
        self.on_save = Callback::new(on_save);
        self
    }

    pub fn on_cancel(mut self, on_cancel: impl Fn(()) + 'static) -> Self {
        self.on_cancel = Callback::new(on_cancel);
        self
    }
}

impl RenderOnce for EditForm {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            initial_body,
            on_save,
            on_cancel,
            ..
        } = self;

        let first_body = initial_body.clone();
        let draft = use_signal(window, cx, move || first_body);
        let trimmed = draft.read().trim().to_string();
        let has_text = !trimmed.is_empty();
        let is_changed = trimmed != initial_body;
        let can_save = has_text && is_changed;
        let save = {
            let can_save = can_save.clone();
            move || {
                if !can_save {
                    return;
                }
                on_save.call(trimmed.clone());
            }
        };
        let submit = save.clone();
        let handle_submit = move |_: FormEvent| {
            prevent_default();
            submit();
        };
        let handle_key_down = {
            let on_cancel = on_cancel.clone();
            move |event: KeyDownEvent| {
                if is_save_key(&event) {
                    prevent_default();
                    save();
                    return;
                }
                if html::key_of(&event) == WebKey::Escape {
                    prevent_default();
                    on_cancel.call(());
                }
            }
        };
        control::form(
            handle_submit,
            div()
                .look(Look::new().mt_1().flex().flex_col().gap_2())
                .child(
                    Textarea::new()
                        .look(Look::new().min_h_16())
                        .value(draft())
                        .on_value_change(move |text: String| draft.set(text))
                        .on_key_down(handle_key_down)
                        .on_focus(move |_| {
                            caret_at_end_script();
                        })
                        .on_mounted(focus_mounted)
                        .aria_label("Edit your comment"),
                )
                .child(
                    div()
                        .look(Look::new().flex().items_center().justify_end().gap_2())
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .mr_auto()
                                        .text_xs()
                                        .line_height(rems(1.0)),
                                )
                                .child("Escape to cancel"),
                        )
                        .child(
                            Button::new()
                                .r#type("button")
                                .variant(ButtonVariant::Ghost)
                                .size(ButtonSize::Sm)
                                .on_click(move |_| on_cancel.call(()))
                                .child("Cancel"),
                        )
                        .child(
                            Button::new()
                                .r#type("submit")
                                .size(ButtonSize::Sm)
                                .disabled(!can_save)
                                .child("Save"),
                        ),
                ),
        )
    }
}

struct CommentActions {
    key: Key,
    on_edit: EventHandler<()>,
    on_delete: EventHandler<()>,
}

component!(CommentActions);

impl CommentActions {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            on_edit: Callback::new(|_| {}),
            on_delete: Callback::new(|_| {}),
        }
    }

    pub fn on_edit(mut self, on_edit: impl Fn(()) + 'static) -> Self {
        self.on_edit = Callback::new(on_edit);
        self
    }

    pub fn on_delete(mut self, on_delete: impl Fn(()) + 'static) -> Self {
        self.on_delete = Callback::new(on_delete);
        self
    }
}

impl RenderOnce for CommentActions {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            on_edit, on_delete, ..
        } = self;

        let trigger_variants = button_variants(ButtonVariant::Ghost, ButtonSize::IconSm);
        let trigger_look = cn([
            trigger_variants,
            Look::new().text_color(theme().muted_foreground),
        ]);
        DropdownMenu::new()
            .child(
                DropdownMenuTrigger::new()
                    .look(trigger_look)
                    .aria_label("Comment actions")
                    .data("comment-actions", true)
                    .child(EllipsisIcon::new()),
            )
            .child(
                DropdownMenuContent::new()
                    .look(Look::new().w_40())
                    .align(Align::End)
                    .child(
                        DropdownMenuItem::new()
                            .on_click(move |_| on_edit.call(()))
                            .child(PencilIcon::new())
                            .child("Edit"),
                    )
                    .child(DropdownMenuSeparator::new())
                    .child(
                        DropdownMenuItem::new()
                            .variant(DropdownMenuItemVariant::Destructive)
                            .on_click(move |_| on_delete.call(()))
                            .child(TrashIcon::new())
                            .child("Delete"),
                    ),
            )
    }
}

pub struct Comment04 {
    key: Key,
}

component!(Comment04);
ndekoui_gpui::default_new!(Comment04);

#[allow(dead_code)]
impl Comment04 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Comment04 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let comment = use_signal(window, cx, mine);
        let mode = use_signal(window, cx, || Mode::Reading);
        let current = comment();
        let is_edited = current.edited_at.is_some();
        let edited_key = edited_mark_of(&current);
        let current_mode = mode();
        let is_deleted = current_mode == Mode::Deleted;
        let is_editing = current_mode == Mode::Editing;
        let body = current.body.clone();
        let back_to_reading = {
            let mode = mode.clone();
            move || {
                mode.set(Mode::Reading);
                focus_actions_script();
            }
        };
        let save = {
            let back_to_reading = back_to_reading.clone();
            move |body: String| {
                let mut edited = comment.write();
                edited.body = body;
                edited.edited_at = Some(NOW);
                drop(edited);
                back_to_reading();
            }
        };
        div()
            .look(Look::new().w_full().max_w(rems(28.0)))
            .role(Role::Region)
            .aria_label("Comments")
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_4())
                    .role(Role::List)
                    .child(div().child(CommentBlock::new(context())))
                    .child(div().child(AnimatedSize::new().map(|parent| {
                        if is_deleted {
                            return parent.child(
                                div()
                                    .look(
                                        Look::new()
                                            .bg(theme().foreground.opacity(0.03))
                                            .flex()
                                            .min_h_10()
                                            .items_center()
                                            .justify_between()
                                            .gap_3()
                                            .rounded(theme().radius_lg)
                                            .pl_3()
                                            .pr_1p5(),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .text_size(px(13.0)),
                                            )
                                            .child("You deleted your comment"),
                                    )
                                    .child(
                                        html::button()
                                            .look(text_action_look())
                                            .on_click(move |_| back_to_reading())
                                            .on_mounted(focus_mounted)
                                            .child("Undo"),
                                    ),
                            );
                        }
                        parent.child(
                            CommentBlock::new(current.clone())
                                .meta(
                                    Swap::new()
                                        .look(
                                            Look::new()
                                                .text_color(theme().muted_foreground)
                                                .text_xs()
                                                .line_height(rems(1.0)),
                                        )
                                        .swap_key(edited_key)
                                        .content(move || {
                                            if is_edited {
                                                div().child("(edited)").into_any_element()
                                            } else {
                                                Empty.into_any_element()
                                            }
                                        })
                                        .into_any_element(),
                                )
                                .actions(
                                    CommentActions::new()
                                        .on_edit({
                                            let mode = mode.clone();
                                            move |_| mode.set(Mode::Editing)
                                        })
                                        .on_delete(move |_| mode.set(Mode::Deleted))
                                        .into_any_element(),
                                )
                                .map(|parent| {
                                    if is_editing {
                                        return parent.child(
                                            EditForm::new()
                                                .initial_body(body)
                                                .on_save(save)
                                                .on_cancel(move |_| back_to_reading()),
                                        );
                                    }
                                    parent.child(CommentText::new().body(body))
                                }),
                        )
                    }))),
            )
    }
}

pub(super) fn caret_at_end_script() {
    page::caret_at_end_of_active();
}

pub(super) fn focus_actions_script() {
    page::focus_on("[data-comment-actions]");
}
