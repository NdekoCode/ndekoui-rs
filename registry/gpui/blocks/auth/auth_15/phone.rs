use gpui::Role;
use ndekoui_gpui::prelude::*;

fn frame_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.08))
        .ring(theme().hairline, theme().foreground.opacity(0.15))
        .w_full()
        .max_w(rems(19.5))
        .rounded(rems(2.75))
        .p_2()
        .transition(Moves::OPACITY, 200, Curve::Default)
}

fn glass_look() -> Look {
    Look::new()
        .bg(theme().background)
        .relative()
        .flex()
        .h(rems(38.0))
        .flex_col()
        .overflow_hidden()
        .rounded(rems(2.25))
}

pub struct Phone {
    key: Key,
    label: &'static str,
    look: Look,
    children: Vec<AnyElement>,
}

component!(Phone);
ndekoui_gpui::default_new!(Phone);

#[allow(dead_code)]
impl Phone {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            label: "",
            look: Look::new(),
            children: Vec::new(),
        }
    }

    pub fn label(mut self, label: &'static str) -> Self {
        self.label = label;
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl ParentElement for Phone {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Phone {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            label,
            look,
            children,
            ..
        } = self;

        div().look(look).role(Role::Region).aria_label(label).child(
            div().look(frame_look()).child(
                div()
                    .look(glass_look())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .items_center()
                                    .justify_between()
                                    .px_7()
                                    .pt_4()
                                    .pb_2()
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .font_weight(FontWeight::MEDIUM)
                                    .tabular(),
                            )
                            .data("aria-hidden", true)
                            .child(div().child("9:41"))
                            .child(
                                div().look(
                                    Look::new()
                                        .bg(theme().foreground)
                                        .h_5()
                                        .w_16()
                                        .rounded_full(),
                                ),
                            )
                            .child(
                                div().look(
                                    Look::new()
                                        .border_color(theme().foreground.opacity(0.5))
                                        .h_2p5()
                                        .w_5()
                                        .rounded(px(3.0))
                                        .border_1(),
                                ),
                            ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .min_h_0()
                                    .flex_1()
                                    .flex_col()
                                    .px_6()
                                    .pt_4()
                                    .pb_6(),
                            )
                            .children(children),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .bg(theme().foreground.opacity(0.3))
                                    .absolute()
                                    .bottom_2()
                                    .left_1_2()
                                    .h_1()
                                    .w_24()
                                    .translate_x(relative(-0.5))
                                    .rounded_full(),
                            )
                            .data("aria-hidden", true),
                    ),
            ),
        )
    }
}
