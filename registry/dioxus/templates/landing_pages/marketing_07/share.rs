use dioxus::prelude::*;
use ndekoui_dioxus::clipboard::write_text;
use ndekoui_dioxus::icons::{CheckIcon, CopyIcon, MailIcon, ShareIcon};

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

const PANEL: &str = "bg-card hairline-ring ring-border dark:bg-foreground/[0.04] flex flex-col gap-6 rounded-xl p-5 shadow-[0_1px_2px_rgb(0_0_0/0.04)] @3xl:p-6";

const INVITED: &str = "border-foreground/25 text-muted-foreground bg-card ring-card flex size-9 items-center justify-center rounded-full border border-dashed ring-2";

/// Receives `[title, text, url]`, sends whether the page has a share
/// sheet, then opens it. A cancel is ignored.
const OPEN_SHARE_SHEET: &str = r#"
const [title, text, url] = await dioxus.recv();
const canShare = typeof navigator.share === "function";
dioxus.send(canShare);
if (canShare) {
  try {
    await navigator.share({ title, text, url });
  } catch {}
}
"#;

fn invite_url() -> String {
    format!("https://{}", SHARE.link)
}

fn announcement_of(is_copied: bool, joined: usize) -> String {
    if is_copied {
        return "Invite link copied".to_string();
    }
    format!("{joined} of {MEMBER_TOTAL} have joined")
}

/// The members who have joined, the invited person last.
fn joined_members_of(joined: usize) -> Vec<&'static str> {
    let mut everyone = SHARE.members.to_vec();
    everyone.push(SHARE.invited);
    everyone.truncate(joined);
    everyone
}

fn copy_label_of(is_copied: bool) -> Element {
    if is_copied {
        return rsx! {
            span { class: "inline-flex items-center gap-1.5",
                CheckIcon {}
                "Copied"
            }
        };
    }
    rsx! {
        span { class: "inline-flex items-center gap-1.5",
            CopyIcon {}
            "{SHARE.copy_label}"
        }
    }
}

/// Copies the invite link, and says so for a moment. A page that refuses
/// the clipboard leaves things as they are.
async fn copy_invite(invite: Session<ShareState, ShareAction>, timeouts: Timeouts) {
    let url = invite_url();
    let has_written = write_text(url).await;
    if !has_written {
        return;
    }
    invite.act(ShareAction::Copied);
    timeouts.schedule(move || invite.act(ShareAction::CopyEnded), COPIED_FOR_MS);
}

/// Opens the system's share sheet with the invite, or copies the link
/// where the page has none.
async fn share_invite(invite: Session<ShareState, ShareAction>, timeouts: Timeouts) {
    let mut sheet = document::eval(OPEN_SHARE_SHEET);
    let entries = vec![
        SHARE.share_title.to_string(),
        SHARE.share_text.to_string(),
        invite_url(),
    ];
    let sent = sheet.send(entries);
    if sent.is_err() {
        return;
    }
    let answer = sheet.recv::<bool>().await;
    let can_share = answer.unwrap_or(false);
    if can_share {
        return;
    }
    copy_invite(invite, timeouts).await;
}

/// The invite step: the link to copy or share, the members who have
/// joined, and the ways the card pays. A demonstration copies the link and
/// the last person joins.
#[component]
pub fn Share() -> Element {
    let invite = use_session(session());
    let kept = use_kept_height();
    let timeouts = use_timeouts();
    let state = invite.state();
    let is_copy_pressed = invite.pressed() == Some(COPY_PRESS_KEY);
    let copy_class = pressed_quiet_of(is_copy_pressed);
    let has_pending = state.joined < MEMBER_TOTAL;
    let members = joined_members_of(state.joined);
    let joined_value = state.joined as f64;
    let swap_key = state.is_copied.to_string();
    let invited_label = format!("{}, invited", SHARE.invited);
    let announcement = announcement_of(state.is_copied, state.joined);
    let spoken = spoken_unless(invite.is_autoplaying(), &announcement);
    let message = spoken.to_string();
    rsx! {
        section { class: "relative overflow-x-clip px-4 py-16 @sm:px-6 @sm:py-20 @5xl:px-8",
            PopShape {
                kind: ShapeKind::Square,
                series: SeriesSlot::Five,
                class: "top-12 left-6 size-8 rotate-12 @3xl:top-20 @3xl:left-28 @3xl:size-12",
            }
            Reveal {
                class: "mx-auto max-w-4xl",
                group_class: "flex flex-col gap-8",
                SettleItem { class: "flex max-w-2xl flex-col gap-3",
                    h2 { class: "text-2xl font-semibold text-balance @2xl:text-3xl",
                        "{SHARE.title}"
                    }
                    p { class: "text-muted-foreground text-base text-pretty", "{SHARE.description}" }
                }
                SettleItem {
                    div {
                        "data-ndekoui-autoplay": invite.mark(),
                        "data-ndekoui-kept-height": kept.mark(),
                        onmounted: move |event| {
                            invite.on_mounted(event.clone());
                            kept.on_mounted(event);
                        },
                        class: "bg-foreground/[0.03] min-h-[26rem] rounded-2xl p-2 @3xl:min-h-[20rem] @3xl:p-3",
                        div { class: PANEL,
                            div { class: "flex flex-col gap-2 @xl:flex-row",
                                Input {
                                    readonly: true,
                                    size: ControlSize::Lg,
                                    value: SHARE.link,
                                    aria_label: "Invite link",
                                }
                                div { class: "flex gap-2",
                                    Button {
                                        variant: ButtonVariant::Outline,
                                        size: ButtonSize::Lg,
                                        onclick: move |_| {
                                            spawn(copy_invite(invite, timeouts));
                                        },
                                        class: copy_class,
                                        Swap { swap_key, {copy_label_of(state.is_copied)} }
                                    }
                                    Button {
                                        size: ButtonSize::Lg,
                                        onclick: move |_| {
                                            spawn(share_invite(invite, timeouts));
                                        },
                                        ShareIcon {}
                                        "{SHARE.share_label}"
                                    }
                                }
                            }
                            div { class: "flex flex-wrap items-center gap-4",
                                div { class: "flex -space-x-2",
                                    for member in members {
                                        Avatar {
                                            key: "{member}",
                                            seed: member,
                                            role: "img",
                                            aria_label: member,
                                            class: "ring-card size-9 ring-2",
                                        }
                                    }
                                    if has_pending {
                                        span {
                                            role: "img",
                                            aria_label: invited_label,
                                            class: INVITED,
                                            MailIcon { class: "size-4" }
                                        }
                                    }
                                }
                                p { class: "text-muted-foreground text-[13px] tabular-nums",
                                    MotionNumber { value: joined_value }
                                    " of {MEMBER_TOTAL} have joined"
                                }
                            }
                            div { class: "flex flex-col gap-3",
                                p { class: "text-muted-foreground text-xs", "{SHARE.networks_title}" }
                                ul { class: "flex flex-wrap gap-2",
                                    for network in NETWORKS.iter() {
                                        li {
                                            key: "{network.name}",
                                            class: "bg-foreground/[0.05] flex items-center gap-2 rounded-full py-1 ps-1 pe-3 text-xs font-medium",
                                            BrandTile {
                                                brand: network.id,
                                                size: BrandTileSize::Lg,
                                            }
                                            "{network.name}"
                                        }
                                    }
                                }
                            }
                        }
                    }
                    LiveRegion { message }
                }
            }
        }
    }
}
