use ndekoui_gpui::icons::GoogleBrandIcon;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::{html, paint};

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::checkbox::Checkbox;
use crate::components::ui::dialog::{
    Dialog, DialogContent, DialogDescription, DialogHeader, DialogTitle, DialogTrigger,
};
use crate::components::ui::input::Input;
use crate::components::ui::label::Label;

fn brand_style_look() -> Look {
    Look::new().var("gem", theme().primary)
}

fn link_look() -> Look {
    Look::new()
        .text_color(theme().primary_ink)
        .rounded(theme().radius_sm)
        .text_size(px(13.0))
        .font_weight(FontWeight::MEDIUM)
        .hover(|look| look.underline())
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

fn or_divider_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .flex()
        .items_center()
        .gap_3()
        .text_xs()
        .line_height(rems(1.0))
        .before(|look| look.h(theme().hairline).flex_1().bg(theme().border))
        .after(|look| look.h(theme().hairline).flex_1().bg(theme().border))
}

struct AcmeMark {
    key: Key,
}

component!(AcmeMark);

impl AcmeMark {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for AcmeMark {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(cn([
                brand_style_look(),
                Look::new()
                    .using(|look, vars| look.gem_plate(vars.color_or("gem", vars.current())))
                    .flex()
                    .size_10()
                    .flex_shrink_0()
                    .items_center()
                    .justify_center()
                    .rounded(theme().radius_xl),
            ]))
            .data("aria-hidden", true)
            .child(
                paint::vector(24.0, 24.0)
                    .look(cn([
                        Look::new().stroke_width(px(2.25)),
                        Look::new().using(|look, vars| look.stroke(vars.current())),
                        Look::new().size_5(),
                    ]))
                    .shape(
                        paint::path("M12 4.5 20 19H4l8-14.5Z")
                            .attribute("fill", "none")
                            .attribute("stroke-linecap", "round")
                            .attribute("stroke-linejoin", "round"),
                    )
                    .shape(
                        paint::path("M8.75 14h6.5")
                            .attribute("fill", "none")
                            .attribute("stroke-linecap", "round")
                            .attribute("stroke-linejoin", "round"),
                    ),
            )
    }
}

pub struct Dialog14 {
    key: Key,
}

component!(Dialog14);
ndekoui_gpui::default_new!(Dialog14);

#[allow(dead_code)]
impl Dialog14 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Dialog14 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = use_id(window, cx);
        let email_id = format!("{id}-email");
        let password_id = format!("{id}-password");
        let remember_id = format!("{id}-remember");
        let look = button_variants(ButtonVariant::Outline, ButtonSize::Default);
        Dialog::new()
            .child(DialogTrigger::new().look(look).child("Sign in"))
            .child(
                DialogContent::new()
                    .look(Look::new().max_w(rems(28.0)))
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().items_center().gap_4())
                            .child(AcmeMark::new())
                            .child(
                                DialogHeader::new()
                                    .look(Look::new().px_8().text_center())
                                    .child(DialogTitle::new().child("Welcome back"))
                                    .child(DialogDescription::new().child(
                                        "Sign in with the email and password of your Acme account.",
                                    )),
                            ),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().gap_5())
                            .child(
                                div()
                                    .look(Look::new().flex().flex_col().gap_4())
                                    .child(
                                        div()
                                            .look(Look::new().grid().gap_2())
                                            .child(
                                                Label::new().r#for(email_id.clone()).child("Email"),
                                            )
                                            .child(
                                                Input::new()
                                                    .id(email_id)
                                                    .r#type("email")
                                                    .placeholder("amara@example.com")
                                                    .required(true),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .look(Look::new().grid().gap_2())
                                            .child(
                                                Label::new()
                                                    .r#for(password_id.clone())
                                                    .child("Password"),
                                            )
                                            .child(
                                                Input::new()
                                                    .id(password_id)
                                                    .r#type("password")
                                                    .placeholder("Your password")
                                                    .required(true),
                                            ),
                                    ),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new().flex().items_center().justify_between().gap_2(),
                                    )
                                    .child(
                                        div()
                                            .look(Look::new().flex().items_center().gap_2())
                                            .child(Checkbox::new().id(remember_id.clone()))
                                            .child(
                                                Label::new()
                                                    .look(
                                                        Look::new()
                                                            .text_color(theme().muted_foreground)
                                                            .font_weight(FontWeight::NORMAL),
                                                    )
                                                    .r#for(remember_id)
                                                    .child("Remember me"),
                                            ),
                                    )
                                    .child(
                                        html::anchor()
                                            .look(link_look())
                                            .href("#")
                                            .child("Forgot password?"),
                                    ),
                            )
                            .child(
                                Button::new()
                                    .look(Look::new().w_full())
                                    .r#type("button")
                                    .size(ButtonSize::Lg)
                                    .child("Sign in"),
                            ),
                    )
                    .child(div().look(or_divider_look()).child("or"))
                    .child(
                        Button::new()
                            .variant(ButtonVariant::Outline)
                            .size(ButtonSize::Lg)
                            .child(GoogleBrandIcon::new())
                            .child("Sign in with Google"),
                    ),
            )
    }
}
