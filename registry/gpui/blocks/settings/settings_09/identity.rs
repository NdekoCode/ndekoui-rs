use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;
use ndekoui_gpui::toast::ToastOptions;
use ndekoui_gpui::{control, toast};

use crate::components::ui::auth_card::ErrorPresence;
use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::company_mark::{CompanyMark, CompanyMarkSize};
use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::input::Input;

use super::card_look;
use super::model::Organization;

pub struct IdentityForm {
    key: Key,
    organization: Signal<Organization>,
}

component!(IdentityForm);

#[allow(dead_code)]
impl IdentityForm {
    #[track_caller]
    pub fn new(organization: Signal<Organization>) -> Self {
        Self {
            key: Key::here(),
            organization,
        }
    }
}

impl RenderOnce for IdentityForm {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { organization, .. } = self;

        let organization = organization;
        let draft = organization.read().draft.clone();
        let name_error = organization.read().name_error.clone();
        let address_error = organization.read().address_error.clone();
        let is_changed = organization.read().is_changed();
        let save = {
            let organization = organization.clone();
            move |_: FormEvent| {
                prevent_default();
                let is_saved = organization.write().save();
                if is_saved {
                    toast::success("Organization saved", ToastOptions::new());
                }
            }
        };
        control::form(
            save,
            div()
                .look(cn([
                    card_look(),
                    Look::new().flex().flex_col().gap_5().p_5(),
                ]))
                .child(
                    div()
                        .look(Look::new().flex().items_center().gap_3())
                        .child(
                            CompanyMark::new()
                                .seed("Harbor Weavers")
                                .size(CompanyMarkSize::Lg),
                        )
                        .child(
                            div()
                                .look(Look::new().min_w_0())
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .text_sm()
                                                .line_height(rems(1.25))
                                                .font_weight(FontWeight::MEDIUM),
                                        )
                                        .child("Identity"),
                                )
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .text_color(theme().muted_foreground)
                                                .truncate()
                                                .text_xs()
                                                .line_height(rems(1.0)),
                                        )
                                        .child(format!("Owned by {}", organization.read().owner)),
                                ),
                        ),
                )
                .child(
                    div()
                        .look(
                            Look::new()
                                .grid()
                                .gap_4()
                                .at_container(px(512.0), |look| look.grid_cols(2)),
                        )
                        .child(
                            Field::new()
                                .look(Look::new().gap_0())
                                .invalid(name_error.is_some())
                                .child(FieldLabel::new().look(Look::new().mb_1p5()).child("Name"))
                                .child(Input::new().value(draft.name.clone()).on_value_change({
                                    let organization = organization.clone();
                                    move |text: String| organization.write().change_name(text)
                                }))
                                .child(ErrorPresence::new().error(name_error)),
                        )
                        .child(
                            Field::new()
                                .look(Look::new().gap_0())
                                .invalid(address_error.is_some())
                                .child(
                                    FieldLabel::new()
                                        .look(Look::new().mb_1p5())
                                        .child("Address"),
                                )
                                .child(Input::new().value(draft.address.clone()).on_value_change({
                                    let organization = organization.clone();
                                    move |text: String| organization.write().change_address(text)
                                }))
                                .child(ErrorPresence::new().error(address_error))
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .text_color(theme().muted_foreground)
                                                .mt_1p5()
                                                .truncate()
                                                .text_xs()
                                                .line_height(rems(1.0)),
                                        )
                                        .child(format!("loom.example/{}", draft.address)),
                                ),
                        ),
                )
                .child(
                    div()
                        .look(Look::new().flex().justify_end().gap_2())
                        .child(
                            Button::new()
                                .r#type("button")
                                .variant(ButtonVariant::Ghost)
                                .disabled(!is_changed)
                                .on_click(move |_| organization.write().discard())
                                .child("Discard"),
                        )
                        .child(
                            Button::new()
                                .r#type("submit")
                                .disabled(!is_changed)
                                .child("Save changes"),
                        ),
                ),
        )
    }
}
