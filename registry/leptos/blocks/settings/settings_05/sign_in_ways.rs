use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::LoaderCircleIcon;
use ndekoui_leptos::motion::{
    CubicBezier, PresenceMode, PresenceMotion, PresenceRow, SpringOptions, Target, Transition,
    use_presence_list, use_row_presence,
};
use ndekoui_leptos::{cn, use_prefers_reduced_motion};

use crate::components::lib::demonstration::pressed_quiet_of;
use crate::components::ui::animated_size::{AnimatedSize, AnimatedSizeAs, SizeAxis};
use crate::components::ui::brand_tile::{BrandTile, BrandTileSize};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::{Fold, Swap};

use super::data::{EMAIL, LinkStatus, PROVIDERS, Provider, ProviderId};
use super::session::SecurityState;
use super::settings_frame::SURFACE;

const SPINNER: &str = "spinner";

/// motion's own transition for a scale, which the spinner takes as it pops in and out. Its
/// opacity keeps motion's own tween, as each look says.
const SCALE_SPRING: Transition = Transition::Spring(SpringOptions::physical(550.0, 30.0, 1.0));

/// motion's own curve for an opacity.
const OPACITY_EASE: CubicBezier = CubicBezier::new(0.25, 0.1, 0.35, 1.0);

/// motion's own transition for an opacity.
const OPACITY_TWEEN: Transition = Transition::tween(0.3, OPACITY_EASE);

const SPINNER_HIDDEN: Target = Target {
    opacity: Some(0.0),
    scale: Some(0.6),
    opacity_transition: Some(OPACITY_TWEEN),
    ..Target::NONE
};

const SPINNER_SHOWN: Target = Target {
    opacity: Some(1.0),
    scale: Some(1.0),
    opacity_transition: Some(OPACITY_TWEEN),
    ..Target::NONE
};

const FADED: Target = Target {
    opacity: Some(0.0),
    ..Target::NONE
};

const SHOWN: Target = Target {
    opacity: Some(1.0),
    ..Target::NONE
};

const SPINNER_IN: PresenceMotion = PresenceMotion {
    initial: SPINNER_HIDDEN,
    animate: SPINNER_SHOWN,
    exit: SPINNER_HIDDEN,
    transition: SCALE_SPRING,
    delay: 0.0,
    exit_transition: SCALE_SPRING,
    exit_delay: 0.0,
};

const SPINNER_FADE: PresenceMotion = PresenceMotion {
    initial: FADED,
    animate: SHOWN,
    exit: FADED,
    transition: OPACITY_TWEEN,
    delay: 0.0,
    exit_transition: OPACITY_TWEEN,
    exit_delay: 0.0,
};

fn spinner_motion_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return SPINNER_FADE;
    }
    SPINNER_IN
}

fn spinners_of(is_connecting: bool) -> Vec<&'static str> {
    if !is_connecting {
        return Vec::new();
    }
    vec![SPINNER]
}

fn status_line_of(provider: &Provider) -> String {
    if provider.status == LinkStatus::Connected {
        return format!(
            "Signed in as {} since {}",
            provider.account, provider.connected_since
        );
    }
    if provider.status == LinkStatus::Connecting {
        return format!("Waiting for {} to send you back", provider.name);
    }
    "Not connected".to_string()
}

fn action_label_of(status: LinkStatus) -> String {
    let label = match status {
        LinkStatus::Connected => "Disconnect",
        LinkStatus::Connecting => "Connecting",
        LinkStatus::Disconnected => "Connect",
    };
    label.to_string()
}

fn press_key_of(provider: &Provider) -> String {
    let id = provider.id.value();
    if provider.status == LinkStatus::Connected {
        return format!("disconnect-{id}");
    }
    format!("connect-{id}")
}

/// The provider as the state holds it now, or as it started.
fn live_provider_of(state: &SecurityState, start: Provider) -> Provider {
    let found = state
        .providers
        .iter()
        .find(|provider| provider.id == start.id);
    found.copied().unwrap_or(start)
}

/// The spinner beside the label while the provider is waited for.
#[component]
fn Spinner(presence: PresenceRow, motion: Signal<PresenceMotion>) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    view! {
        <span class="flex" style=move || presence.style() node_ref=presence.node()>
            <LoaderCircleIcon class="animate-spin" />
        </span>
    }
}

