use gpui::{Empty, Role};
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{ChevronDownIcon, FileTextIcon, PaperclipIcon, TextQuoteIcon, XIcon};
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::chat_prompt_input::{
    PromptInput, PromptInputActions, PromptInputSubmit, PromptInputTextarea,
};
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuCheckboxItem, DropdownMenuContent, DropdownMenuRadioGroup,
    DropdownMenuRadioItem, DropdownMenuTrigger,
};

use super::data::MODELS;
use super::model::Studio;

fn tag_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.06))
        .flex()
        .min_w_0()
        .items_center()
        .gap_1p5()
        .rounded(theme().radius_md)
        .py_1()
        .pl_2()
        .pr_1()
        .text_xs()
        .line_height(rems(1.0))
        .svg_look(|look| look.size_3p5().flex_shrink_0())
}

fn tag_close_look() -> Look {
    Look::new()
        .flex()
        .size_5()
        .flex_shrink_0()
        .cursor_pointer()
        .items_center()
        .justify_center()
        .rounded_full()
        .hover(|look| look.bg(theme().foreground.opacity(0.1)))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
        .svg_look(|look| look.size_3())
}

struct ModelMenu {
    key: Key,
    studio: Signal<Studio>,
}

component!(ModelMenu);

impl ModelMenu {
    #[track_caller]
    pub fn new(studio: Signal<Studio>) -> Self {
        Self {
            key: Key::here(),
            studio,
        }
    }
}

impl RenderOnce for ModelMenu {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { studio, .. } = self;

        let studio = studio;
        let model = studio.read().model();
        let look = button_variants(ButtonVariant::Ghost, ButtonSize::Sm);
        DropdownMenu::new()
            .child(
                DropdownMenuTrigger::new()
                    .look(cn([look, Look::new().min_w_0()]))
                    .aria_label(format!("Model: {}", model.name))
                    .child(div().look(Look::new().truncate()).child(model.name))
                    .child(ChevronDownIcon::new()),
            )
            .child(
                DropdownMenuContent::new().look(Look::new().w_64()).child(
                    DropdownMenuRadioGroup::new()
                        .value(model.id)
                        .on_value_change(move |id: String| studio.write().change_model(&id))
                        .children(MODELS.iter().map(|candidate| {
                            DropdownMenuRadioItem::new()
                                .key(candidate.id)
                                .look(Look::new().h_auto().py_1p5())
                                .value(candidate.id)
                                .close_on_click(true)
                                .child(
                                    div()
                                        .look(Look::new().flex().min_w_0().flex_col())
                                        .child(div().child(candidate.name))
                                        .child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .text_color(theme().muted_foreground)
                                                        .text_xs()
                                                        .line_height(rems(1.0)),
                                                )
                                                .child(candidate.note),
                                        ),
                                )
                        })),
                ),
            )
    }
}

struct FileMenu {
    key: Key,
    studio: Signal<Studio>,
}

component!(FileMenu);

impl FileMenu {
    #[track_caller]
    pub fn new(studio: Signal<Studio>) -> Self {
        Self {
            key: Key::here(),
            studio,
        }
    }
}

impl RenderOnce for FileMenu {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { studio, .. } = self;

        let studio = studio;
        let rows = studio.read().file_rows();
        let look = button_variants(ButtonVariant::Ghost, ButtonSize::IconSm);
        DropdownMenu::new()
            .child(
                DropdownMenuTrigger::new()
                    .look(look)
                    .aria_label("Attach project files")
                    .child(PaperclipIcon::new()),
            )
            .child(
                DropdownMenuContent::new()
                    .look(Look::new().w(rems(15.0)))
                    .children(rows.into_iter().map(|row| {
                        DropdownMenuCheckboxItem::new()
                            .key(row.file.id.to_string())
                            .checked(row.is_attached)
                            .on_checked_change({
                                let row = row.clone();
                                let studio = studio.clone();
                                move |_: bool| studio.write().toggle_file(row.file.id)
                            })
                            .child(row.file.name)
                    })),
            )
    }
}

struct Attachments {
    key: Key,
    studio: Signal<Studio>,
}

component!(Attachments);

impl Attachments {
    #[track_caller]
    pub fn new(studio: Signal<Studio>) -> Self {
        Self {
            key: Key::here(),
            studio,
        }
    }
}

impl RenderOnce for Attachments {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { studio, .. } = self;

        let studio = studio;
        let quote = studio.read().quote.clone();
        let files = studio.read().attached_files();
        let is_empty = quote.is_none() && files.is_empty();
        if is_empty {
            return Empty.into_any_element();
        }
        div()
            .look(Look::new().flex().flex_wrap().gap_1p5().px_1().pb_1())
            .role(Role::List)
            .aria_label("Sent with your message")
            .when_some(quote, |parent, quote| {
                parent.child(
                    div()
                        .look(tag_look())
                        .child(TextQuoteIcon::new())
                        .child(div().look(Look::new().max_w_56().truncate()).child(quote))
                        .child(
                            html::button()
                                .look(tag_close_look())
                                .aria_label("Remove the passage")
                                .on_click({
                                    let studio = studio.clone();
                                    move |_| studio.write().quote = None
                                })
                                .child(XIcon::new()),
                        ),
                )
            })
            .children(files.into_iter().map(|file| {
                div()
                    .id(file.id.to_string())
                    .look(tag_look())
                    .child(FileTextIcon::new())
                    .child(div().look(Look::new().truncate()).child(file.name))
                    .child(
                        html::button()
                            .look(tag_close_look())
                            .aria_label(format!("Remove {}", file.name))
                            .on_click({
                                let studio = studio.clone();
                                move |_| studio.write().toggle_file(file.id)
                            })
                            .child(XIcon::new()),
                    )
            }))
            .into_any_element()
    }
}

pub struct Composer {
    key: Key,
    studio: Signal<Studio>,
}

component!(Composer);

#[allow(dead_code)]
impl Composer {
    #[track_caller]
    pub fn new(studio: Signal<Studio>) -> Self {
        Self {
            key: Key::here(),
            studio,
        }
    }
}

impl RenderOnce for Composer {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { studio, .. } = self;

        let studio = studio;
        let draft = studio.read().draft.clone();
        let is_streaming = studio.read().is_streaming();
        let can_send = studio.read().can_send();
        div()
            .look(
                Look::new()
                    .mx_auto()
                    .w_full()
                    .max_w(rems(42.0))
                    .flex_shrink_0()
                    .px_4()
                    .pb_3(),
            )
            .child(
                PromptInput::new()
                    .value(draft)
                    .on_value_change({
                        let studio = studio.clone();
                        move |text: String| studio.write().draft = text
                    })
                    .on_submit({
                        let studio = studio.clone();
                        move |()| studio.write().send()
                    })
                    .is_loading(is_streaming)
                    .child(Attachments::new(studio))
                    .child(
                        PromptInputTextarea::new()
                            .aria_label("Message")
                            .placeholder("Ask for a change"),
                    )
                    .child(
                        PromptInputActions::new()
                            .look(Look::new().justify_between().gap_2().pt_1())
                            .child(
                                div()
                                    .look(Look::new().flex().min_w_0().items_center().gap_1())
                                    .child(FileMenu::new(studio))
                                    .child(ModelMenu::new(studio)),
                            )
                            .child(
                                PromptInputSubmit::new()
                                    .on_stop(move |()| studio.write().stop())
                                    .can_submit(can_send),
                            ),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .pt_2()
                            .text_center()
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child("Fictional models, scripted answers."),
            )
    }
}
