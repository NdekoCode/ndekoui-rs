use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

fn droppable_cell_look() -> Look {
    Look::new()
        .flex()
        .h_full()
        .flex_col()
        .overflow_hidden()
        .px_0p5()
        .py_1()
        .transition(Moves::COLORS, 150, Curve::Default)
        .when_data("dragging", |look| look.bg(theme().primary.opacity(0.06)))
        .sm(|look| look.px_1())
}

pub struct DroppableCell {
    key: Key,
    look: Look,
    style: Option<Look>,
    on_click: EventHandler<()>,
    children: Vec<AnyElement>,
}

component!(DroppableCell);
ndekoui_gpui::default_new!(DroppableCell);

#[allow(dead_code)]
impl DroppableCell {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            look: Look::new(),
            style: None,
            on_click: Callback::new(|_| {}),
            children: Vec::new(),
        }
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }

    pub fn style(mut self, style: Look) -> Self {
        self.style = Some(style);
        self
    }

    pub fn on_click(mut self, on_click: impl Fn(()) + 'static) -> Self {
        self.on_click = Callback::new(on_click);
        self
    }
}

impl ParentElement for DroppableCell {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for DroppableCell {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            look,
            style,
            on_click,
            children,
            ..
        } = self;

        let looks = cn([droppable_cell_look(), look]);
        html::tag()
            .look(cn([style.unwrap_or_default(), looks]))
            .on_click(move |_| on_click.call(()))
            .children(children)
    }
}
