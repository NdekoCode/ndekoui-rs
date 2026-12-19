use leptos::prelude::*;
use ndekoui_leptos::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_row_presence, use_swap,
};
use ndekoui_leptos::{use_id, use_prefers_reduced_motion};

use crate::components::ui::animated_size::AnimatedSize;

use super::data::{Channel, ChannelEvent, NotificationValues, SwitchKey};
use super::settings_kit::{SETTINGS_SURFACE_BASE, SwitchRow};

const FOLD: &str = "hairline-t border-border hairline-divide-y divide-border";

const SWAP_TRANSITION: Transition = Transition::tween(0.15, CubicBezier::new(0.2, 0.0, 0.0, 1.0));

const LINE_VARIANTS: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        y: Some(4.0),
        ..Target::NONE
    },
    animate: Target {
        opacity: Some(1.0),
        y: Some(0.0),
        ..Target::NONE
    },
    exit: Target {
        opacity: Some(0.0),
        y: Some(-4.0),
        ..Target::NONE
    },
    transition: SWAP_TRANSITION,
    delay: 0.0,
    exit_transition: SWAP_TRANSITION,
    exit_delay: 0.0,
};

const FADE_HIDDEN: Target = Target {
    opacity: Some(0.0),
    ..Target::NONE
};

const FADE_VARIANTS: PresenceMotion = PresenceMotion {
    initial: FADE_HIDDEN,
    animate: Target {
        opacity: Some(1.0),
        ..Target::NONE
    },
    exit: FADE_HIDDEN,
    transition: SWAP_TRANSITION,
    delay: 0.0,
    exit_transition: SWAP_TRANSITION,
    exit_delay: 0.0,
};

fn line_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    LINE_VARIANTS
}

#[component]
fn LineRow(text: String, presence: PresenceRow, motion: Signal<PresenceMotion>) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    view! {
        <span class="block" style=move || presence.style() node_ref=presence.node()>
            {text}
        </span>
    }
}

/// A row line that swaps with the value it describes.
#[component]
pub fn SwappingLine(#[prop(into)] text: Signal<String>) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = Signal::derive(move || line_variants_of(should_reduce_motion.get()));
    let lines = use_swap(text, String::clone);
    view! {
        <span class="relative block">
            <For each=move || lines.rows() key=|row| row.key.clone() let:row>
                <LineRow text=row.item presence=row.presence motion=motion />
            </For>
        </span>
    }
}

/// Rows that fold into the row above them. The surface resizes, the rows below stay put.
#[component]
pub fn Fold(#[prop(into)] is_open: Signal<bool>, children: ChildrenFn) -> impl IntoView {
    let rows = move || {
        let is_shown = is_open.get();
        is_shown.then(|| view! { <div class=FOLD>{children()}</div> })
    };
    view! {
        <AnimatedSize class="m-0" content_class="p-0">
            {rows}
        </AnimatedSize>
    }
}

fn master_line_of(channel: &'static Channel, is_on: bool) -> &'static str {
    if is_on {
        return channel.master_line;
    }
    channel.off_line
}

fn switch_of(values: Signal<NotificationValues>, key: SwitchKey) -> Signal<bool> {
    Signal::derive(move || values.with(|values| values.is_on(key)))
}

fn event_row_of(
    event: &'static ChannelEvent,
    values: Signal<NotificationValues>,
    on_switch: Callback<(SwitchKey, bool)>,
) -> impl IntoView + use<> {
    let key = event.key;
    let checked = switch_of(values, key);
    let switch_event = move |checked: bool| on_switch.run((key, checked));
    view! {
        <SwitchRow
            label=event.label
            line=move || event.line
            checked=checked
            on_checked_change=switch_event
        />
    }
}

/// The channel switch heads its own list; turning it off folds the events away.
#[component]
pub fn ChannelEvents(
    channel: &'static Channel,
    #[prop(into)] values: Signal<NotificationValues>,
    on_switch: Callback<(SwitchKey, bool)>,
) -> impl IntoView {
    let heading_id = use_id();
    let labelled_by = heading_id.clone();
    let master_key = channel.master_key;
    let is_on = switch_of(values, master_key);
    let master_line = Signal::derive(move || {
        let line = master_line_of(channel, is_on.get());
        line.to_string()
    });
    let switch_master = move |checked: bool| on_switch.run((master_key, checked));
    let events = move || {
        let events = channel
            .events
            .iter()
            .map(|event| event_row_of(event, values, on_switch));
        events.collect_view()
    };
    view! {
        <section aria-labelledby=labelled_by class="flex flex-col gap-3">
            <h2 id=heading_id class="text-sm font-medium">
                {channel.events_title}
            </h2>
            <div class=SETTINGS_SURFACE_BASE>
                <SwitchRow
                    label=channel.master_label
                    line=move || view! { <SwappingLine text=master_line /> }
                    checked=is_on
                    on_checked_change=switch_master
                />
                <Fold is_open=is_on>{events}</Fold>
            </div>
        </section>
    }
}
