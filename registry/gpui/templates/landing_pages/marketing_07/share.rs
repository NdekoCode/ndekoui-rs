use gpui::Role;
use ndekoui_gpui::clipboard::write_text;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{CheckIcon, CopyIcon, MailIcon, ShareIcon};
use ndekoui_gpui::prelude::*;

use crate::components::core::motion_number::MotionNumber;
use crate::components::hooks::use_kept_height::use_kept_height;
use crate::components::hooks::use_session::{Session, use_session};
use crate::components::hooks::use_timeouts::{Timeouts, use_timeouts};
use crate::components::lib::agent_run::SeriesSlot;
use crate::components::lib::demonstration::{pressed_quiet_of, spoken_unless};
use crate::components::lib::recipes::ControlSize;
use crate::components::ui::avatar::Avatar;
use crate::components::ui::brand_tile::{BrandTile, BrandTileSize};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::input::Input;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::settle::SettleItem;

use super::data::{NETWORKS, SHARE};
use super::pop_shape::{PopShape, ShapeKind};
use super::reveal::Reveal;
use super::share_session::{COPY_PRESS_KEY, MEMBER_TOTAL, ShareAction, ShareState, session};

const COPIED_FOR_MS: u64 = 1600;

fn panel_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .flex()
        .flex_col()
        .gap_6()
        .rounded(theme().radius_xl)
        .p_5()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
        .at_container(px(768.0), |look| look.p_6())
        .dark(|look| look.bg(theme().foreground.opacity(0.04)))
}

fn invited_look() -> Look {
    Look::new()
        .border_color(theme().foreground.opacity(0.25))
        .text_color(theme().muted_foreground)
        .bg(theme().card)
        .ring(px(2.0), theme().card)
        .flex()
        .size_9()
        .items_center()
        .justify_center()
        .rounded_full()
        .border_1()
        .border_dashed()
}

fn invite_url() -> String {
    format!("https://{}", SHARE.link)
}

fn announcement_of(is_copied: bool, joined: usize) -> String {
    if is_copied {
        return "Invite link copied".to_string();
    }
    format!("{joined} of {MEMBER_TOTAL} have joined")
}

fn joined_members_of(joined: usize) -> Vec<&'static str> {
    let mut everyone = SHARE.members.to_vec();
    everyone.push(SHARE.invited);
    everyone.truncate(joined);
    everyone
}

fn copy_label_of(is_copied: bool) -> AnyElement {
    if is_copied {
        return div()
            .look(Look::new().flex().items_center().gap_1p5())
            .child(CheckIcon::new())
            .child("Copied")
            .into_any_element();
    }
    div()
        .look(Look::new().flex().items_center().gap_1p5())
        .child(CopyIcon::new())
        .child(SHARE.copy_label)
        .into_any_element()
}

async fn copy_invite(invite: Session<ShareState, ShareAction>, timeouts: Timeouts) {
    let url = invite_url();
    let has_written = write_text(url).await;
    if !has_written {
        return;
    }
    invite.act(ShareAction::Copied);
    timeouts.schedule(move || invite.act(ShareAction::CopyEnded), COPIED_FOR_MS);
}

pub struct Share {
    key: Key,
}

component!(Share);
ndekoui_gpui::default_new!(Share);

