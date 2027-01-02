use gpui::Empty;
use ndekoui_gpui::prelude::*;

use crate::components::lib::demonstration::pressed_quiet_of;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

pub struct SettledLine {
    key: Key,
    icon: AnyElement,
    action_label: &'static str,
    action_icon: AnyElement,
    on_action: EventHandler<()>,
    is_action_pressed: bool,
    look: Look,
    children: Vec<AnyElement>,
}

component!(SettledLine);
ndekoui_gpui::default_new!(SettledLine);

#[allow(dead_code)]
impl SettledLine {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            icon: Empty.into_any_element(),
            action_label: "",
            action_icon: Empty.into_any_element(),
            on_action: Callback::new(|_| {}),
            is_action_pressed: false,
            look: Look::new(),
            children: Vec::new(),
        }
    }

    pub fn icon(mut self, icon: impl IntoElement) -> Self {
        self.icon = icon.into_any_element();
        self
    }

    pub fn action_label(mut self, action_label: &'static str) -> Self {
        self.action_label = action_label;
        self
    }

    pub fn action_icon(mut self, action_icon: impl IntoElement) -> Self {
        self.action_icon = action_icon.into_any_element();
        self
    }

    pub fn on_action(mut self, on_action: impl Fn(()) + 'static) -> Self {
        self.on_action = Callback::new(on_action);
        self
    }

    pub fn is_action_pressed(mut self, is_action_pressed: bool) -> Self {
        self.is_action_pressed = is_action_pressed;
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl ParentElement for SettledLine {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for SettledLine {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            icon,
            action_label,
            action_icon,
            on_action,
            is_action_pressed,
            look,
            children,
            ..
        } = self;

        let looks = cn([
            Look::new()
                .flex()
                .items_start()
                .gap_2p5()
                .py_2p5()
                .pl_3p5()
                .pr_2p5()
                .text_size(px(13.0)),
            look,
        ]);
        let pressed = pressed_quiet_of(is_action_pressed);
        let action_look = cn([
            Look::new()
                .text_color(theme().muted_foreground)
                .flex_shrink_0(),
            pressed,
        ]);
        div()
            .look(looks)
            .child(
                div()
                    .look(Look::new().mt_1().flex().flex_shrink_0().items_center())
                    .child(icon),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .min_w_0()
                            .flex_1()
                            .py_1()
                            .line_height(rems(1.25)),
                    )
                    .children(children),
            )
            .child(
                Button::new()
                    .look(action_look)
                    .r#type("button")
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::Sm)
                    .data("hand-off", true)
                    .on_click(move |_| on_action.call(()))
                    .child(action_icon)
                    .child(action_label),
            )
    }
}
