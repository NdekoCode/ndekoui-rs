use dioxus::prelude::*;
use ndekoui_dioxus::icons::LoaderCircleIcon;
use ndekoui_dioxus::motion::{
    CubicBezier, PresenceMode, PresenceMotion, PresenceRow, SpringOptions, Target, Transition,
    use_presence_list, use_row_presence,
};
use ndekoui_dioxus::{cn, use_prefers_reduced_motion};

use crate::components::lib::demonstration::pressed_quiet_of;
use crate::components::ui::animated_size::{AnimatedSize, AnimatedSizeAs, SizeAxis};
use crate::components::ui::brand_tile::{BrandTile, BrandTileSize};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::{Fold, Swap};

use super::data::{EMAIL, LinkStatus, Provider, ProviderId};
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

fn spinner_key_of(key: &&'static str) -> &'static str {
    key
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

/// The spinner beside the label while the provider is waited for.
#[component]
fn Spinner(presence: PresenceRow, motion: PresenceMotion) -> Element {
    let presence = use_row_presence(presence, motion);
    rsx! {
        span {
            class: "flex",
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            LoaderCircleIcon { class: "animate-spin" }
        }
    }
}

/// One button for the whole life of the link, so the focus stays on it from Connect to
/// Connecting to Disconnect and back.
#[component]
fn ProviderAction(
    provider: Provider,
    #[props(!optional)] pressed: Option<&'static str>,
    on_press: EventHandler<Provider>,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = spinner_motion_of(should_reduce_motion());
    let label = action_label_of(provider.status);
    let is_connecting = provider.status == LinkStatus::Connecting;
    let spinners = spinners_of(is_connecting);
    let list = use_presence_list(&spinners, spinner_key_of, PresenceMode::PopLayout);
    let rows = list.rows();
    let press_key = press_key_of(&provider);
    let is_pressed = pressed == Some(press_key.as_str());
    let button_class = cn(&["data-disabled:opacity-100", pressed_quiet_of(is_pressed)]);
    rsx! {
        Button {
            r#type: "button",
            size: ButtonSize::Sm,
            variant: ButtonVariant::Outline,
            "data-provider-action": provider.id.value(),
            disabled: is_connecting,
            focusable_when_disabled: true,
            onclick: move |_| on_press.call(provider),
            class: button_class,
            AnimatedSize {
                r#as: AnimatedSizeAs::Span,
                axis: SizeAxis::Width,
                content_class: "relative flex items-center gap-1.5",
                for row in rows {
                    Spinner {
                        key: "{row.key}",
                        presence: row.presence,
                        motion,
                    }
                }
                Swap { swap_key: label.clone(), "{label}" }
            }
        }
    }
}

/// The last way in asks before it goes: Escape keeps it.
#[component]
fn LastWayConfirm(
    id: ProviderId,
    name: &'static str,
    #[props(!optional)] pressed: Option<&'static str>,
    on_keep: EventHandler<()>,
    on_confirm: EventHandler<ProviderId>,
) -> Element {
    let keep_key = format!("keep-{}", id.value());
    let is_keep_pressed = pressed == Some(keep_key.as_str());
    let keep_class = pressed_quiet_of(is_keep_pressed);
    let keep_on_escape = move |event: KeyboardEvent| {
        let key = event.key().to_string();
        if key != "Escape" {
            return;
        }
        event.prevent_default();
        on_keep.call(());
    };
    rsx! {
        div {
            role: "group",
            "aria-label": "Disconnect {name}",
            onkeydown: keep_on_escape,
            class: "bg-warning/10 mx-4 mb-3 flex flex-col gap-3 rounded-lg p-3",
            p { class: "text-[13px] text-pretty",
                span { class: "font-medium", "{name} is your only way to sign in." }
                " Disconnect it and you sign in with a link sent to {EMAIL} instead."
            }
            div { class: "flex flex-wrap justify-end gap-2",
                Button {
                    r#type: "button",
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::Sm,
                    "data-keep": id.value(),
                    onclick: move |_| on_keep.call(()),
                    class: keep_class,
                    "Keep {name}"
                }
                Button {
                    r#type: "button",
                    variant: ButtonVariant::Destructive,
                    size: ButtonSize::Sm,
                    onclick: move |_| on_confirm.call(id),
                    "Disconnect anyway"
                }
            }
        }
    }
}

/// One provider: its logo, its link, its one button, and the confirm the last way in asks for.
#[component]
fn ProviderRow(
    provider: Provider,
    is_confirming: bool,
    #[props(!optional)] pressed: Option<&'static str>,
    on_press: EventHandler<Provider>,
    on_keep: EventHandler<()>,
    on_confirm: EventHandler<ProviderId>,
) -> Element {
    let status_line = status_line_of(&provider);
    rsx! {
        li { class: "flex flex-col",
            div { class: "flex flex-wrap items-center gap-x-3 gap-y-2 px-4 py-3",
                BrandTile { brand: provider.brand, size: BrandTileSize::Xl }
                div { class: "flex min-w-0 flex-1 basis-44 flex-col gap-0.5",
                    p { class: "text-[13px] font-medium", "{provider.name}" }
                    p { class: "text-muted-foreground flex min-w-0 text-xs",
                        Swap { swap_key: status_line.clone(), class: "min-w-0", "{status_line}" }
                    }
                }
                ProviderAction { provider, pressed, on_press }
            }
            Fold { open: is_confirming,
                LastWayConfirm {
                    id: provider.id,
                    name: provider.name,
                    pressed,
                    on_keep,
                    on_confirm,
                }
            }
        }
    }
}

/// The accounts that can sign the person in. Disconnecting the last one asks first, under its
/// row.
#[component]
pub fn SignInWays(
    state: SecurityState,
    #[props(!optional)] pressed: Option<&'static str>,
    on_connect: EventHandler<ProviderId>,
    on_disconnect: EventHandler<ProviderId>,
    on_confirm_disconnect: EventHandler<ProviderId>,
    on_keep: EventHandler<()>,
) -> Element {
    let press = move |provider: Provider| {
        if provider.status == LinkStatus::Connected {
            on_disconnect.call(provider.id);
            return;
        }
        on_connect.call(provider.id);
    };
    let list_class = cn(&[SURFACE, "hairline-divide-y divide-border flex flex-col"]);
    let confirming_id = state.confirming_id;
    rsx! {
        ul { class: list_class,
            for provider in state.providers {
                ProviderRow {
                    key: "{provider.name}",
                    provider,
                    is_confirming: confirming_id == Some(provider.id),
                    pressed,
                    on_press: press,
                    on_keep,
                    on_confirm: on_confirm_disconnect,
                }
            }
        }
    }
}
