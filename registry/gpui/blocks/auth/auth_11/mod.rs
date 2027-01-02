pub mod choice_select;
pub mod choices;
pub mod data;
pub mod logo_field;
pub mod parts;
pub mod rules;

use gpui::Role;
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::drawing::Roots;
use ndekoui_gpui::icons::{CheckIcon, HouseIcon, PencilIcon};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;
use ndekoui_gpui::{control, html};

use crate::components::ui::auth_card::{ErrorPresence, StepSwap, SubmitButton};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::field::Field;
use crate::components::ui::input::Input;

use self::choice_select::ChoiceSelect;
use self::choices::{COLORS, ChoiceChips, ColorChoice};
use self::data::{
    ADDRESS_HOST, INDUSTRIES, PRODUCT_NAME, SAVE_MS, SIZES, address_problem_of, initial_of,
    is_taken, suggestion_of,
};
use self::logo_field::{LogoField, LogoTile};
use self::parts::{BrandLine, StepTitle, focus_problem, focus_title, use_delay};
use self::rules::{required_problem_of, slug_of};

const FORM: &str = "form";

const SAVED: &str = "saved";

struct Row {
    key: Key,
    label: &'static str,
    line: &'static str,
    children: Vec<AnyElement>,
}

component!(Row);

impl Row {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            label: "",
            line: "",
            children: Vec::new(),
        }
    }

    pub fn label(mut self, label: &'static str) -> Self {
        self.label = label;
        self
    }

    pub fn line(mut self, line: &'static str) -> Self {
        self.line = line;
        self
    }
}

impl ParentElement for Row {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Row {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            label,
            line,
            children,
            ..
        } = self;

        div()
            .look(Look::new().grid().gap_3().py_5().sm(|look| {
                look.grid_columns(&[Track::Rem(13.0), Track::Fr(1.0)])
                    .gap_8()
            }))
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_0p5())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(label),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(line),
                    ),
            )
            .child(div().look(Look::new().min_w_0()).children(children))
    }
}

pub struct Auth11 {
    key: Key,
}

component!(Auth11);
ndekoui_gpui::default_new!(Auth11);

