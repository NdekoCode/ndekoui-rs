use gpui::Role;
use ndekoui_gpui::css::css_color;
use ndekoui_gpui::icons::{ArrowUpDownIcon, CheckIcon, XIcon};
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::color_picker::{Color, ColorPicker};
use crate::components::ui::input::Input;
use crate::components::ui::popover::{Popover, PopoverContent, PopoverTrigger};

use super::parts::surface::{card_look, chip_look, enter_look, fill_style_of, ratio_text_of};

fn chip_button_look() -> Look {
    Look::new()
        .size_8()
        .cursor_pointer()
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.4)))
}

fn pass_look() -> Look {
    Look::new()
        .bg(theme().success.opacity(0.1))
        .text_color(theme().success_foreground)
        .flex()
        .size_5()
        .items_center()
        .justify_center()
        .rounded_full()
        .svg_look(|look| look.size_3())
}

fn fail_look() -> Look {
    Look::new()
        .bg(theme().destructive.opacity(0.1))
        .text_color(theme().destructive_ink)
        .flex()
        .size_5()
        .items_center()
        .justify_center()
        .rounded_full()
        .svg_look(|look| look.size_3())
}

#[derive(Clone)]
struct Rule {
    label: &'static str,
    hint: &'static str,
    minimum: f64,
}

static RULES: [Rule; 4] = [
    Rule {
        label: "Body text, AA",
        hint: "4.5 to 1",
        minimum: 4.5,
    },
    Rule {
        label: "Body text, AAA",
        hint: "7 to 1",
        minimum: 7.0,
    },
    Rule {
        label: "Large text, AA",
        hint: "3 to 1, from 24 px",
        minimum: 3.0,
    },
    Rule {
        label: "Icons and borders",
        hint: "3 to 1",
        minimum: 3.0,
    },
];

fn first_ink() -> Color {
    Color::from_rgb(148, 113, 32)
}

fn first_ground() -> Color {
    Color::from_rgb(254, 249, 231)
}

fn at_lightness(ink: Color, lightness: f64) -> Color {
    let [hue, saturation, _] = ink.hsl();
    Color::from_hsl(hue, saturation, lightness)
}

fn suggestion_for(ink: Color, ground: Color) -> Option<Color> {
    let is_enough = ink.contrast_with(ground) >= 4.5;
    if is_enough {
        return None;
    }
    let [_, _, start] = ink.hsl();
    let mut distances = 1..=100;
    distances.find_map(|distance| {
        let gap = f64::from(distance) / 100.0;
        let darker = at_lightness(ink, (start - gap).max(0.0));
        let lighter = at_lightness(ink, (start + gap).min(1.0));
        let candidates = [darker, lighter];
        candidates
            .into_iter()
            .find(|color| color.contrast_with(ground) >= 4.5)
    })
}

fn sample_style_of(ink: Color, ground: Color) -> Look {
    let fill = fill_style_of(ground);
    let hex = ink.hex();
    cn([fill, Look::new().text_color(css_color(&hex))])
}

struct ColorInput {
    key: Key,
    label: &'static str,
    value: Color,
    on_change: EventHandler<Color>,
}

component!(ColorInput);

impl ColorInput {
    #[track_caller]
    pub fn new(value: Color) -> Self {
        Self {
            key: Key::here(),
            label: "",
            value,
            on_change: Callback::new(|_| {}),
        }
    }

    pub fn label(mut self, label: &'static str) -> Self {
        self.label = label;
        self
    }

    pub fn on_change(mut self, on_change: impl Fn(Color) + 'static) -> Self {
        self.on_change = Callback::new(on_change);
        self
    }
}

impl RenderOnce for ColorInput {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            label,
            value,
            on_change,
            ..
        } = self;

        let draft = use_signal(window, cx, || None::<String>);
        let shown = draft().unwrap_or(value.hex());
        let is_wrong = Color::parse(&shown).is_none();
        div()
            .look(Look::new().flex().flex_col().gap_1p5())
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
                    .look(Look::new().flex().gap_2())
                    .child(
                        Popover::new()
                            .child(
                                PopoverTrigger::new()
                                    .look(cn([
                                        cn([chip_look(), chip_button_look()]),
                                        fill_style_of(value),
                                    ]))
                                    .aria_label(format!("Choose the {label}")),
                            )
                            .child(
                                PopoverContent::new().look(Look::new().w_72().p_3()).child(
                                    ColorPicker::new()
                                        .value(value)
                                        .show_alpha(false)
                                        .on_value_change({
                                            let on_change = on_change.clone();
                                            move |next| on_change.call(next)
                                        }),
                                ),
                            ),
                    )
                    .child(
                        Input::new()
                            .look(Look::new().min_w_0().flex_1().tabular())
                            .aria_label(format!("{label} as a hex value"))
                            .aria_invalid(is_wrong)
                            .value(shown)
                            .on_value_change({
                                let draft = draft.clone();
                                move |next: String| {
                                    if let Some(color) = Color::parse(&next) {
                                        on_change.call(color);
                                    }
                                    draft.set(Some(next));
                                }
                            })
                            .on_blur(move |_| draft.set(None)),
                    ),
            )
    }
}

