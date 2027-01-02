use gpui::KeyDownEvent;
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;
use ndekoui_gpui::{control, html};

use crate::components::lib::brand_logos::BrandLogo;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::{Fold, Swap};
use crate::components::ui::input::Input;
use crate::components::ui::label::Label;
use crate::components::ui::morph_button::{MorphButton, MorphLabels, MorphState};

use super::data::Card;
use super::session::{BillingAction, BillingState, CardErrors, CardField};
use super::settings_frame::{ErrorLine, surface_look};

fn card_face_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .relative()
        .flex()
        .aspect_ratio(86.0 / 54.0)
        .w_40()
        .flex_shrink_0()
        .flex_col()
        .justify_between()
        .rounded(theme().radius_xl)
        .p_3()
        .shadow_css(&[
            BoxShadow::new(px(0.0), px(1.0), black().opacity(0.06)).blur_radius(px(2.0)),
            BoxShadow::new(px(0.0), px(4.0), black().opacity(0.08))
                .blur_radius(px(12.0))
                .spread_radius(px(-4.0)),
        ])
        .dark(|look| look.bg(theme().foreground.opacity(0.06)))
}

fn save_labels() -> MorphLabels {
    MorphLabels::new("Save card", "Checking", "Saved")
}

fn save_state_of(is_saving: bool) -> MorphState {
    if is_saving {
        return MorphState::Busy;
    }
    MorphState::Idle
}

struct CardFace {
    key: Key,
    card: Card,
}

component!(CardFace);

impl CardFace {
    #[track_caller]
    pub fn new(card: Card) -> Self {
        Self {
            key: Key::here(),
            card,
        }
    }
}

impl RenderOnce for CardFace {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { card, .. } = self;

        let brand = card.brand;
        div()
            .look(card_face_look())
            .data("aria-hidden", true)
            .child(
                div()
                    .look(Look::new().flex().items_start().justify_between())
                    .child(div().look(Look::new().keycap_3d().h_5().w_7().rounded(px(5.0))))
                    .child(Swap::new().swap_key(brand.name()).content(move || {
                        BrandLogo::new()
                            .look(Look::new().size_7())
                            .brand(brand.slug())
                    })),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .items_end()
                            .justify_between()
                            .gap_2()
                            .font_family(MONO)
                            .text_size(px(11.0))
                            .tabular(),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().items_center().gap_1())
                            .child(
                                div()
                                    .look(Look::new().text_color(theme().muted_foreground))
                                    .child("••••"),
                            )
                            .child(Swap::new().swap_key(card.last4.clone()).content({
                                let card = card.clone();
                                move || card.last4.clone()
                            })),
                    )
                    .child(
                        Swap::new()
                            .look(Look::new().text_color(theme().muted_foreground))
                            .swap_key(card.expiry.clone())
                            .content(move || card.expiry.clone()),
                    ),
            )
    }
}

#[allow(dead_code)]
struct CardInput {
    key: Key,
    field: CardField,
    label: &'static str,
    value: String,
    errors: CardErrors,
    attempts: u32,
    placeholder: &'static str,
    autocomplete: &'static str,
    max_length: u32,
    is_locked: bool,
    on_action: EventHandler<BillingAction>,
}

component!(CardInput);

#[allow(dead_code)]
impl CardInput {
    #[track_caller]
    pub fn new(field: CardField, errors: CardErrors) -> Self {
        Self {
            key: Key::here(),
            field,
            label: "",
            value: String::new(),
            errors,
            attempts: 0,
            placeholder: "",
            autocomplete: "",
            max_length: 0,
            is_locked: false,
            on_action: Callback::new(|_| {}),
        }
    }

    pub fn label(mut self, label: &'static str) -> Self {
        self.label = label;
        self
    }

    pub fn value(mut self, value: impl Into<String>) -> Self {
        self.value = value.into();
        self
    }

    pub fn attempts(mut self, attempts: u32) -> Self {
        self.attempts = attempts;
        self
    }

    pub fn placeholder(mut self, placeholder: &'static str) -> Self {
        self.placeholder = placeholder;
        self
    }

    pub fn autocomplete(mut self, autocomplete: &'static str) -> Self {
        self.autocomplete = autocomplete;
        self
    }

    pub fn max_length(mut self, max_length: u32) -> Self {
        self.max_length = max_length;
        self
    }

