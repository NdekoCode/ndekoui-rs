use gpui::ClickEvent;
use ndekoui_gpui::icons::{CheckIcon, ChevronDownIcon, ChevronUpIcon, LinkIcon, XIcon};
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::kbd::Kbd;
use crate::components::ui::sheet::SheetClose;
use crate::components::ui::tooltip::{
    TOOLTIP_GLIDE_CLOSE_DELAY, Tooltip, TooltipContent, TooltipPayload, TooltipStore,
    TooltipTrigger, use_tooltip_handle,
};

use super::motion_parts::Swap;
use super::use_copied::use_copied;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct TaskStepHint {
    label: &'static str,
    shortcut: &'static str,
}

const PREVIOUS_TASK_HINT: TaskStepHint = TaskStepHint {
    label: "Previous task",
    shortcut: "K",
};

const NEXT_TASK_HINT: TaskStepHint = TaskStepHint {
    label: "Next task",
    shortcut: "J",
};

fn copy_label_of(is_copied: bool) -> &'static str {
    if is_copied {
        return "Link copied";
    }
    "Copy link"
}

pub struct DrawerBar {
    key: Key,
    position: usize,
    total: usize,
    link: String,
    on_previous: EventHandler<()>,
    on_next: EventHandler<()>,
}

component!(DrawerBar);
ndekoui_gpui::default_new!(DrawerBar);

#[allow(dead_code)]
impl DrawerBar {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            position: 0,
            total: 0,
            link: String::new(),
            on_previous: Callback::new(|_| {}),
            on_next: Callback::new(|_| {}),
        }
    }

    pub fn position(mut self, position: usize) -> Self {
        self.position = position;
        self
    }

    pub fn total(mut self, total: usize) -> Self {
        self.total = total;
        self
    }

    pub fn link(mut self, link: impl Into<String>) -> Self {
        self.link = link.into();
        self
    }

    pub fn on_previous(mut self, on_previous: impl Fn(()) + 'static) -> Self {
        self.on_previous = Callback::new(on_previous);
        self
    }

    pub fn on_next(mut self, on_next: impl Fn(()) + 'static) -> Self {
        self.on_next = Callback::new(on_next);
        self
    }
}

impl RenderOnce for DrawerBar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            position,
            total,
            link,
            on_previous,
            on_next,
            ..
        } = self;

        let copied = use_copied(window, cx);
        let is_copied = (copied.is_copied)();
        let is_first = position <= 1;
        let is_last = position >= total;
        let step_hint = use_tooltip_handle::<TaskStepHint>(window, cx);
        let hint = step_hint.payload();
        let icon_button = button_variants(ButtonVariant::Ghost, ButtonSize::IconSm);
        let copy_link = move |_: ClickEvent| copied.copy(link.clone());
        div()
            .look(
                Look::new()
                    .flex()
                    .h_12()
                    .flex_shrink_0()
                    .items_center()
                    .gap_1()
                    .px_3(),
            )
            .child(
                TooltipTrigger::new()
                    .look(icon_button.clone())
                    .handle(TooltipStore::from(step_hint))
                    .payload(TooltipPayload::new(PREVIOUS_TASK_HINT))
                    .close_delay(TOOLTIP_GLIDE_CLOSE_DELAY)
                    .button_disabled(is_first)
                    .aria_label("Previous task")
                    .on_click(move |_| on_previous.call(()))
                    .child(ChevronUpIcon::new()),
            )
            .child(
                TooltipTrigger::new()
                    .look(icon_button.clone())
                    .handle(TooltipStore::from(step_hint))
                    .payload(TooltipPayload::new(NEXT_TASK_HINT))
                    .close_delay(TOOLTIP_GLIDE_CLOSE_DELAY)
                    .button_disabled(is_last)
                    .aria_label("Next task")
                    .on_click(move |_| on_next.call(()))
                    .child(ChevronDownIcon::new()),
            )
            .child(
                Tooltip::new().handle(TooltipStore::from(step_hint)).child(
                    TooltipContent::new()
                        .glide(true)
                        .when_some(hint, |parent, hint| {
                            parent
                                .child(format!("{} ", hint.label))
                                .child(Kbd::new().child(hint.shortcut.to_string()))
                        }),
                ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .ml_1()
                            .text_xs()
                            .line_height(rems(1.0))
                            .tabular(),
                    )
                    .child(format!("{position} of {total}")),
            )
            .child(
                div()
                    .look(Look::new().ml_auto().flex().items_center().gap_1())
                    .child(
                        Button::new()
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::IconSm)
                            .aria_label(copy_label_of(is_copied))
                            .on_click(copy_link)
                            .child(Swap::new().swap_key(is_copied.to_string()).content(
                                move || {
                                    if is_copied {
                                        CheckIcon::new()
                                            .look(
                                                Look::new().text_color(theme().success_foreground),
                                            )
                                            .into_any_element()
                                    } else {
                                        LinkIcon::new().into_any_element()
                                    }
                                },
                            )),
                    )
                    .child(
                        SheetClose::new()
                            .look(icon_button)
                            .aria_label("Close")
                            .child(XIcon::new()),
                    ),
            )
    }
}
