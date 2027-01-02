use ndekoui_gpui::prelude::*;

pub struct CalendarDndProvider {
    key: Key,
    children: Vec<AnyElement>,
}

component!(CalendarDndProvider);
ndekoui_gpui::default_new!(CalendarDndProvider);

#[allow(dead_code)]
impl CalendarDndProvider {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            children: Vec::new(),
        }
    }
}

impl ParentElement for CalendarDndProvider {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for CalendarDndProvider {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { children, .. } = self;

        // The provider has no box of its own on the web: its children fill the calendar.
        let look = Look::new().flex().flex_col().flex_grow(1.0).min_h_0();
        div().look(look).children(children).into_any_element()
    }
}