    pub fn is_locked(mut self, is_locked: bool) -> Self {
        self.is_locked = is_locked;
        self
    }

    pub fn on_action(mut self, on_action: impl Fn(BillingAction) + 'static) -> Self {
        self.on_action = Callback::new(on_action);
        self
    }
}

impl RenderOnce for CardInput {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            field,
            label,
            value,
            errors,
            attempts,
            placeholder,
            max_length,
            is_locked,
            on_action,
            ..
        } = self;

        let input_id = use_id(window, cx);
        let label_for = input_id.clone();
        let error_id = use_id(window, cx);
        let error = errors.of(field);
        let has_error = error.is_some();
        let max_length_text = max_length.to_string();
        div()
            .look(Look::new().flex().min_w_0().flex_col().gap_1p5())
            .child(Label::new().r#for(label_for).child(label))
            .child(
                Input::new()
                    .look(Look::new().font_family(MONO))
                    .id(input_id)
                    .data(format!("card-field={}", field.value()), true)
                    .value(value)
                    .placeholder(placeholder)
                    .maxlength(max_length_text)
                    .readonly(is_locked)
                    .aria_invalid(has_error)
                    .on_value_change(move |value: String| {
                        on_action.call(BillingAction::CardTyped { field, value })
                    }),
            )
            .child(
                ErrorLine::new()
                    .id(error_id)
                    .when_some(error, |parent, error| parent.error(error))
                    .attempts(attempts),
            )
    }
}

struct CardForm {
    key: Key,
    state: BillingState,
    on_action: EventHandler<BillingAction>,
    on_save: EventHandler<()>,
    on_close: EventHandler<()>,
}

component!(CardForm);

impl CardForm {
    #[track_caller]
    pub fn new(state: BillingState) -> Self {
        Self {
            key: Key::here(),
            state,
            on_action: Callback::new(|_| {}),
            on_save: Callback::new(|_| {}),
            on_close: Callback::new(|_| {}),
        }
    }

    pub fn on_action(mut self, on_action: impl Fn(BillingAction) + 'static) -> Self {
        self.on_action = Callback::new(on_action);
        self
    }

    pub fn on_save(mut self, on_save: impl Fn(()) + 'static) -> Self {
        self.on_save = Callback::new(on_save);
        self
    }

    pub fn on_close(mut self, on_close: impl Fn(()) + 'static) -> Self {
        self.on_close = Callback::new(on_close);
        self
    }
}

impl RenderOnce for CardForm {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            state,
            on_action,
            on_save,
            on_close,
            ..
        } = self;

        let draft = state.card_draft.clone();
        let is_saving = state.is_saving_card;
        let errors = state.card_errors.clone();
        let attempts = state.card_attempts;
        let submit = move |_: FormEvent| {
            prevent_default();
            on_save.call(());
        };
        let close_on_escape = {
            let on_close = on_close.clone();
            move |event: KeyDownEvent| {
                let key = html::key_of(&event).to_string();
                if key != "Escape" {
                    return;
                }
                prevent_default();
                on_close.call(());
            }
        };
        control::form(
            submit,
            html::tag()
                .look(
                    Look::new()
                        .bg(theme().foreground.opacity(0.03))
                        .flex()
                        .flex_col()
                        .gap_3()
                        .rounded(theme().radius_lg)
                        .p_3(),
                )
                .on_key_down(close_on_escape)
                .child(
                    div()
                        .look(Look::new().grid().gap_3().at_container(px(512.0), |look| {
                            look.grid_columns(&[Track::Fr(1.0), Track::Rem(6.5), Track::Rem(6.0)])
                        }))
                        .child(
                            CardInput::new(CardField::Number, errors.clone())
                                .label("Card number")
                                .value(draft.number.clone())
                                .placeholder("1234 1234 1234 1234")
                                .autocomplete("cc-number")
                                .max_length(23)
                                .attempts(attempts)
                                .is_locked(is_saving)
                                .on_action({
                                    let on_action = on_action.clone();
                                    move |event| on_action.call(event)
                                }),
                        )
                        .child(
                            CardInput::new(CardField::Expiry, errors.clone())
                                .label("Expiry")
                                .value(draft.expiry.clone())
                                .placeholder("MM/YY")
                                .autocomplete("cc-exp")
                                .max_length(7)
                                .attempts(attempts)
                                .is_locked(is_saving)
                                .on_action({
                                    let on_action = on_action.clone();
                                    move |event| on_action.call(event)
                                }),
                        )
                        .child(
                            CardInput::new(CardField::Cvc, errors)
                                .label("Security code")
                                .value(draft.cvc.clone())
                                .placeholder("123")
                                .autocomplete("cc-csc")
                                .max_length(4)
                                .attempts(attempts)
                                .is_locked(is_saving)
                                .on_action(move |event| on_action.call(event)),
                        ),
                )
                .child(
                    div()
                        .look(
                            Look::new()
                                .flex()
                                .flex_wrap()
                                .items_center()
                                .justify_between()
                                .gap_x_4()
                                .gap_y_2(),
                        )
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .min_w_0()
                                        .flex_1()
                                        .flex_basis(rems(12.0))
                                        .text_xs()
                                        .line_height(rems(1.0)),
                                )
                                .child("A sample form: what you type never leaves this page"),
                        )
                        .child(
                            div()
                                .look(Look::new().flex().gap_2())
                                .child(
                                    Button::new()
                                        .r#type("button")
                                        .variant(ButtonVariant::Ghost)
                                        .size(ButtonSize::Sm)
                                        .disabled(is_saving)
                                        .on_click(move |_| on_close.call(()))
                                        .child("Close"),
                                )
                                .child(
                                    MorphButton::new()
                                        .r#type("submit")
                                        .size(ButtonSize::Sm)
                                        .state(save_state_of(is_saving))
                                        .labels(save_labels()),
                                ),
                        ),
                ),
        )
    }
}

