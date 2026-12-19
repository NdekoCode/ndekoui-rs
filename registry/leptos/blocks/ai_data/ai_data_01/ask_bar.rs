use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::XIcon;
use ndekoui_leptos::motion::{
    CubicBezier, PresenceMode, PresenceMotion, PresenceRow, Target, Transition, use_layout_slide,
    use_presence_list, use_row_presence,
};
use ndekoui_leptos::{cn, use_id, use_prefers_reduced_motion};

use crate::components::lib::demonstration::{pressed_quiet_of, pressed_solid_of};
use crate::components::lib::motion_presets::{EASE_OUT_STRONG, spring_of};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Fold;
use crate::components::ui::input::Input;

use super::ask::{ASK_EXAMPLE, ASK_FAILED_LINE, Filter, FilterKind, filter_label_of};

const CHIP: &str = "chip-3d inline-flex h-7 max-w-full items-center gap-0.5 rounded-md ps-2 pe-0.5 text-xs font-medium whitespace-nowrap [--chip:var(--primary)]";

const CHIP_REMOVE: &str = "focus-visible:ring-ring/25 hover:bg-foreground/[0.08] flex size-6 shrink-0 cursor-pointer items-center justify-center rounded-sm opacity-70 transition-[opacity,background-color,scale] duration-150 outline-none hover:opacity-100 focus-visible:opacity-100 focus-visible:ring-[3px]";

/// The chips of one question land one after the other.
const LANDING_STAGGER: f64 = 0.06;

const LAND: Transition = Transition::tween(0.3, EASE_OUT_STRONG);

const LEAVE: Transition = Transition::tween(0.12, EASE_OUT_STRONG);

/// Motion's own fade, for an opacity given no transition.
const DEFAULT_FADE: Transition = Transition::tween(0.3, CubicBezier::new(0.25, 0.1, 0.35, 1.0));

const CHIP_FADE: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        ..Target::NONE
    },
    animate: Target {
        opacity: Some(1.0),
        ..Target::NONE
    },
    exit: Target {
        opacity: Some(0.0),
        ..Target::NONE
    },
    transition: DEFAULT_FADE,
    delay: 0.0,
    exit_transition: LEAVE,
    exit_delay: 0.0,
};

const CHIP_LANDING: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        scale: Some(1.04),
        ..Target::NONE
    },
    animate: Target {
        opacity: Some(1.0),
        scale: Some(1.0),
        ..Target::NONE
    },
    exit: Target {
        opacity: Some(0.0),
        scale: Some(0.96),
        ..Target::NONE
    },
    transition: LAND,
    delay: 0.0,
    exit_transition: LEAVE,
    exit_delay: 0.0,
};

/// A chip settles from a slightly larger size. Reduced motion keeps the
/// fade only.
fn chip_presence_of(should_reduce_motion: bool, order: usize) -> PresenceMotion {
    if should_reduce_motion {
        return CHIP_FADE;
    }
    let delay = order as f64 * LANDING_STAGGER;
    PresenceMotion {
        delay,
        ..CHIP_LANDING
    }
}

fn described_by_of(has_ask_failed: bool, hint_id: &str) -> Option<String> {
    if has_ask_failed {
        return Some(hint_id.to_string());
    }
    None
}

fn kinds_of(filters: &[Filter]) -> Vec<FilterKind> {
    filters.iter().map(Filter::kind).collect()
}

fn order_of(filters: &[Filter], kind: FilterKind) -> usize {
    let found = filters.iter().position(|filter| filter.kind() == kind);
    found.unwrap_or_default()
}

fn filter_by_kind(filters: &[Filter], kind: FilterKind) -> Option<Filter> {
    let found = filters.iter().find(|filter| filter.kind() == kind);
    found.cloned()
}

/// One filter as a chip that lands, leaves, and slides to its new place
/// with the others.
#[component]
fn FilterChip(
    first: Filter,
    filters: Signal<Vec<Filter>>,
    presence: PresenceRow,
    pressed: Signal<Option<&'static str>>,
    on_remove: Callback<FilterKind>,
) -> impl IntoView {
    let kind = first.kind();
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = Signal::derive(move || {
        let order = filters.with(|current| order_of(current, kind));
        chip_presence_of(should_reduce_motion.get(), order)
    });
    let presence = use_row_presence(presence, motion);
    // A row keeps its first filter: read it anew, and keep the last one
    // once the chip leaves.
    let filter = Memo::new(move |previous: Option<&Filter>| {
        let found = filters.with(|current| filter_by_kind(current, kind));
        let kept = previous.cloned().unwrap_or_else(|| first.clone());
        found.unwrap_or(kept)
    });
    let label = Memo::new(move |_| filter.with(filter_label_of));
    let remove_label = move || {
        let text = label.get();
        format!("Remove the filter {text}")
    };
    let press_key = format!("chip-{}", kind.name());
    let remove_class = move || {
        let is_pressed = pressed.get() == Some(press_key.as_str());
        cn(&[CHIP_REMOVE, pressed_quiet_of(is_pressed)])
    };
    view! {
        <li class="max-w-full" style=move || presence.style() node_ref=presence.node()>
            <span class=CHIP>
                <span class="min-w-0 truncate">{move || label.get()}</span>
                <button
                    type="button"
                    data-filter-remove=kind.name()
                    aria-label=remove_label
                    on:click=move |_| on_remove.run(kind)
                    class=remove_class
                >
                    <XIcon class="size-3.5" />
                </button>
            </span>
        </li>
    }
}

