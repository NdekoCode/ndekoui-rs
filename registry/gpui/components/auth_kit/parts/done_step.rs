use gpui::Role;
use ndekoui_gpui::prelude::*;

use crate::components::ui::auth_card::AuthHead;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::status_orb::{StatusOrb, StatusOrbTone};

pub struct DoneStep {
    key: Key,
    title: String,
    action: String,
    on_action: EventHandler<()>,
    children: Vec<AnyElement>,
}

component!(DoneStep);
ndekoui_gpui::default_new!(DoneStep);

#[allow(dead_code)]
impl DoneStep {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            title: String::new(),
            action: String::new(),
            on_action: Callback::new(|_| {}),
            children: Vec::new(),
        }
    }

    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = title.into();
        self
    }

    pub fn action(mut self, action: impl Into<String>) -> Self {
        self.action = action.into();
        self
    }

    pub fn on_action(mut self, on_action: impl Fn(()) + 'static) -> Self {
        self.on_action = Callback::new(on_action);
        self
    }
}

impl ParentElement for DoneStep {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for DoneStep {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            title,
            action,
            on_action,
            children,
            ..
        } = self;

        div()
            .look(Look::new().flex().flex_col().gap_6())
            .child(
                div().look(Look::new()).role(Role::Status).child(
                    AuthHead::new()
                        .mark(
                            StatusOrb::new()
                                .tone(StatusOrbTone::Success)
                                .into_any_element(),
                        )
                        .title(title)
                        .children(children),
                ),
            )
            .child(
                Button::new()
                    .look(Look::new().w_full())
                    .r#type("button")
                    .variant(ButtonVariant::Outline)
                    .size(ButtonSize::Lg)
                    .on_click(move |_| on_action.call(()))
                    .child(action),
            )
            .into_any_element()
    }
}
