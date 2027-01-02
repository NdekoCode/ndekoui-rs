use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

use crate::components::core::text_3d_flip::{
    Text3DFlip, Text3DFlipDirection, Text3DFlipStaggerFrom,
};
use crate::components::ui::checkbox::Checkbox;

const TASKS: [(&str, &str); 3] = [
    ("brief", "Draft the launch brief"),
    ("pricing", "Review the pricing copy"),
    ("notes", "Send the release notes"),
];

pub struct Text3DFlipChecklist {
    key: Key,
}

component!(Text3DFlipChecklist);
ndekoui_gpui::default_new!(Text3DFlipChecklist);

#[allow(dead_code)]
impl Text3DFlipChecklist {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Text3DFlipChecklist {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let done_ids = use_signal(window, cx, || vec!["pricing"]);
        let mut rows = Vec::new();
        for (id, label) in TASKS {
            let is_done = done_ids.read().contains(&id);
            rows.push((id, label, is_done));
        }
        let toggle = move |id: &'static str, is_checked: bool| {
            let mut done = done_ids.write();
            done.retain(|done_id| *done_id != id);
            if is_checked {
                done.push(id);
            }
        };

        div()
            .look(Look::new().flex().flex_col().gap_3())
            .role(Role::List)
            .children(rows.into_iter().map(|(id, label, is_done)| {
                div().id(id).child(
                    html::label()
                        .look(
                            Look::new()
                                .flex()
                                .cursor_pointer()
                                .items_center()
                                .gap_2p5()
                                .text_size(px(13.0)),
                        )
                        .child(
                            Checkbox::new()
                                .checked(is_done)
                                .on_checked_change(move |is_checked: bool| toggle(id, is_checked)),
                        )
                        .child(
                            Text3DFlip::new()
                                .text(label)
                                .flipped(is_done)
                                .direction(Text3DFlipDirection::Down)
                                .stagger_from(Text3DFlipStaggerFrom::Random)
                                .stagger(0.012)
                                .duration(0.4)
                                .text_look(Look::new().text_color(theme().foreground))
                                .back_look(Look::new().text_color(theme().muted_foreground)),
                        ),
                )
            }))
    }
}