pub struct PaymentMethod {
    key: Key,
    state: BillingState,
    on_action: EventHandler<BillingAction>,
    on_toggle: EventHandler<()>,
    on_save: EventHandler<()>,
}

component!(PaymentMethod);

#[allow(dead_code)]
impl PaymentMethod {
    #[track_caller]
    pub fn new(state: BillingState) -> Self {
        Self {
            key: Key::here(),
            state,
            on_action: Callback::new(|_| {}),
            on_toggle: Callback::new(|_| {}),
            on_save: Callback::new(|_| {}),
        }
    }

    pub fn on_action(mut self, on_action: impl Fn(BillingAction) + 'static) -> Self {
        self.on_action = Callback::new(on_action);
        self
    }

    pub fn on_toggle(mut self, on_toggle: impl Fn(()) + 'static) -> Self {
        self.on_toggle = Callback::new(on_toggle);
        self
    }

    pub fn on_save(mut self, on_save: impl Fn(()) + 'static) -> Self {
        self.on_save = Callback::new(on_save);
        self
    }
}

impl RenderOnce for PaymentMethod {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            state,
            on_action,
            on_toggle,
            on_save,
            ..
        } = self;

        let card = state.card.clone();
        let summary = format!("{} ending in {}", card.brand.name(), card.last4);
        let expiry_line = format!(
            "Expires {}. Pays every invoice of the workspace",
            card.expiry
        );
        let own_surface_look = cn([
            surface_look(),
            Look::new()
                .flex()
                .flex_col()
                .gap_4()
                .p_4()
                .at_container(px(576.0), |look| look.p_5()),
        ]);
        div()
            .look(own_surface_look)
            .child(
                div()
                    .look(Look::new().flex().flex_wrap().items_center().gap_4())
                    .child(CardFace::new(card))
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .min_w_0()
                                    .flex_1()
                                    .flex_basis(rems(10.0))
                                    .flex_col()
                                    .gap_0p5(),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .flex()
                                            .text_size(px(13.0))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(
                                        Swap::new()
                                            .swap_key(summary.clone())
                                            .content(move || summary.clone()),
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
                                    .child(expiry_line),
                            ),
                    )
                    .child(
                        Button::new()
                            .r#type("button")
                            .variant(ButtonVariant::Outline)
                            .size(ButtonSize::Sm)
                            .data("update-card", true)
                            .aria_expanded(state.is_editing_card)
                            .disabled(state.is_saving_card)
                            .on_click({
                                let on_toggle = on_toggle.clone();
                                move |_| on_toggle.call(())
                            })
                            .child("Update card"),
                    ),
            )
            .child(
                Fold::new().open(state.is_editing_card).child(
                    CardForm::new(state.clone())
                        .on_action(move |event| on_action.call(event))
                        .on_save(move |event| on_save.call(event))
                        .on_close(move |event| on_toggle.call(event)),
                ),
            )
    }
}
