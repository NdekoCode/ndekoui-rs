use leptos::ev;
use leptos::html::Div;
use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos::wasm_bindgen::{JsCast, JsValue};
use leptos::web_sys::js_sys::futures::JsFuture;
use leptos::web_sys::js_sys::{Function, Object, Promise, Reflect};
use ndekoui_leptos::clipboard::write_text;
use ndekoui_leptos::icons::{CheckIcon, CopyIcon, MailIcon, ShareIcon};

use crate::components::core::motion_number::MotionNumber;
use crate::components::hooks::use_kept_height::use_kept_height;
use crate::components::hooks::use_session::use_session;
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

use super::data::{NETWORKS, NetworkMark, SHARE};
use super::pop_shape::{PopShape, ShapeKind};
use super::reveal::Reveal;
use super::share_session::{COPY_PRESS_KEY, MEMBER_TOTAL, ShareAction, session};

const COPIED_FOR_MS: u64 = 1600;

const SHARE_METHOD: &str = "share";

const PANEL: &str = "bg-card hairline-ring ring-border dark:bg-foreground/[0.04] flex flex-col gap-6 rounded-xl p-5 shadow-[0_1px_2px_rgb(0_0_0/0.04)] @3xl:p-6";

const INVITED: &str = "border-foreground/25 text-muted-foreground bg-card ring-card flex size-9 items-center justify-center rounded-full border border-dashed ring-2";

fn invite_url() -> String {
    format!("https://{}", SHARE.link)
}