pub struct ColorPicker08 {
    key: Key,
}

component!(ColorPicker08);
ndekoui_gpui::default_new!(ColorPicker08);

#[allow(dead_code)]
impl ColorPicker08 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for ColorPicker08 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let ink = use_signal(window, cx, first_ink);
        let ground = use_signal(window, cx, first_ground);
        let ratio = ink().contrast_with(ground());
        let suggestion = suggestion_for(ink(), ground());
        let swap = {
            let ground = ground.clone();
            let ink = ink.clone();
            move |_| {
                let previous = *ink.peek();
                let next = *ground.peek();
                ink.set(next);
                ground.set(previous);
            }
        };
        div()
            .look(cn([
                card_look(),
                Look::new()
                    .flex()
                    .w_full()
                    .max_w(rems(28.0))
                    .flex_col()
                    .gap_5()
                    .p_4(),
            ]))
            .role(Role::Region)
            .aria_label("Contrast checker")
            .child(
                div()
                    .look(cn([
                        Look::new()
                            .ring(theme().hairline, theme().foreground.opacity(0.1))
                            .flex()
                            .flex_col()
                            .gap_1()
                            .rounded(theme().radius_lg)
                            .px_5()
                            .py_6()
                            .transition(Moves::COLORS, 150, Curve::Default),
                        sample_style_of(ink(), ground()),
                    ]))
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_2xl()
                                    .line_height(rems(2.0))
                                    .font_weight(FontWeight::SEMIBOLD),
                            )
                            .child("Opening hours"),
                    )
                    .child(
                        div()
                            .look(Look::new().text_sm().line_height(rems(1.25)))
                            .child(
                                "Monday to Friday from nine to seven, and on Saturday until noon.",
                            ),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .items_end()
                            .gap_2()
                            .max_sm(|look| look.flex_col().items_stretch()),
                    )
                    .child(div().look(Look::new().min_w_0().flex_1()).child(
                        ColorInput::new(ink()).label("Text").on_change({
                            let ink = ink.clone();
                            move |next| ink.set(next)
                        }),
                    ))
                    .child(
                        Button::new()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .max_sm(|look| look.self_center())
                                    .sm(|look| look.svg_look(|look| look.rotate(90.0))),
                            )
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::Icon)
                            .aria_label("Swap the two colors")
                            .on_click(swap)
                            .child(ArrowUpDownIcon::new()),
                    )
                    .child(
                        div().look(Look::new().min_w_0().flex_1()).child(
                            ColorInput::new(ground())
                                .label("Background")
                                .on_change(move |next| ground.set(next)),
                        ),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .items_baseline()
                            .justify_between()
                            .gap_3(),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child("Contrast ratio"),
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
                            .role(Role::Status)
                            .child(ratio_text_of(ratio)),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_2p5())
                    .role(Role::List)
                    .children(RULES.iter().map(|rule| {
                        div()
                            .id(rule.label)
                            .look(
                                Look::new()
                                    .flex()
                                    .items_center()
                                    .gap_2p5()
                                    .text_size(px(13.0)),
                            )
                            .map(|parent| {
                                if ratio >= rule.minimum {
                                    return parent.child(
                                        div()
                                            .look(pass_look())
                                            .role(Role::Image)
                                            .aria_label("Passes")
                                            .child(CheckIcon::new()),
                                    );
                                }
                                parent.child(
                                    div()
                                        .look(fail_look())
                                        .role(Role::Image)
                                        .aria_label("Fails")
                                        .child(XIcon::new()),
                                )
                            })
                            .child(div().child(rule.label))
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .ml_auto()
                                            .text_xs()
                                            .line_height(rems(1.0))
                                            .tabular(),
                                    )
                                    .child(rule.hint),
                            )
                    })),
            )
            .when_some(suggestion, |parent, color| {
                parent.child(
                    div()
                        .look(cn([
                            enter_look(),
                            Look::new()
                                .bg(theme().foreground.opacity(0.03))
                                .flex()
                                .items_center()
                                .gap_3()
                                .rounded(theme().radius_lg)
                                .p_2p5(),
                        ]))
                        .child(div().look(cn([
                            cn([chip_look(), Look::new().size_7()]),
                            fill_style_of(color),
                        ])))
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .min_w_0()
                                        .flex_1()
                                        .text_xs()
                                        .line_height(rems(1.0))
                                        .tabular(),
                                )
                                .child(format!(
                                    "The nearest text color that passes AA is {}",
                                    color.hex()
                                )),
                        )
                        .child(
                            Button::new()
                                .variant(ButtonVariant::Outline)
                                .size(ButtonSize::Sm)
                                .on_click(move |_| ink.set(color))
                                .child("Use it"),
                        ),
                )
            })
    }
}
