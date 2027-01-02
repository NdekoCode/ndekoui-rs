use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

fn chip_look() -> Look {
    Look::new()
        .ring(theme().hairline, theme().foreground.opacity(0.12))
        .max_w_full()
        .cursor_pointer()
        .truncate()
        .rounded_full()
        .px_2p5()
        .py_1()
        .text_left()
        .text_xs()
        .line_height(rems(1.0))
        .hover(|look| {
            look.bg(theme().foreground.opacity(0.05))
                .text_color(theme().foreground)
        })
        .focus_visible(|look| look.ring_color(theme().ring.opacity(0.25)))
}

fn chip_motion_look() -> Look {
    Look::new()
        .transition(Moves::COLORS | Moves::MOVE, 150, Curve::OutStrong)
        .focus_visible(|look| look.ring_width(px(3.0)))
        .active(|look| look.scale(0.97))
}

fn current_of(is_current: Option<bool>) -> Look {
    if is_current == Some(true) {
        return Look::new()
            .bg(theme().foreground.opacity(0.08))
            .text_color(theme().foreground);
    }
    Look::new().text_color(theme().muted_foreground)
}

fn pressed_of(is_current: Option<bool>) -> Option<String> {
    let is_current = is_current?;
    Some(is_current.to_string())
}

pub struct ChipButton {
    key: Key,
    on_click: Callback<()>,
    is_current: Option<bool>,
    children: Vec<AnyElement>,
}

component!(ChipButton);
ndekoui_gpui::default_new!(ChipButton);

#[allow(dead_code)]
impl ChipButton {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            on_click: Callback::new(|_| {}),
            is_current: None,
            children: Vec::new(),
        }
    }

    pub fn on_click(mut self, on_click: impl Fn(()) + 'static) -> Self {
        self.on_click = Callback::new(on_click);
        self
    }

    pub fn is_current(mut self, is_current: bool) -> Self {
        self.is_current = Some(is_current);
        self
    }
}

impl ParentElement for ChipButton {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for ChipButton {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            on_click,
            is_current,
            children,
            ..
        } = self;

        let looks = cn([chip_look(), chip_motion_look(), current_of(is_current)]);
        html::button()
            .look(looks)
            .aria_pressed(pressed_of(is_current).as_deref() == Some("true"))
            .on_click(move |_| on_click.call(()))
            .children(children)
    }
}
