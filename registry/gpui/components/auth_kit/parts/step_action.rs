use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

fn variant_of(is_quiet: bool) -> ButtonVariant {
    if is_quiet {
        return ButtonVariant::Ghost;
    }
    ButtonVariant::Outline
}

pub struct StepAction {
    key: Key,
    is_quiet: bool,
    disabled: bool,
    on_action: EventHandler<()>,
    children: Vec<AnyElement>,
}

component!(StepAction);
ndekoui_gpui::default_new!(StepAction);

#[allow(dead_code)]
impl StepAction {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            is_quiet: false,
            disabled: false,
            on_action: Callback::new(|_| {}),
            children: Vec::new(),
        }
    }

    pub fn is_quiet(mut self, is_quiet: bool) -> Self {
        self.is_quiet = is_quiet;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn on_action(mut self, on_action: impl Fn(()) + 'static) -> Self {
        self.on_action = Callback::new(on_action);
        self
    }
}

impl ParentElement for StepAction {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for StepAction {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            is_quiet,
            disabled,
            on_action,
            children,
            ..
        } = self;

        Button::new()
            .look(Look::new().w_full())
            .r#type("button")
            .variant(variant_of(is_quiet))
            .size(ButtonSize::Lg)
            .disabled(disabled)
            .on_click(move |_| on_action.call(()))
            .children(children)
    }
}
