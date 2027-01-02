use gpui::ClickEvent;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::toast;
use ndekoui_gpui::toast::ToastOptions;

use crate::components::ui::avatar::Avatar;

fn stage_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .w_full()
        .min_w_0()
        .max_w_64()
        .rounded(theme().radius_xl)
        .p_1p5()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
}

pub fn face_trigger_look() -> Look {
    Look::new()
        .flex()
        .h_11()
        .w_full()
        .min_w_0()
        .items_center()
        .gap_2p5()
        .rounded(theme().radius_md)
        .px_1p5()
        .text_left()
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| look.bg(theme().foreground.opacity(0.05)))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
        .when_data("popup-open", |look| {
            look.bg(theme().foreground.opacity(0.05))
        })
}

pub fn face_chevron_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .size_3p5()
        .flex_shrink_0()
}

pub fn notice(text: &'static str) -> impl Fn(ClickEvent) + Copy + 'static {
    move |_| {
        toast::message(text, ToastOptions::new());
    }
}

pub struct FaceStage {
    key: Key,
    children: Vec<AnyElement>,
}

component!(FaceStage);
ndekoui_gpui::default_new!(FaceStage);

#[allow(dead_code)]
impl FaceStage {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            children: Vec::new(),
        }
    }
}

impl ParentElement for FaceStage {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for FaceStage {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { children, .. } = self;

        div().look(stage_look()).children(children)
    }
}

pub struct Face {
    key: Key,
    name: String,
    hint: String,
    children: Vec<AnyElement>,
}

component!(Face);
ndekoui_gpui::default_new!(Face);

#[allow(dead_code)]
impl Face {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            name: String::new(),
            hint: String::new(),
            children: Vec::new(),
        }
    }

    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = name.into();
        self
    }

    pub fn hint(mut self, hint: impl Into<String>) -> Self {
        self.hint = hint.into();
        self
    }
}

impl ParentElement for Face {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Face {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            name,
            hint,
            children,
            ..
        } = self;

        div()
            .look(
                Look::new()
                    .flex()
                    .min_w_0()
                    .flex_1()
                    .items_center()
                    .gap_2p5(),
            )
            .child(
                div()
                    .look(Look::new().relative().flex().flex_shrink_0())
                    .child(Avatar::new().look(Look::new().size_7()).seed(name.clone()))
                    .children(children),
            )
            .child(
                div()
                    .look(Look::new().flex().min_w_0().flex_1().flex_col())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .truncate()
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(name),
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
                            .child(hint),
                    ),
            )
            .into_any_element()
    }
}
