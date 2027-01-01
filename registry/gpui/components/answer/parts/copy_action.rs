use gpui::ClickEvent;
use ndekoui_gpui::clipboard::write_text;
use ndekoui_gpui::icons::{CheckIcon, CopyIcon};
use ndekoui_gpui::prelude::*;

use crate::components::hooks::use_timeouts::use_timeouts;
use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::tooltip::{Tooltip, TooltipContent, TooltipTrigger};

const COPIED_FOR_MS: u64 = 1500;

fn accessible_label_of(is_copied: bool, label: &str) -> String {
    if is_copied {
        return "Copied".to_string();
    }
    label.to_string()
}

fn glyph_of(is_copied: bool) -> AnyElement {
    if is_copied {
        return CheckIcon::new()
            .look(Look::new().size_3p5())
            .into_any_element();
    }
    CopyIcon::new()
        .look(Look::new().size_3p5())
        .into_any_element()
}

pub struct CopyAction {
    key: Key,
    text: String,
    label: &'static str,
    tooltip: &'static str,
    on_copied: Option<EventHandler<()>>,
    look: Option<Look>,
}

component!(CopyAction);
ndekoui_gpui::default_new!(CopyAction);

#[allow(dead_code)]
impl CopyAction {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            text: String::new(),
            label: "",
            tooltip: "",
            on_copied: None,
            look: None,
        }
    }

    pub fn text(mut self, text: impl Into<String>) -> Self {
        self.text = text.into();
        self
    }

    pub fn label(mut self, label: &'static str) -> Self {
        self.label = label;
        self
    }

    pub fn tooltip(mut self, tooltip: &'static str) -> Self {
        self.tooltip = tooltip;
        self
    }

    pub fn on_copied(mut self, on_copied: impl Fn(()) + 'static) -> Self {
        self.on_copied = Some(Callback::new(on_copied));
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = Some(look);
        self
    }
}

impl RenderOnce for CopyAction {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            text,
            label,
            tooltip,
            on_copied,
            look,
            ..
        } = self;

        let is_copied = use_signal(window, cx, || false);
        let timeouts = use_timeouts(window, cx);
        let copied = is_copied();
        let accessible_label = accessible_label_of(copied, label);
        let glyph_key = copied.to_string();
        let caller_looks = look.unwrap_or_default();
        let own_look = button_variants(ButtonVariant::Ghost, ButtonSize::IconSm);
        let looks = cn([
            own_look,
            Look::new().text_color(theme().muted_foreground),
            caller_looks,
        ]);
        let copy = move |_: ClickEvent| {
            let copied_text = text.clone();
            spawn({
                let is_copied = is_copied.clone();
                let on_copied = on_copied.clone();
                let timeouts = timeouts.clone();
                async move {
                    let is_written = write_text(copied_text).await;
                    if !is_written {
                        return;
                    }
                    is_copied.set(true);
                    if let Some(on_copied) = on_copied {
                        on_copied.call(());
                    }
                    timeouts.schedule(move || is_copied.set(false), COPIED_FOR_MS);
                }
            });
        };
        Tooltip::new()
            .child(
                TooltipTrigger::new()
                    .look(looks)
                    .on_click(copy)
                    .aria_label(accessible_label)
                    .child(
                        Swap::new()
                            .swap_key(glyph_key)
                            .content(move || glyph_of(copied)),
                    ),
            )
            .child(TooltipContent::new().child(tooltip))
    }
}
