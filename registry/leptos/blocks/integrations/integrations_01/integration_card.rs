use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::{CheckIcon, LoaderCircleIcon, RefreshCwIcon};
use ndekoui_leptos::motion::{
    CubicBezier, Length, PresenceMode, PresenceMotion, PresenceRow, Target, Transition,
    use_presence, use_presence_list, use_row_presence, use_swap,
};
use ndekoui_leptos::{cn, use_id, use_prefers_reduced_motion};

use crate::components::lib::brand_logos::BrandLogo;
use crate::components::ui::animated_size::{AnimatedSize, AnimatedSizeAs, SizeAxis};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use super::data::{APPROVER, Integration, category_label_of, name_of};

/// Where a tool stands with the workspace.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ConnectState {
    Idle,
    Connecting,
    Connected,
    Failed,
}

const EASE_OUT_STRONG: CubicBezier = CubicBezier::new(0.23, 1.0, 0.32, 1.0);

const SWAP_TRANSITION: Transition = Transition::tween(0.15, CubicBezier::new(0.2, 0.0, 0.0, 1.0));

const ENTER: Transition = Transition::tween(0.2, EASE_OUT_STRONG);

const EXIT: Transition = Transition::tween(0.14, EASE_OUT_STRONG);

const SWAP_HIDDEN: Target = Target {
    opacity: Some(0.0),
    scale: Some(0.6),
    blur: Some(2.0),
    ..Target::NONE
};

const SWAP_SHOWN: Target = Target {
    opacity: Some(1.0),
    scale: Some(1.0),
    blur: Some(0.0),
    ..Target::NONE
};

const FADE_HIDDEN: Target = Target {
    opacity: Some(0.0),
    ..Target::NONE
};

const FADE_SHOWN: Target = Target {
    opacity: Some(1.0),
    ..Target::NONE
};

const FOLDED: Target = Target {
    height: Some(Length::Px(0.0)),
    opacity: Some(0.0),
    ..Target::NONE
};

const UNFOLDED: Target = Target {
    height: Some(Length::Auto),
    opacity: Some(1.0),
    ..Target::NONE
};

const SWAP_VARIANTS: PresenceMotion = PresenceMotion {
    initial: SWAP_HIDDEN,
    animate: SWAP_SHOWN,
    exit: SWAP_HIDDEN,
    transition: SWAP_TRANSITION,
    delay: 0.0,
    exit_transition: SWAP_TRANSITION,
    exit_delay: 0.0,
};

const FADE_VARIANTS: PresenceMotion = PresenceMotion {
    initial: FADE_HIDDEN,
    animate: FADE_SHOWN,
    exit: FADE_HIDDEN,
    transition: SWAP_TRANSITION,
    delay: 0.0,
    exit_transition: SWAP_TRANSITION,
    exit_delay: 0.0,
};

const HEIGHT_PRESENCE: PresenceMotion = PresenceMotion {
    initial: FOLDED,
    animate: UNFOLDED,
    exit: FOLDED,
    transition: ENTER,
    delay: 0.0,
    exit_transition: EXIT,
    exit_delay: 0.0,
};

const FADE_PRESENCE: PresenceMotion = PresenceMotion {
    initial: FADE_HIDDEN,
    animate: FADE_SHOWN,
    exit: FADE_HIDDEN,
    transition: ENTER,
    delay: 0.0,
    exit_transition: EXIT,
    exit_delay: 0.0,
};

const CONNECTED_LOOK: &str = "bg-success/10 text-success-foreground ring-success/25 shadow-none dark:bg-success/15 data-disabled:opacity-100 disabled:opacity-100";

const BUSY_LOOK: &str = "data-disabled:opacity-100 disabled:opacity-100";

const CARD_SURFACE: &str = "bg-card hairline-ring ring-border rounded-xl shadow-[0_1px_2px_rgb(0_0_0/0.04)] dark:bg-foreground/[0.03]";

fn swap_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    SWAP_VARIANTS
}

fn height_presence_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_PRESENCE;
    }
    HEIGHT_PRESENCE
}

fn label_of(state: ConnectState) -> &'static str {
    match state {
        ConnectState::Connecting => "Connecting",
        ConnectState::Connected => "Connected",
        ConnectState::Failed => "Try again",
        ConnectState::Idle => "Connect",
    }
}

/// The key of the glyph drawn before the label, as a list of none or one.
fn glyphs_of(state: ConnectState) -> Vec<&'static str> {
    match state {
        ConnectState::Connecting => vec!["connecting"],
        ConnectState::Connected => vec!["connected"],
        ConnectState::Failed => vec!["failed"],
        ConnectState::Idle => Vec::new(),
    }
}

fn glyph_icon(key: &str) -> AnyView {
    match key {
        "connecting" => view! { <LoaderCircleIcon class="animate-spin" /> }.into_any(),
        "connected" => view! { <CheckIcon /> }.into_any(),
        _ => view! { <RefreshCwIcon /> }.into_any(),
    }
}

fn look_of(state: ConnectState) -> &'static str {
    match state {
        ConnectState::Connected => CONNECTED_LOOK,
        ConnectState::Connecting => BUSY_LOOK,
        _ => "",
    }
}

fn is_locked_of(state: ConnectState) -> bool {
    matches!(state, ConnectState::Connecting | ConnectState::Connected)
}

fn described_by_of(is_failed: bool, error_id: &str) -> Option<String> {
    if is_failed {
        return Some(error_id.to_string());
    }
    None
}

