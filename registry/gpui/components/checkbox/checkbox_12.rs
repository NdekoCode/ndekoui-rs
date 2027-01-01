use gpui::FocusHandle;
use ndekoui_gpui::control;
use ndekoui_gpui::prelude::*;

use crate::components::ui::checkbox::Checkbox;
use crate::components::ui::collapsible::{Collapsible, CollapsibleContent};
use crate::components::ui::input::Input;
use crate::components::ui::label::Label;

pub struct Checkbox12 {
    key: Key,
}

component!(Checkbox12);
ndekoui_gpui::default_new!(Checkbox12);

#[allow(dead_code)]
impl Checkbox12 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Checkbox12 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let is_checked = use_signal(window, cx, || false);
        let id = use_id(window, cx);
        let panel_id = format!("{id}-panel");
        let input_ref = use_signal(window, cx, || None::<FocusHandle>);
        let checked = is_checked();
        let open = is_checked();
        use_effect(window, cx, {
            let input_ref = input_ref.clone();
            let is_checked = is_checked.clone();
            move || {
                if is_checked()
                    && let Some(element) = input_ref()
                {
                    spawn(async move {
                        control::focus(&element);
                    });
                }
            }
        });
        div()
            .look(Look::new().flex().w_full().items_start().gap_2())
            .child(
                Checkbox::new()
                    .id(id.clone())
                    .checked(checked)
                    .on_checked_change(move |value: bool| is_checked.set(value)),
            )
            .child(
                div()
                    .look(Look::new().flex_grow_1())
                    .child(
                        div()
                            .look(Look::new().grid().gap_1p5())
                            .child(Label::new().r#for(id).child("Use a custom domain"))
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child("Serve the workspace from a domain you own."),
                            ),
                    )
                    .child(
                        Collapsible::new().open(open).child(
                            CollapsibleContent::new()
                                .look(Look::new().mx_neg_1().px_1())
                                .id(panel_id)
                                .keep_mounted(true)
                                .child(
                                    div().look(Look::new().pt_3().pb_1()).child(
                                        Input::new()
                                            .on_mounted(move |event: FocusHandle| {
                                                input_ref.set(Some(event))
                                            })
                                            .placeholder("projects.example.com")
                                            .aria_label("Custom domain"),
                                    ),
                                ),
                        ),
                    ),
            )
    }
}
