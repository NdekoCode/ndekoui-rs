use ndekoui_gpui::control;
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;

use crate::components::payment::parts::confirm::Confirm;
use crate::components::payment::parts::money::{cents_of, money_of, money_text_of, number_from};
use crate::components::payment::parts::panel::{Panel, morph_state_of, use_work};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::copy_button::CopyButton;
use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::input::Input;
use crate::components::ui::label::Label;
use crate::components::ui::morph_button::{MorphButton, MorphLabels};
use crate::components::ui::qr_code::QrCode;
use crate::components::ui::switch::Switch;

const CREATE_MS: u64 = 800;

const LONGEST_NOTE: usize = 48;

fn slug_of(note: &str) -> String {
    let mut slug = String::new();
    for character in note.trim().to_lowercase().chars() {
        if character.is_ascii_alphanumeric() {
            slug.push(character);
            continue;
        }
        let needs_dash = !slug.is_empty() && !slug.ends_with('-');
        if needs_dash {
            slug.push('-');
        }
    }
    slug.trim_end_matches('-').to_string()
}

fn link_of(note: &str, amount: &str, is_reusable: bool) -> String {
    let slug = slug_of(note);
    let cents = cents_of(number_from(amount));
    let kind = kind_of(is_reusable);
    format!("https://pay.marram.example/{kind}/{slug}-{cents}")
}

fn kind_of(is_reusable: bool) -> &'static str {
    if is_reusable {
        return "open";
    }
    "once"
}

fn uses_words_of(is_reusable: bool) -> &'static str {
    if is_reusable {
        return "Anyone with the link can pay, as often as they like.";
    }
    "Closes by itself after the first payment."
}

fn problem_of(note: &str, amount: &str) -> Option<&'static str> {
    if slug_of(note).is_empty() {
        return Some("Say what the payment is for");
    }
    let has_amount = number_from(amount) >= 1.0;
    (!has_amount).then_some("Ask for at least $1.00")
}

fn qr_label_of(note: &str) -> String {
    format!("QR code of the payment link for {}", note.trim())
}

pub struct Payment10 {
    key: Key,
}

component!(Payment10);
ndekoui_gpui::default_new!(Payment10);