/// One glyph of the pill, entering and leaving its place.
#[component]
fn GlyphRow(
    glyph: &'static str,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    view! {
        <span class="flex" style=move || presence.style() node_ref=presence.node()>
            {glyph_icon(glyph)}
        </span>
    }
}

/// One label of the pill, entering and leaving its place.
#[component]
fn LabelRow(
    label: &'static str,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    view! { <span style=move || presence.style() node_ref=presence.node()>{label}</span> }
}

/// One pill for every state: Connect becomes Connecting, then Connected or
/// Try again, and resizes to its label.
#[component]
fn ConnectButton(
    name: &'static str,
    state: Signal<ConnectState>,
    error_id: String,
    on_connect: Callback<()>,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let variants = Signal::derive(move || swap_variants_of(should_reduce_motion.get()));
    let label = Signal::derive(move || label_of(state.get()));
    let glyphs = Signal::derive(move || glyphs_of(state.get()));
    let is_locked = Signal::derive(move || is_locked_of(state.get()));
    let look = Signal::derive(move || look_of(state.get()).to_string());
    let aria_label = move || format!("{}: {name}", label.get());
    let described_by = move || {
        let is_failed = state.get() == ConnectState::Failed;
        described_by_of(is_failed, &error_id)
    };
    let glyph_rows = use_presence_list(
        glyphs,
        |glyph: &&'static str| *glyph,
        PresenceMode::PopLayout,
    );
    let label_rows = use_swap(label, |label: &&'static str| *label);
    let connect = move |_: ev::MouseEvent| on_connect.run(());
    view! {
        <Button
            size=ButtonSize::Sm
            disabled=is_locked
            focusable_when_disabled=true
            attr:aria-label=aria_label
            attr:aria-describedby=described_by
            on_click=connect
            class=look
        >
            <AnimatedSize
                r#as=AnimatedSizeAs::Span
                axis=SizeAxis::Width
                content_class="relative flex items-center gap-1.5"
            >
                <For each=move || glyph_rows.rows() key=|row| row.key let:row>
                    <GlyphRow glyph=row.item presence=row.presence motion=variants />
                </For>
                <For each=move || label_rows.rows() key=|row| row.key let:row>
                    <LabelRow label=row.item presence=row.presence motion=variants />
                </For>
            </AnimatedSize>
        </Button>
    }
}

/// A tool's card: its mark, name, category and what it reads, the connect
/// pill, the owner's approval note when the first attempt is held, and a
/// Disconnect button once connected.
#[component]
pub fn IntegrationCard(
    integration: &'static Integration,
    #[prop(into)] state: Signal<ConnectState>,
    on_connect: Callback<()>,
    on_disconnect: Callback<()>,
) -> impl IntoView {
    let title_id = use_id();
    let error_id = use_id();
    let described_id = error_id.clone();
    let should_reduce_motion = use_prefers_reduced_motion();
    let swap_variants = Signal::derive(move || swap_variants_of(should_reduce_motion.get()));
    let height_presence = Signal::derive(move || height_presence_of(should_reduce_motion.get()));
    let category_label = category_label_of(integration.category);
    let name = name_of(integration);
    let is_connected = Signal::derive(move || state.get() == ConnectState::Connected);
    let is_failed = Signal::derive(move || state.get() == ConnectState::Failed);
    let approval = use_presence(is_failed, height_presence);
    let disconnect_presence = use_presence(is_connected, swap_variants);
    let class = cn(&[CARD_SURFACE, "flex h-full flex-col p-4"]);
    let approval_text = format!(
        "{name} needs a workspace owner to approve it. A request went to {APPROVER}. Try again once they approve."
    );
    let disconnect_label = format!("Disconnect {name}");
    let disconnect = move |_: ev::MouseEvent| on_disconnect.run(());
    let labelled_by = title_id.clone();
    view! {
        <article aria-labelledby=labelled_by class=class>
            <div class="flex items-center gap-3">
                <span class="keycap-3d flex size-9 shrink-0 items-center justify-center rounded-lg">
                    <BrandLogo brand=integration.brand class="size-4.5" />
                </span>
                <div class="min-w-0 flex-1">
                    <h3 id=title_id class="truncate text-sm font-medium">
                        {name}
                    </h3>
                    <p class="text-muted-foreground text-xs">{category_label}</p>
                </div>
            </div>
            <p class="text-muted-foreground mt-3 text-[13px] leading-relaxed text-pretty">
                {integration.description}
            </p>
            <Show when=move || approval.is_mounted()>
                <p
                    id=error_id.clone()
                    class="text-destructive-ink overflow-hidden text-xs leading-relaxed"
                    style=move || approval.style()
                    node_ref=approval.node()
                >
                    <span class="block pt-2">{approval_text.clone()}</span>
                </p>
            </Show>
            <div class="mt-auto flex items-center gap-1.5 pt-4">
                <ConnectButton
                    name=name
                    state=state
                    error_id=described_id
                    on_connect=on_connect
                />
                <Show when=move || disconnect_presence.is_mounted()>
                    <span
                        class="flex"
                        style=move || disconnect_presence.style()
                        node_ref=disconnect_presence.node()
                    >
                        <Button
                            variant=ButtonVariant::Ghost
                            size=ButtonSize::Sm
                            attr:aria-label=disconnect_label.clone()
                            on_click=disconnect
                        >
                            "Disconnect"
                        </Button>
                    </span>
                </Show>
            </div>
        </article>
    }
}
