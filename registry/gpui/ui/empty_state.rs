use ndekoui_gpui::prelude::*;

fn shell() -> Look {
    Look::new()
        .flex()
        .w_full()
        .flex_col()
        .items_center()
        .justify_center()
        .gap_4()
        .px_6()
        .py_10()
        .text_center()
}

fn icon_tile() -> Look {
    let theme = theme();
    Look::new()
        .flex()
        .size_10()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .rounded(theme.radius_xl)
        .bg(theme.foreground.opacity(0.05))
        .text_color(theme.muted_foreground)
        .svg_default(|look| look.size_5())
}

fn words() -> Look {
    Look::new().flex().max_w(rems(20.0)).flex_col().gap_1()
}

fn title() -> Look {
    Look::new()
        .text_size(rems(0.875))
        .line_height(relative(1.25 / 0.875))
        .font_weight(FontWeight::MEDIUM)
        .balance()
}

fn description() -> Look {
    Look::new()
        .text_size(px(13.0))
        .line_height(relative(1.5))
        .text_color(theme().muted_foreground)
}

fn actions() -> Look {
    Look::new()
        .flex()
        .flex_wrap()
        .items_center()
        .justify_center()
        .gap_2()
}

pub struct EmptyState {
    key: Key,
    title: SharedString,
    description: Option<SharedString>,
    icon: Option<AnyElement>,
    look: Look,
    children: Vec<AnyElement>,
}

component!(EmptyState);

#[allow(dead_code, reason = "a project uses only some of the parts")]
impl EmptyState {
    #[track_caller]
    #[allow(clippy::new_without_default)]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            title: SharedString::default(),
            description: None,
            icon: None,
            look: Look::new(),
            children: Vec::new(),
        }
    }

    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = title.into();
        self
    }

    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    pub fn icon(mut self, icon: impl IntoElement) -> Self {
        self.icon = Some(icon.into_any_element());
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl ParentElement for EmptyState {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for EmptyState {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let icon = self.icon.map(|icon| div().look(icon_tile()).child(icon));
        let description = self
            .description
            .map(|text| div().look(description()).child(text));
        let words = div()
            .look(words())
            .child(div().look(title()).child(self.title))
            .children(description);
        let has_actions = !self.children.is_empty();
        let actions = has_actions.then(|| div().look(actions()).children(self.children));
        div()
            .id("empty-state")
            .look(cn([shell(), self.look]))
            .children(icon)
            .child(words)
            .children(actions)
    }
}
