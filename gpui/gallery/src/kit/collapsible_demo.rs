use gpui::Role;
use ndekoui_gpui::icons::{ChevronsUpDownIcon, FileTextIcon};
use ndekoui_gpui::prelude::*;

use crate::components::lib::words::count_of;
use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::collapsible::{Collapsible, CollapsibleContent, CollapsibleTrigger};

const ATTACHMENTS: [&str; 3] = ["pricing-copy.docx", "hero-sketch.png", "launch-plan.pdf"];

pub struct CollapsibleDemo {
    key: Key,
}

component!(CollapsibleDemo);
ndekoui_gpui::default_new!(CollapsibleDemo);

#[allow(dead_code)]
impl CollapsibleDemo {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for CollapsibleDemo {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let attachment_count = count_of(ATTACHMENTS.len(), "file attached", Some("files attached"));
        let variant_looks = button_variants(ButtonVariant::Ghost, ButtonSize::IconSm);
        let trigger_looks = variant_looks;

        Collapsible::new()
            .look(Look::new().flex().w_full().max_w_80().flex_col().gap_2())
            .child(
                div()
                    .look(Look::new().flex().items_center().justify_between().gap_2())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(attachment_count),
                    )
                    .child(
                        CollapsibleTrigger::new()
                            .look(trigger_looks)
                            .aria_label("Show or hide the files")
                            .child(ChevronsUpDownIcon::new()),
                    ),
            )
            .child(
                CollapsibleContent::new().child(
                    div()
                        .look(
                            Look::new()
                                .flex()
                                .flex_col()
                                .gap_1p5()
                                .p_px()
                                .text_size(px(13.0)),
                        )
                        .role(Role::List)
                        .children(ATTACHMENTS.into_iter().map(|file| {
                            div()
                                .id(file)
                                .look(
                                    Look::new()
                                        .ring(theme().hairline, theme().border)
                                        .flex()
                                        .items_center()
                                        .gap_2()
                                        .rounded(theme().radius_lg)
                                        .px_3()
                                        .py_2(),
                                )
                                .child(FileTextIcon::new().look(
                                    Look::new().text_color(theme().muted_foreground).size_4(),
                                ))
                                .child(file)
                        })),
                ),
            )
    }
}
