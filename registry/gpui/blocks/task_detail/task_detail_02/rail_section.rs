use gpui::ClickEvent;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::ChevronDownIcon;
use ndekoui_gpui::prelude::*;

use crate::components::ui::animated_size::AnimatedSize;

fn chevron_look_of(is_open: bool) -> Look {
    let is_closed = !is_open;
    let closed_look = is_closed.then(|| Look::new().rotate(-90.0));
    let closed_looks = closed_look.unwrap_or_default();
    cn([
        Look::new()
            .size_3p5()
            .transition(Moves::MOVE, 200, Curve::OutStrong),
        closed_looks,
    ])
}

pub struct RailSection {
    key: Key,
    title: &'static str,
    children: Vec<AnyElement>,
}

component!(RailSection);
ndekoui_gpui::default_new!(RailSection);

#[allow(dead_code)]
impl RailSection {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            title: "",
            children: Vec::new(),
        }
    }

    pub fn title(mut self, title: &'static str) -> Self {
        self.title = title;
        self
    }
}

impl ParentElement for RailSection {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for RailSection {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            title, children, ..
        } = self;

        let is_open = use_signal(window, cx, || true);
        let is_expanded = is_open();
        let toggle = move |_: ClickEvent| {
            let was_open = *is_open.peek();
            is_open.set(!was_open);
        };
        div()
            .look(
                Look::new()
                    .hairline_b()
                    .border_color(theme().border)
                    .py_3()
                    .at_container(px(1024.0), |look| look.px_5()),
            )
            .child(
                html::button()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .flex()
                            .h_7()
                            .w_full()
                            .cursor_pointer()
                            .items_center()
                            .justify_between()
                            .rounded(theme().radius_md)
                            .text_xs()
                            .line_height(rems(1.0))
                            .font_weight(FontWeight::MEDIUM)
                            .hover(|look| look.text_color(theme().foreground))
                            .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25))),
                    )
                    .aria_expanded(is_expanded)
                    .on_click(toggle)
                    .child(title)
                    .child(ChevronDownIcon::new().look(chevron_look_of(is_expanded))),
            )
            .child(AnimatedSize::new().child(div().when(is_expanded, |parent| {
                parent.child(div().look(Look::new().pt_1().pb_1()).children(children))
            })))
    }
}