/// The question box that turns a plain question into filters, and the
/// chips of the filters it found.
#[component]
pub fn AskBar(
    question: Signal<String>,
    has_ask_failed: Signal<bool>,
    filters: Signal<Vec<Filter>>,
    pressed: Signal<Option<&'static str>>,
    on_type: Callback<String>,
    on_ask: Callback<()>,
    on_remove: Callback<FilterKind>,
    on_clear: Callback<()>,
) -> impl IntoView {
    let field_id = use_id();
    let hint_id = use_id();
    let should_reduce_motion = use_prefers_reduced_motion();
    let slide = use_layout_slide();
    let drawn = RwSignal::new(filters.get_untracked());
    // Effects run after mount, and never on the server. When the chips
    // change places, they are measured before the page shows the new list,
    // then slide there, as elements with `layout='position'`.
    Effect::new(move |_| {
        let next = filters.get();
        let next_kinds = kinds_of(&next);
        let has_moved = drawn.with_untracked(|shown| kinds_of(shown) != next_kinds);
        if has_moved {
            let reduce = should_reduce_motion.get_untracked();
            let travel = spring_of(reduce);
            slide.slide_on_change(travel, reduce);
        }
        drawn.set(next);
    });
    let rows = use_presence_list(
        drawn,
        |filter: &Filter| filter.kind(),
        PresenceMode::PopLayout,
    );
    let has_filters = Signal::derive(move || filters.with(|current| !current.is_empty()));
    let has_no_filter = move || !has_filters.get();
    let ask = move |event: ev::SubmitEvent| {
        event.prevent_default();
        on_ask.run(());
    };
    let ask_class = Signal::derive(move || {
        let is_pressed = pressed.get() == Some("ask");
        cn(&["shrink-0", pressed_solid_of(is_pressed)])
    });
    let described_hint_id = hint_id.clone();
    let described_by =
        Signal::derive(move || described_by_of(has_ask_failed.get(), &described_hint_id));
    let is_invalid = move || has_ask_failed.get().to_string();

    view! {
        <section aria-label="Ask the table" class="flex flex-col gap-2">
            <form on:submit=ask class="flex flex-col gap-1.5">
                <div class="flex items-center gap-2">
                    <label for=field_id.clone() class="text-muted-foreground shrink-0 text-[13px]">
                        "Show me"
                    </label>
                    <Input
                        id=field_id
                        attr:data-ask-field="true"
                        attr:autocomplete="off"
                        attr:placeholder=ASK_EXAMPLE
                        value=question
                        attr:aria-invalid=is_invalid
                        aria_describedby=described_by
                        on_value_change=on_type
                    />
                    <Button r#type="submit" class=ask_class>
                        "Ask"
                    </Button>
                </div>
                <Fold open=has_ask_failed>
                    <p id=hint_id class="text-destructive-ink text-xs">
                        {ASK_FAILED_LINE}
                    </p>
                </Fold>
            </form>
            <div class="flex min-h-7 flex-wrap items-center gap-x-2 gap-y-1.5">
                <Show when=has_no_filter>
                    <p class="text-muted-foreground text-xs">
                        "Name a plan, a region, seats over or under a number, or what renews this quarter"
                    </p>
                </Show>
                <ul
                    aria-label="Filters"
                    class="relative flex flex-wrap items-center gap-1.5"
                    node_ref=slide.node()
                >
                    <For each=move || rows.rows() key=|row| row.key let:row>
                        <FilterChip
                            first=row.item
                            filters=filters
                            presence=row.presence
                            pressed=pressed
                            on_remove=on_remove
                        />
                    </For>
                </ul>
                <Show when=move || has_filters.get()>
                    <Button
                        r#type="button"
                        variant=ButtonVariant::Ghost
                        size=ButtonSize::Sm
                        on_click=move |_| on_clear.run(())
                        class="text-muted-foreground"
                    >
                        "Clear filters"
                    </Button>
                </Show>
            </div>
        </section>
    }
}