#[allow(dead_code)]
impl Auth11 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Auth11 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let step = use_signal(window, cx, || FORM);
        let has_moved = use_signal(window, cx, || false);
        let is_saving = use_signal(window, cx, || false);
        let logo = use_signal(window, cx, || None::<String>);
        let name = use_signal(window, cx, String::new);
        let name_error = use_signal(window, cx, || None::<String>);
        let address = use_signal(window, cx, String::new);
        let address_error = use_signal(window, cx, || None::<String>);
        let is_address_own = use_signal(window, cx, || false);
        let size = use_signal(window, cx, || SIZES[1].to_string());
        let industry = use_signal(window, cx, || INDUSTRIES[0].to_string());
        let color = use_signal(window, cx, || COLORS[0].1.to_string());

        use_delay(window, cx, is_saving, SAVE_MS, {
            let has_moved = has_moved.clone();
            let is_saving = is_saving.clone();
            let step = step.clone();
            move || {
                is_saving.set(false);
                has_moved.set(true);
                step.set(SAVED);
            }
        });

        let set_address = {
            let address = address.clone();
            let address_error = address_error.clone();
            move |next: String| {
                let is_used = is_taken(&next);
                let problem = is_used.then(|| address_problem_of(&next)).flatten();
                address_error.set(problem);
                address.set(next);
            }
        };

        let change_name = {
            let is_address_own = is_address_own.clone();
            let name = name.clone();
            let name_error = name_error.clone();
            let set_address = set_address.clone();
            move |next: String| {
                if !is_address_own() {
                    set_address(slug_of(&next));
                }
                name.set(next);
                name_error.set(None);
            }
        };

        let change_address = {
            let is_address_own = is_address_own.clone();
            let set_address = set_address.clone();
            move |next: String| {
                let cleaned: String = next
                    .to_lowercase()
                    .chars()
                    .filter(|character| character.is_ascii_alphanumeric() || *character == '-')
                    .collect();
                is_address_own.set(!cleaned.is_empty());
                set_address(cleaned);
            }
        };

        let submit = {
            let address = address.clone();
            let address_error = address_error.clone();
            let is_saving = is_saving.clone();
            let name = name.clone();
            let name_error = name_error.clone();
            move |_: FormEvent| {
                prevent_default();
                if is_saving() {
                    return;
                }
                let name_problem = required_problem_of(&name.peek(), "Name your organisation");
                let address_problem = address_problem_of(&address.peek());
                let has_name_problem = name_problem.is_some();
                let has_address_problem = address_problem.is_some();
                name_error.set(name_problem);
                address_error.set(address_problem);
                if has_name_problem || has_address_problem {
                    focus_problem();
                    return;
                }
                is_saving.set(true);
            }
        };

        let is_form = step() == FORM;
        let takes_focus = *has_moved.peek();
        let current_address = address();
        let is_address_taken = is_taken(&current_address);
        let is_address_free = !current_address.is_empty() && !is_address_taken;
        let suggestion = suggestion_of(&current_address);
        let suggested = suggestion.clone();
        let has_name_error = name_error.read().is_some();
        let has_address_error = address_error.read().is_some();
        let initial = initial_of(&name.read());

        html::tag()
            .look(
                Look::new()
                    .bg(theme().sidebar)
                    .text_color(theme().foreground)
                    .flex()
                    .min_h(vh(100.0))
                    .w_full()
                    .flex_col()
                    .gap_8()
                    .px_4()
                    .py_6()
                    .sm(|look| look.px_8()),
            )
            .data("auth-page", true)
            .child(
                div()
                    .look(
                        Look::new()
                            .mx_auto()
                            .flex()
                            .w_full()
                            .max_w(rems(48.0))
                            .items_center()
                            .justify_between()
                            .gap_4(),
                    )
                    .child(
                        BrandLine::new()
                            .name(PRODUCT_NAME)
                            .child(HouseIcon::new().look(Look::new().size_4())),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .tabular(),
                            )
                            .child("Step 2 of 3, your organisation"),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .relative()
                            .mx_auto()
                            .flex()
                            .w_full()
                            .max_w(rems(48.0))
                            .flex_1()
                            .flex_col()
                            .justify_center(),
                    )
                    .role(Role::Main)
                    .child(
                        StepSwap::new()
                            .step_key(step())
                            .content(move || {
                                if is_form {
                                    Roots::new()
                                        .child(
                                            StepTitle::new()
                                                .title("Tell us about your organisation")
                                                .takes_focus(takes_focus)
                                                .child("People you invite see this when they join."),
                                        )
                                        .child(
                                            control::form(
                                                submit.clone(),
                                                div()
                                                    .look(Look::new().flex().flex_col().gap_6())
                                                    .child(
                                                        div()
                                                            .look(
                                                                Look::new()
                                                                    .bg(theme().card)
                                                                    .ring(theme().hairline, theme().border)
                                                                    .children_look(|look| {
                                                                        look
                                                                            .not_last(|look| {
                                                                                look.border_b(theme().hairline).border_color(theme().border)
                                                                            })
                                                                    })
                                                                    .rounded(theme().radius_xl)
                                                                    .px_5(),
                                                            )
                                                            .child(
                                                                Row::new()
                                                                    .label("Logo")
                                                                    .line("Shown in the menu and on invitations.")
                                                                    .child(
                                                                        LogoField::new(logo).initial(initial.clone()).color(color()),
                                                                    ),
                                                            )
                                                            .child(
                                                                Row::new()
                                                                    .label("Name")
                                                                    .line("The name people know you by.")
                                                                    .child(
                                                                        Field::new()
                                                                            .look(Look::new().gap_0())
                                                                            .invalid(has_name_error)
                                                                            .child(
                                                                                Input::new()
                                                                                    .aria_label("Organisation name")
                                                                                    .placeholder("Tidewater")
                                                                                    .readonly(is_saving())
                                                                                    .value(name())
                                                                                    .on_value_change(change_name.clone()),
                                                                            )
                                                                            .child(ErrorPresence::new().error(name_error())),
                                                                    ),
                                                            )
                                                            .child(
                                                                Row::new()
                                                                    .label("Address")
                                                                    .line(
                                                                        "Where your team signs in. Letters, digits and hyphens.",
                                                                    )
                                                                    .child(
                                                                        Field::new()
                                                                            .look(Look::new().gap_0())
                                                                            .invalid(has_address_error)
                                                                            .child(
                                                                                div()
                                                                                    .look(Look::new().flex().items_center().gap_2())
                                                                                    .child(
                                                                                        Input::new()
                                                                                            .look(Look::new().min_w_0().flex_1())
                                                                                            .aria_label("Organisation address")
                                                                                            .readonly(is_saving())
                                                                                            .value(current_address.clone())
                                                                                            .on_value_change(change_address.clone()),
                                                                                    )
                                                                                    .child(
                                                                                        div()
                                                                                            .look(
                                                                                                Look::new()
                                                                                                    .text_color(theme().muted_foreground)
                                                                                                    .flex_shrink_0()
                                                                                                    .text_xs()
                                                                                                    .line_height(rems(1.0)),
                                                                                            )
                                                                                            .child(format!(".{ADDRESS_HOST}")),
                                                                                    ),
                                                                            )
                                                                            .child(ErrorPresence::new().error(address_error()))
                                                                            .when(
                                                                                is_address_taken,
                                                                                |parent| {
                                                                                    parent
                                                                                        .child(
                                                                                            Button::new()
                                                                                                .look(
                                                                                                    Look::new()
                                                                                                        .mt_1()
                                                                                                        .h_auto()
                                                                                                        .w_fit()
                                                                                                        .px_0()
                                                                                                        .text_xs()
                                                                                                        .line_height(rems(1.0)),
                                                                                                )
                                                                                                .r#type("button")
                                                                                                .variant(ButtonVariant::Link)
                                                                                                .on_click({
                                                                                                    let is_address_own = is_address_own.clone();
                                                                                                    let set_address = set_address.clone();
                                                                                                    let suggested = suggested.clone();
                                                                                                    move |_| {
                                                                                                        is_address_own.set(true);
                                                                                                        set_address(suggested.clone());
                                                                                                        focus_title();
                                                                                                    }
                                                                                                })
                                                                                                .child(format!("Use {suggestion}")),
                                                                                        )
                                                                                },
                                                                            )
                                                                            .when(
                                                                                is_address_free,
                                                                                |parent| {
                                                                                    parent
                                                                                        .child(
                                                                                            div()
                                                                                                .look(
                                                                                                    Look::new()
                                                                                                        .text_color(theme().success_foreground)
                                                                                                        .flex()
                                                                                                        .items_center()
                                                                                                        .gap_1()
                                                                                                        .pt_1p5()
                                                                                                        .text_xs()
                                                                                                        .line_height(rems(1.0)),
                                                                                                )
                                                                                                .child(CheckIcon::new().look(Look::new().size_3p5()))
                                                                                                .child("This address is free"),
                                                                                        )
                                                                                },
                                                                            ),
                                                                    ),
                                                            )
                                                            .child(
                                                                Row::new()
                                                                    .label("Size")
                                                                    .line("Sets sensible limits for a start.")
                                                                    .child(
                                                                        ChoiceChips::new(&SIZES, size)
                                                                            .label("How many people work here?"),
                                                                    ),
                                                            )
                                                            .child(
                                                                Row::new()
                                                                    .label("Field of work")
                                                                    .line("Picks the first templates you see.")
                                                                    .child(
                                                                        ChoiceSelect::new(&INDUSTRIES)
                                                                            .look(Look::new().sm(|look| look.max_w_64()))
                                                                            .label("Field of work")
                                                                            .value(industry())
                                                                            .on_change({
                                                                                let industry = industry.clone();
                                                                                move |next: String| industry.set(next)
                                                                            }),
                                                                    ),
                                                            )
                                                            .child(
                                                                Row::new()
                                                                    .label("Colour")
                                                                    .line("Used behind the logo.")
                                                                    .child(ColorChoice::new(color).label("Pick one")),
                                                            ),
                                                    )
                                                    .child(
                                                        SubmitButton::new()
                                                            .look(Look::new().sm(|look| look.ml_auto().w_48()))
                                                            .label("Save and continue")
                                                            .working_label("Saving")
                                                            .is_working(is_saving()),
                                                    ),
                                            ),
                                        )
                                        .into_any_element()
                                } else {
                                    div()
                                        .look(
                                            Look::new()
                                                .bg(theme().card)
                                                .ring(theme().hairline, theme().border)
                                                .mx_auto()
                                                .flex()
                                                .w_full()
                                                .max_w_96()
                                                .flex_col()
                                                .items_center()
                                                .gap_5()
                                                .rounded(theme().radius_xl)
                                                .p_8()
                                                .text_center(),
                                        )
                                        .child(
                                            LogoTile::new()
                                                .initial(initial.clone())
                                                .color(color())
                                                .when_some(
                                                    logo(),
                                                    |parent, preview| parent.preview(preview),
                                                ),
                                        )
                                        .child(
                                            StepTitle::new()
                                                .title(format!("{} is saved", name.read().trim()))
                                                .takes_focus(true)
                                                .child(
                                                    div()
                                                        .look(Look::new())
                                                        .child(format!("{current_address}.{ADDRESS_HOST}")),
                                                )
                                                .child(div().child(format!("{size}, {industry}"))),
                                        )
                                        .child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .text_color(theme().muted_foreground)
                                                        .text_xs()
                                                        .line_height(rems(1.0)),
                                                )
                                                .child("Next you invite the people you work with."),
                                        )
                                        .child(
                                            Button::new()
                                                .look(Look::new().w_full())
                                                .variant(ButtonVariant::Outline)
                                                .size(ButtonSize::Lg)
                                                .on_click({
                                                    let step = step.clone();
                                                    move |_| step.set(FORM)
                                                })
                                                .child(PencilIcon::new())
                                                .child("Edit details"),
                                        )
                                        .into_any_element()
                                }
                            }),
                    ),
            )
    }
}
