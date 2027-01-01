use ndekoui_gpui::prelude::*;

fn skeleton() -> Look {
    let theme = theme();
    Look::new()
        .bg(theme.foreground.opacity(0.06))
        .rounded(theme.radius_md)
        .animate(Animation::Pulse)
}

pub struct Skeleton {
    key: Key,
    look: Look,
    children: Vec<AnyElement>,
}

component!(Skeleton);

impl Skeleton {
ndekoui_gpui::default_new!(Skeleton);
ndekoui_gpui::attributes!(Skeleton);
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            look: Look::new(),
            children: Vec::new(),
        }
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl ParentElement for Skeleton {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Skeleton {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        div()
            .id("skeleton")
            .look(cn([skeleton(), self.look]))
            .children(self.children)
    }
}
