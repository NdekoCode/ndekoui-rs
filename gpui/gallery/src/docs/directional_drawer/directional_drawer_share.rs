use ndekoui_gpui::icons::{Icon, LinkIcon, MailIcon, MessageCircleIcon, Share2Icon};
use ndekoui_gpui::prelude::*;

use crate::components::core::directional_drawer::{
    DirectionalDrawer, DirectionalDrawerClose, DirectionalDrawerContent,
    DirectionalDrawerDescription, DirectionalDrawerHeader, DirectionalDrawerTitle,
    DirectionalDrawerTrigger, DrawerSide,
};
use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};

struct ShareTarget {
    name: &'static str,
    icon: Icon,
}

const TARGETS: [ShareTarget; 3] = [
    ShareTarget {
        name: "Copy link",
        icon: LinkIcon,
    },
    ShareTarget {
        name: "Send by email",
        icon: MailIcon,
    },
    ShareTarget {
        name: "Send in a message",
        icon: MessageCircleIcon,
    },
];

fn row_look() -> Look {
    Look::new()
        .flex()
        .w_full()
        .cursor_pointer()
        .items_center()
        .gap_3()
        .rounded(theme().radius_md)
        .px_2()
        .py_2()
        .text_left()
        .text_size(px(13.0))
        .hover(|look| look.bg(theme().foreground.opacity(0.05)))
        .focus_visible(|look| look.outline(px(2.0), theme().ring))
}

fn share_row(target: ShareTarget) -> AnyElement {
    let draw_icon = target.icon;

    DirectionalDrawerClose::new()
        .look(row_look())
        .child(
            div()
                .look(
                    Look::new()
                        .keycap_3d()
                        .text_color(theme().muted_foreground)
                        .size_8()
                        .flex()
                        .flex_col()
                        .items_center()
                        .justify_center()
                        .rounded(theme().radius_lg),
                )
                .child(
                    draw_icon
                        .draw()
                        .look(Look::new().size_4())
                        .into_any_element(),
                ),
        )
        .child(
            div()
                .look(
                    Look::new()
                        .text_color(theme().foreground)
                        .flex_1()
                        .font_weight(FontWeight::MEDIUM),
                )
                .child(target.name),
        )
        .into_any_element()
}

pub struct DirectionalDrawerShare {
    key: Key,
}

component!(DirectionalDrawerShare);
ndekoui_gpui::default_new!(DirectionalDrawerShare);

#[allow(dead_code)]
impl DirectionalDrawerShare {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for DirectionalDrawerShare {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        DirectionalDrawer::new()
            .child(
                DirectionalDrawerTrigger::new()
                    .look(button_variants(
                        ButtonVariant::default(),
                        ButtonSize::default(),
                    ))
                    .child(Share2Icon::new())
                    .child("Share"),
            )
            .child(
                DirectionalDrawerContent::new()
                    .look(Look::new().mx_auto().max_w(rems(28.0)).gap_3().pt_8())
                    .side(DrawerSide::Bottom)
                    .child(
                        DirectionalDrawerHeader::new()
                            .child(DirectionalDrawerTitle::new().child("Share Q4 planning"))
                            .child(DirectionalDrawerDescription::new().child(
                                "People with the link can view the page and leave comments",
                            )),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().flex_col())
                            .children(TARGETS.into_iter().map(|target| share_row(target))),
                    ),
            )
    }
}