fn invited_label() -> String {
    format!("{}, invited", SHARE.invited)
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

fn copy_label_of(is_copied: bool) -> AnyView {
    if is_copied {
        return view! {
            <span class="inline-flex items-center gap-1.5">
                <CheckIcon />
                "Copied"
            </span>
        }
        .into_any();
    }
    view! {
        <span class="inline-flex items-center gap-1.5">
            <CopyIcon />
            {SHARE.copy_label}
        </span>
    }
    .into_any()
}

fn network_chip_of(network: &NetworkMark) -> impl IntoView + use<> {
    let brand = network.id;
    let name = network.name;
    view! {
        <li class="bg-foreground/[0.05] flex items-center gap-2 rounded-full py-1 ps-1 pe-3 text-xs font-medium">
            <BrandTile brand=brand size=BrandTileSize::Lg />
            {name}
        </li>
    }
}

/// `{ title, text, url }`, as `navigator.share` takes it.
fn share_data() -> Object {
    let data = Object::new();
    let url = invite_url();
    let entries = [
        ("title", SHARE.share_title),
        ("text", SHARE.share_text),
        ("url", url.as_str()),
    ];
    for (name, text) in entries {
        let key = JsValue::from_str(name);
        let value = JsValue::from_str(text);
        let _ = Reflect::set(&data, &key, &value);
    }
    data
}

/// The page's `navigator.share`, when it has one.
fn native_share() -> Option<Function> {
    let navigator = window().navigator();
    let key = JsValue::from_str(SHARE_METHOD);
    let found = Reflect::get(&navigator, &key).ok()?;
    found.dyn_into::<Function>().ok()
}

/// Copies the invite link, and says so for a moment. A page that refuses
/// the clipboard leaves things as they are.
async fn copy_invite(act: Callback<ShareAction>, timeouts: Timeouts) {
    let url = invite_url();
    let has_written = write_text(&url).await;
    if !has_written {
        return;
    }
    act.run(ShareAction::Copied);
    timeouts.schedule(move || act.run(ShareAction::CopyEnded), COPIED_FOR_MS);
}

/// Opens the system's share sheet with the invite, or copies the link
/// where the page has none. A cancel leaves things as they are.
async fn share_invite(act: Callback<ShareAction>, timeouts: Timeouts) {
    let Some(share) = native_share() else {
        copy_invite(act, timeouts).await;
        return;
    };
    let navigator = window().navigator();
    let data = share_data();
    let called = share.call1(&navigator, &data);
    let Ok(answer) = called else {
        return;
    };
    let Ok(promise) = answer.dyn_into::<Promise>() else {
        return;
    };
    let _ = JsFuture::from(promise).await;
}

/// The invite step: the link to copy or share, the members who have
/// joined, and the ways the card pays. A demonstration copies the link and
/// the last person joins.
#[component]
pub fn Share() -> impl IntoView {
    let config = session();
    let invite = use_session::<Div, _, _>(config);
    let state = invite.state;
    let act = invite.act;
    let pressed = invite.pressed;
    let is_autoplaying = invite.is_autoplaying;
    let root = invite.node_ref;
    let timeouts = use_timeouts();
    use_kept_height(root);
    let joined = Memo::new(move |_| state.with(|state| state.joined));
    let is_copied = Memo::new(move |_| state.with(|state| state.is_copied));
    let joined_value = Signal::derive(move || joined.get() as f64);
    let has_pending = move || joined.get() < MEMBER_TOTAL;
    let swap_key = Signal::derive(move || is_copied.get().to_string());
    let copy_class = Signal::derive(move || {
        let is_pressed = pressed.get() == Some(COPY_PRESS_KEY);
        let classes = pressed_quiet_of(is_pressed);
        classes.to_string()
    });
    let message = Signal::derive(move || {
        let announcement = announcement_of(is_copied.get(), joined.get());
        let spoken = spoken_unless(is_autoplaying.get(), &announcement);
        spoken.to_string()
    });
    let copy = move |_: ev::MouseEvent| spawn_local(copy_invite(act, timeouts));
    let share = move |_: ev::MouseEvent| spawn_local(share_invite(act, timeouts));
    let members = move || joined_members_of(joined.get());
    // Built inside the reveal, so the chips see its context.
    let networks = move || {
        let chips = NETWORKS.iter().map(network_chip_of);
        chips.collect_view()
    };
    view! {
        <section class="relative overflow-x-clip px-4 py-16 @sm:px-6 @sm:py-20 @5xl:px-8">
            <PopShape
                kind=ShapeKind::Square
                series=SeriesSlot::Five
                class="top-12 left-6 size-8 rotate-12 @3xl:top-20 @3xl:left-28 @3xl:size-12"
            />
            <Reveal class="mx-auto max-w-4xl" group_class="flex flex-col gap-8">
                <SettleItem class="flex max-w-2xl flex-col gap-3">
                    <h2 class="text-2xl font-semibold text-balance @2xl:text-3xl">
                        {SHARE.title}
                    </h2>
                    <p class="text-muted-foreground text-base text-pretty">{SHARE.description}</p>
                </SettleItem>
                <SettleItem>
                    <div
                        node_ref=root
                        class="bg-foreground/[0.03] min-h-[26rem] rounded-2xl p-2 @3xl:min-h-[20rem] @3xl:p-3"
                    >
                        <div class=PANEL>
                            <div class="flex flex-col gap-2 @xl:flex-row">
                                <Input
                                    attr:readonly=true
                                    size=ControlSize::Lg
                                    value=SHARE.link.to_string()
                                    attr:aria-label="Invite link"
                                />
                                <div class="flex gap-2">
                                    <Button
                                        variant=ButtonVariant::Outline
                                        size=ButtonSize::Lg
                                        on_click=copy
                                        class=copy_class
                                    >
                                        <Swap swap_key=swap_key>
                                            {copy_label_of(is_copied.get_untracked())}
                                        </Swap>
                                    </Button>
                                    <Button size=ButtonSize::Lg on_click=share>
                                        <ShareIcon />
                                        {SHARE.share_label}
                                    </Button>
                                </div>
                            </div>
                            <div class="flex flex-wrap items-center gap-4">
                                <div class="flex -space-x-2">
                                    <For each=members key=|member| *member let:member>
                                        <Avatar
                                            seed=member
                                            attr:role="img"
                                            attr:aria-label=member
                                            class="ring-card size-9 ring-2"
                                        />
                                    </For>
                                    <Show when=has_pending>
                                        <span role="img" aria-label=invited_label() class=INVITED>
                                            <MailIcon class="size-4" />
                                        </span>
                                    </Show>
                                </div>
                                <p class="text-muted-foreground text-[13px] tabular-nums">
                                    <MotionNumber value=joined_value />
                                    " of "
                                    {MEMBER_TOTAL}
                                    " have joined"
                                </p>
                            </div>
                            <div class="flex flex-col gap-3">
                                <p class="text-muted-foreground text-xs">{SHARE.networks_title}</p>
                                <ul class="flex flex-wrap gap-2">{networks}</ul>
                            </div>
                        </div>
                    </div>
                    <LiveRegion message=message />
                </SettleItem>
            </Reveal>
        </section>
    }
}
