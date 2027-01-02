use ndekoui_gpui::prelude::*;

use crate::components::ui::chat_system_message::{
    SystemMessage, SystemMessageCta, SystemMessageCtaVariant, SystemMessageVariant,
};

pub struct SystemMessageDemo {
    key: Key,
}

component!(SystemMessageDemo);
ndekoui_gpui::default_new!(SystemMessageDemo);

#[allow(dead_code)]
impl SystemMessageDemo {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for SystemMessageDemo {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let reconnect = SystemMessageCta {
            label: "Reconnect".to_string(),
            on_click: None,
            variant: SystemMessageCtaVariant::Outline,
        };
        let try_again = SystemMessageCta {
            label: "Try again".to_string(),
            on_click: None,
            variant: SystemMessageCtaVariant::Solid,
        };

        div()
            .look(
                Look::new()
                    .flex()
                    .w_full()
                    .max_w(rems(28.0))
                    .flex_col()
                    .gap_2(),
            )
            .child(
                SystemMessage::new()
                    .cta(reconnect)
                    .child("The assistant lost its access to Atlas Docs"),
            )
            .child(
                SystemMessage::new()
                    .variant(SystemMessageVariant::Warning)
                    .fill(true)
                    .child("Two messages left on the free plan today"),
            )
            .child(
                SystemMessage::new()
                    .variant(SystemMessageVariant::Error)
                    .fill(true)
                    .cta(try_again)
                    .child("The reply could not be written"),
            )
    }
}