/// One button for the whole life of the link, so the focus stays on it from Connect to
/// Connecting to Disconnect and back.
#[component]
fn ProviderAction(
    provider: Memo<Provider>,
    pressed: Signal<Option<&'static str>>,
    on_press: Callback<Provider>,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = Signal::derive(move || spinner_motion_of(should_reduce_motion.get()));
    let id = provider.get_untracked().id;
    let label = Signal::derive(move || action_label_of(provider.get().status));
    let is_connecting = Signal::derive(move || provider.get().status == LinkStatus::Connecting);
    let spinners = Signal::derive(move || spinners_of(is_connecting.get()));
    let list = use_presence_list(spinners, |key: &&'static str| *key, PresenceMode::PopLayout);
    let button_class = Signal::derive(move || {
        let press_key = press_key_of(&provider.get());
        let is_pressed = pressed.get() == Some(press_key.as_str());
        cn(&["data-disabled:opacity-100", pressed_quiet_of(is_pressed)])
    });
    view! {
        <Button
            r#type="button"
            size=ButtonSize::Sm
            variant=ButtonVariant::Outline
            attr:data-provider-action=id.value()
            disabled=is_connecting
            focusable_when_disabled=true
            on_click=move |_| on_press.run(provider.get_untracked())
            class=button_class
        >
            <AnimatedSize
                r#as=AnimatedSizeAs::Span
                axis=SizeAxis::Width
                content_class="relative flex items-center gap-1.5"
            >
                <For each=move || list.rows() key=|row| row.key let:row>
                    <Spinner presence=row.presence motion=motion />
                </For>
                <Swap swap_key=label>{move || label.get()}</Swap>
            </AnimatedSize>
        </Button>
    }
}

/// The last way in asks before it goes: Escape keeps it.
#[component]
fn LastWayConfirm(
    id: ProviderId,
    name: &'static str,
    pressed: Signal<Option<&'static str>>,
    on_keep: Callback<()>,
    on_confirm: Callback<ProviderId>,
) -> impl IntoView {
    let keep_key = format!("keep-{}", id.value());
    let keep_class = Signal::derive(move || {
        let is_pressed = pressed.get() == Some(keep_key.as_str());
        pressed_quiet_of(is_pressed).to_string()
    });
    let group_label = format!("Disconnect {name}");
    let only_way = format!("{name} is your only way to sign in.");
    let fallback = format!("Disconnect it and you sign in with a link sent to {EMAIL} instead.");
    let keep_label = format!("Keep {name}");
    let keep_on_escape = move |event: ev::KeyboardEvent| {
        if event.key() != "Escape" {
            return;
        }
        event.prevent_default();
        on_keep.run(());
    };
    view! {
        <div
            role="group"
            aria-label=group_label
            on:keydown=keep_on_escape
            class="bg-warning/10 mx-4 mb-3 flex flex-col gap-3 rounded-lg p-3"
        >
            <p class="text-[13px] text-pretty">
                <span class="font-medium">{only_way}</span>
                " "
                {fallback}
            </p>
            <div class="flex flex-wrap justify-end gap-2">
                <Button
                    r#type="button"
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::Sm
                    attr:data-keep=id.value()
                    on_click=move |_| on_keep.run(())
                    class=keep_class
                >
                    {keep_label}
                </Button>
                <Button
                    r#type="button"
                    variant=ButtonVariant::Destructive
                    size=ButtonSize::Sm
                    on_click=move |_| on_confirm.run(id)
                >
                    "Disconnect anyway"
                </Button>
            </div>
        </div>
    }
}

/// One provider: its logo, its link, its one button, and the confirm the last way in asks for.
#[component]
fn ProviderRow(
    start: Provider,
    state: Signal<SecurityState>,
    pressed: Signal<Option<&'static str>>,
    on_press: Callback<Provider>,
    on_keep: Callback<()>,
    on_confirm: Callback<ProviderId>,
) -> impl IntoView {
    let id = start.id;
    let provider = Memo::new(move |_| state.with(|state| live_provider_of(state, start)));
    let status_line = Signal::derive(move || status_line_of(&provider.get()));
    let is_confirming = Signal::derive(move || state.with(|state| state.confirming_id == Some(id)));
    view! {
        <li class="flex flex-col">
            <div class="flex flex-wrap items-center gap-x-3 gap-y-2 px-4 py-3">
                <BrandTile brand=start.brand size=BrandTileSize::Xl />
                <div class="flex min-w-0 flex-1 basis-44 flex-col gap-0.5">
                    <p class="text-[13px] font-medium">{start.name}</p>
                    <p class="text-muted-foreground flex min-w-0 text-xs">
                        <Swap swap_key=status_line class="min-w-0">
                            {move || status_line.get()}
                        </Swap>
                    </p>
                </div>
                <ProviderAction provider=provider pressed=pressed on_press=on_press />
            </div>
            <Fold open=is_confirming>
                <LastWayConfirm
                    id=id
                    name=start.name
                    pressed=pressed
                    on_keep=on_keep
                    on_confirm=on_confirm
                />
            </Fold>
        </li>
    }
}

/// The accounts that can sign the person in. Disconnecting the last one asks first, under its
/// row.
#[component]
pub fn SignInWays(
    state: Signal<SecurityState>,
    pressed: Signal<Option<&'static str>>,
    on_connect: Callback<ProviderId>,
    on_disconnect: Callback<ProviderId>,
    on_confirm_disconnect: Callback<ProviderId>,
    on_keep: Callback<()>,
) -> impl IntoView {
    let press = Callback::new(move |provider: Provider| {
        if provider.status == LinkStatus::Connected {
            on_disconnect.run(provider.id);
            return;
        }
        on_connect.run(provider.id);
    });
    let list_class = cn(&[SURFACE, "hairline-divide-y divide-border flex flex-col"]);
    let rows = PROVIDERS.into_iter().map(|start| {
        view! {
            <ProviderRow
                start=start
                state=state
                pressed=pressed
                on_press=press
                on_keep=on_keep
                on_confirm=on_confirm_disconnect
            />
        }
    });
    view! { <ul class=list_class>{rows.collect_view()}</ul> }
}