#[allow(dead_code)]
impl Payment10 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Payment10 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let note = use_signal(window, cx, || "Portrait session".to_string());
        let amount = use_signal(window, cx, || "120".to_string());
        let is_reusable = use_signal(window, cx, || false);
        let is_creating = use_signal(window, cx, || false);
        let link = use_signal(window, cx, || None::<String>);
        let is_asking = use_signal(window, cx, || false);
        let switch_id = use_id(window, cx);
        let problem = problem_of(&note(), &amount());
        let idle_label = problem.unwrap_or("Create the link");
        let price = money_of(number_from(&amount()));

        use_work(window, cx, is_creating, CREATE_MS, {
            let amount = amount.clone();
            let is_reusable = is_reusable.clone();
            let link = link.clone();
            let note = note.clone();
            move || {
                let next = link_of(&note(), &amount(), is_reusable());
                link.set(Some(next));
            }
        });

        let submit = {
            let is_creating = is_creating.clone();
            let problem = problem.clone();
            move |_: FormEvent| {
                prevent_default();
                if problem.is_none() {
                    is_creating.set(true);
                }
            }
        };

        Panel::new()
            .look(Look::new().max_w_96())
            .title("Payment link")
            .hint("Send it in a message or show the code at the counter.")
            .map(|parent| {
                if let Some(link) = link() {
                    return parent
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .flex()
                                        .flex_col()
                                        .items_center()
                                        .gap_3()
                                        .transition(Moves::OPACITY, 200, Curve::Default)
                                        .starting(|look| look.opacity(0.0)),
                                )
                                .child(
                                    QrCode::new()
                                        .look(Look::new().size(rems(11.0)))
                                        .value(link.clone())
                                        .label(qr_label_of(&note())),
                                )
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .flex()
                                                .flex_col()
                                                .items_center()
                                                .gap_0p5()
                                                .text_center(),
                                        )
                                        .child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .text_2xl()
                                                        .line_height(rems(2.0))
                                                        .font_weight(FontWeight::SEMIBOLD)
                                                        .tabular(),
                                                )
                                                .child(price),
                                        )
                                        .child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .text_color(theme().muted_foreground)
                                                        .text_size(px(13.0)),
                                                )
                                                .child(note.to_string()),
                                        ),
                                ),
                        )
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .bg(theme().foreground.opacity(0.04))
                                        .flex()
                                        .items_center()
                                        .gap_2()
                                        .rounded(theme().radius_lg)
                                        .py_1p5()
                                        .pl_3()
                                        .pr_1p5(),
                                )
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .min_w_0()
                                                .flex_1()
                                                .truncate()
                                                .font_family(MONO)
                                                .text_xs()
                                                .line_height(rems(1.0)),
                                        )
                                        .child(link.clone()),
                                )
                                .child(
                                    CopyButton::new()
                                        .text(link.clone())
                                        .label("Copy the payment link"),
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
                                .child(uses_words_of(is_reusable())),
                        )
                        .child(
                            Button::new()
                                .look(Look::new().w_full())
                                .variant(ButtonVariant::Outline)
                                .on_click(move |_| is_asking.set(true))
                                .child("Close this link"),
                        );
                }
                parent
                    .child(
                        control::form(
                            submit,
                            div()
                                .look(Look::new().flex().flex_col().gap_4())
                                .child(
                                    Field::new()
                                        .look(Look::new().gap_1p5())
                                        .child(FieldLabel::new().child("What is it for"))
                                        .child(
                                            Input::new()
                                                .maxlength(LONGEST_NOTE)
                                                .value(note())
                                                .on_value_change(move |next: String| note.set(next)),
                                        ),
                                )
                                .child(
                                    Field::new()
                                        .look(Look::new().gap_1p5())
                                        .child(FieldLabel::new().child("Amount in dollars"))
                                        .child(
                                            Input::new()
                                                .look(Look::new().tabular())
                                                .placeholder("0.00")
                                                .value(amount())
                                                .on_value_change(move |typed: String| {
                                                    amount.set(money_text_of(&typed))
                                                }),
                                        ),
                                )
                                .child(
                                    div()
                                        .look(
                                            Look::new().flex().items_center().justify_between().gap_3(),
                                        )
                                        .child(
                                            div()
                                                .look(Look::new().flex().min_w_0().flex_col().gap_1())
                                                .child(
                                                    Label::new()
                                                        .r#for(switch_id.clone())
                                                        .child("Can be paid many times"),
                                                )
                                                .child(
                                                    div()
                                                        .look(
                                                            Look::new()
                                                                .text_color(theme().muted_foreground)
                                                                .text_xs()
                                                                .line_height(rems(1.0)),
                                                        )
                                                        .child(uses_words_of(is_reusable())),
                                                ),
                                        )
                                        .child(
                                            Switch::new()
                                                .id(switch_id)
                                                .checked(is_reusable())
                                                .on_checked_change(move |next: bool| is_reusable.set(next)),
                                        ),
                                )
                                .child(
                                    MorphButton::new()
                                        .look(Look::new().w_full())
                                        .r#type("submit")
                                        .state(morph_state_of(is_creating()))
                                        .labels(
                                            MorphLabels::new(idle_label, "Creating the link", "Created"),
                                        )
                                        .size(ButtonSize::Lg)
                                        .disabled(problem.is_some()),
                                ),
                        ),
                    )
            })
            .child(
                Confirm::new()
                    .is_open(is_asking())
                    .title("Close this link?")
                    .text(
                        "People who open it will see that it is closed. You cannot open the same link again.",
                    )
                    .action("Close the link")
                    .on_close(move |_| is_asking.set(false))
                    .on_confirm(move |_| link.set(None)),
            )
    }
}