#[allow(dead_code)]
impl Share {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Share {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let invite = use_session(window, cx, session());
        let kept = use_kept_height(window, cx);
        let timeouts = use_timeouts(window, cx);
        let state = invite.state();
        let is_copy_pressed = invite.pressed() == Some(COPY_PRESS_KEY);
        let copy_look = pressed_quiet_of(is_copy_pressed);
        let has_pending = state.joined < MEMBER_TOTAL;
        let members = joined_members_of(state.joined);
        let joined_value = state.joined as f64;
        let swap_key = state.is_copied.to_string();
        let invited_label = format!("{}, invited", SHARE.invited);
        let announcement = announcement_of(state.is_copied, state.joined);
        let spoken = spoken_unless(invite.is_autoplaying(), &announcement);
        let message = spoken.to_string();
        div()
            .look(
                Look::new()
                    .relative()
                    .overflow_x_clip()
                    .px_4()
                    .py_16()
                    .at_container(px(384.0), |look| look.px_6().py_20())
                    .at_container(px(1024.0), |look| look.px_8()),
            )
            .child(
                PopShape::new(ShapeKind::Square, SeriesSlot::Five)
                    .look(
                        Look::new()
                            .top_12()
                            .left_6()
                            .size_8()
                            .rotate(12.0)
                            .at_container(
                                px(768.0),
                                |look| look.top_20().left(rems(7.0)).size_12(),
                            ),
                    ),
            )
            .child(
                Reveal::new()
                    .look(Look::new().mx_auto().max_w(rems(56.0)))
                    .group_look(Look::new().flex().flex_col().gap_8())
                    .child(
                        SettleItem::new()
                            .look(
                                Look::new().flex().max_w(rems(42.0)).flex_col().gap_3(),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_2xl()
                                            .line_height(rems(2.0))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .balance()
                                            .at_container(
                                                px(672.0),
                                                |look| look.text_3xl().line_height(rems(2.25)),
                                            ),
                                    )
                                    .child(SHARE.title),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_base()
                                            .line_height(rems(1.5)),
                                    )
                                    .child(SHARE.description),
                            ),
                    )
                    .child(
                        SettleItem::new()
                            .child(
                                div()
                                    .look(
                                        cn([
                                            Look::new().min_h(kept.min_height()),
                                            Look::new()
                                                .bg(theme().foreground.opacity(0.03))
                                                .min_h(rems(26.0))
                                                .rounded(theme().radius_2xl)
                                                .p_2()
                                                .at_container(px(768.0), |look| look.min_h_80().p_3()),
                                        ]),
                                    )
                                    .child(
                                        div()
                                            .look(panel_look())
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .flex()
                                                            .flex_col()
                                                            .gap_2()
                                                            .at_container(px(576.0), |look| look.flex_row()),
                                                    )
                                                    .child(
                                                        Input::new()
                                                            .readonly(true)
                                                            .size(ControlSize::Lg)
                                                            .value(SHARE.link)
                                                            .aria_label("Invite link"),
                                                    )
                                                    .child(
                                                        div()
                                                            .look(Look::new().flex().gap_2())
                                                            .child(
                                                                Button::new()
                                                                    .look(copy_look)
                                                                    .variant(ButtonVariant::Outline)
                                                                    .size(ButtonSize::Lg)
                                                                    .on_click(move |_| {
                                                                            spawn(copy_invite(invite, timeouts));
                                                                        })
                                                                    .child(
                                                                        Swap::new()
                                                                            .swap_key(swap_key)
                                                                            .content(move || copy_label_of(state.is_copied)),
                                                                    ),
                                                            )
                                                            .child(
                                                                Button::new()
                                                                    .size(ButtonSize::Lg)
                                                                    .on_click(move |_| {
                                                                            spawn(copy_invite(invite, timeouts));
                                                                        })
                                                                    .child(ShareIcon::new())
                                                                    .child(SHARE.share_label),
                                                            ),
                                                    ),
                                            )
                                            .child(
                                                div()
                                                    .look(Look::new().flex().flex_wrap().items_center().gap_4())
                                                    .child(
                                                        div()
                                                            .look(
                                                                Look::new()
                                                                    .flex()
                                                                    .children_look(|look| {
                                                                        look.not_first(|look| look.ml_neg_2())
                                                                    }),
                                                            )
                                                            .children(
                                                                members
                                                                    .into_iter()
                                                                    .map(|member| {
                                                                        Avatar::new()
                                                                            .key(member)
                                                                            .look(Look::new().ring(px(2.0), theme().card).size_9())
                                                                            .seed(member)
                                                                            .role(Role::Image)
                                                                            .aria_label(member)
                                                                    }),
                                                            )
                                                            .when(
                                                                has_pending,
                                                                |parent| {
                                                                    parent
                                                                        .child(
                                                                            div()
                                                                                .look(invited_look())
                                                                                .role(Role::Image)
                                                                                .aria_label(invited_label)
                                                                                .child(MailIcon::new().look(Look::new().size_4())),
                                                                        )
                                                                },
                                                            ),
                                                    )
                                                    .child(
                                                        html::inline()
                                                            .look(
                                                                Look::new()
                                                                    .text_color(theme().muted_foreground)
                                                                    .text_size(px(13.0))
                                                                    .tabular(),
                                                            )
                                                            .child(MotionNumber::new().value(joined_value))
                                                            .child(format!(" of {MEMBER_TOTAL} have joined")),
                                                    ),
                                            )
                                            .child(
                                                div()
                                                    .look(Look::new().flex().flex_col().gap_3())
                                                    .child(
                                                        div()
                                                            .look(
                                                                Look::new()
                                                                    .text_color(theme().muted_foreground)
                                                                    .text_xs()
                                                                    .line_height(rems(1.0)),
                                                            )
                                                            .child(SHARE.networks_title),
                                                    )
                                                    .child(
                                                        div()
                                                            .look(Look::new().flex().flex_wrap().gap_2())
                                                            .role(Role::List)
                                                            .children(
                                                                NETWORKS
                                                                    .iter()
                                                                    .map(|network| {
                                                                        div()
                                                                            .id(network.name)
                                                                            .look(
                                                                                Look::new()
                                                                                    .bg(theme().foreground.opacity(0.05))
                                                                                    .flex()
                                                                                    .items_center()
                                                                                    .gap_2()
                                                                                    .rounded_full()
                                                                                    .py_1()
                                                                                    .pl_1()
                                                                                    .pr_3()
                                                                                    .text_xs()
                                                                                    .line_height(rems(1.0))
                                                                                    .font_weight(FontWeight::MEDIUM),
                                                                            )
                                                                            .child(
                                                                                BrandTile::new().brand(network.id).size(BrandTileSize::Lg),
                                                                            )
                                                                            .child(network.name)
                                                                    }),
                                                            ),
                                                    ),
                                            ),
                                    )
                                    .child(invite.probe())
                                    .child(kept.probe()),
                            )
                            .child(LiveRegion::new().message(message)),
                    ),
            )
    }
}
