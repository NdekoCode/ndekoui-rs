use gpui::FocusHandle;
use ndekoui_gpui::control;
use ndekoui_gpui::prelude::*;

use crate::components::ui::collapsible::{Collapsible, CollapsibleContent};
use crate::components::ui::input::Input;
use crate::components::ui::label::Label;
use crate::components::ui::radio_group::{RadioGroup, RadioGroupItem};

pub struct Radio05 {
    key: Key,
}

component!(Radio05);
ndekoui_gpui::default_new!(Radio05);

#[allow(dead_code)]
impl Radio05 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Radio05 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let delivery = use_signal(window, cx, || "home".to_string());
        let id = use_id(window, cx);
        let pickup_id = format!("{id}-pickup");
        let home_id = format!("{id}-home");
        let panel_id = format!("{id}-panel");
        let is_pickup = delivery() == "pickup";
        let input_ref = use_signal(window, cx, || None::<FocusHandle>);
        use_effect(window, cx, {
            let delivery = delivery.clone();
            let input_ref = input_ref.clone();
            move || {
                let is_pickup = delivery() == "pickup";
                if is_pickup && let Some(element) = input_ref() {
                    spawn(async move {
                        control::focus(&element);
                    });
                }
            }
        });
        RadioGroup::new()
            .look(Look::new().w_full().gap_6())
            .value(delivery())
            .on_value_change(move |value: String| delivery.set(value))
            .aria_label("Delivery")
            .child(
                div()
                    .look(Look::new().flex().items_start().gap_2())
                    .child(RadioGroupItem::new().value("pickup").id(pickup_id.clone()))
                    .child(
                        div()
                            .look(Look::new().flex_grow_1())
                            .child(
                                div()
                                    .look(Look::new().grid().gap_1p5())
                                    .child(
                                        Label::new()
                                            .r#for(pickup_id)
                                            .child("Deliver to a pickup point"),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .text_xs()
                                                    .line_height(rems(1.0)),
                                            )
                                            .child("Collect the parcel from a shop near you."),
                                    ),
                            )
                            .child(
                                Collapsible::new().open(is_pickup).child(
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
                                                    .placeholder("Postcode")
                                                    .aria_label("Postcode of the pickup point"),
                                            ),
                                        ),
                                ),
                            ),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().items_start().gap_2())
                    .child(RadioGroupItem::new().value("home").id(home_id.clone()))
                    .child(
                        div()
                            .look(Look::new().grid().flex_grow_1().gap_1p5())
                            .child(Label::new().r#for(home_id).child("Deliver to my address"))
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child("The courier brings it to your door."),
                            ),
                    ),
            )
    }
}
