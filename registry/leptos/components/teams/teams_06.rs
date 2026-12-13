use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::effect::{Timer, start_timeout};
use ndekoui_leptos::icons::{ArchiveIcon, ArchiveRestoreIcon, CheckIcon, LoaderIcon};
use ndekoui_leptos::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_layout_slide,
    use_row_presence, use_swap,
};
use ndekoui_leptos::{use_id, use_prefers_reduced_motion};

use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::input::Input;
use crate::components::ui::switch::Switch;
use crate::components::ui::toggle_group::{ToggleGroup, ToggleGroupItem};

use super::parts::segments::{Segment, Segments};
use super::parts::swap::Swap;
use super::parts::team_tile::{TeamTile, TileSize};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SaveState {
    Idle,
    Saving,
    Saved,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum HoldState {
    Idle,
    Holding,
    Archived,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Swatch {
    id: &'static str,
    label: &'static str,
    color: &'static str,
}

const SWATCHES: [Swatch; 5] = [
    Swatch {
        id: "blue",
        label: "Blue",
        color: "var(--info)",
    },
    Swatch {
        id: "indigo",
        label: "Indigo",
        color: "var(--primary)",
    },
    Swatch {
        id: "green",
        label: "Green",
        color: "var(--success)",
    },
    Swatch {
        id: "amber",
        label: "Amber",
        color: "var(--warning)",
    },
    Swatch {
        id: "grey",
        label: "Grey",
        color: "var(--muted-foreground)",
    },
];

const VISIBILITY_SEGMENTS: [Segment; 2] = [("public", "Public"), ("private", "Private")];

const SAVE_DELAY_MS: u64 = 700;
const SAVED_RESET_MS: u64 = 1500;
const HOLD_DURATION_MS: u64 = 1600;
const HOLD_KEYS: [&str; 2] = [" ", "Enter"];

const MORPH: Transition = Transition::spring(0.3, 0.0);
const ARRIVE: Transition = Transition::tween(0.18, CubicBezier::new(0.23, 1.0, 0.32, 1.0));
const LEAVE: Transition = Transition::tween(0.12, CubicBezier::new(0.23, 1.0, 0.32, 1.0));

const BLUR_HIDDEN: Target = Target {
    opacity: Some(0.0),
    blur: Some(2.0),
    ..Target::NONE
};

const BLUR_VARIANTS: PresenceMotion = PresenceMotion {
    initial: BLUR_HIDDEN,
    animate: Target {
        opacity: Some(1.0),
        blur: Some(0.0),
        ..Target::NONE
    },
    exit: BLUR_HIDDEN,
    transition: ARRIVE,
    delay: 0.0,
    exit_transition: LEAVE,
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
    transition: ARRIVE,
    delay: 0.0,
    exit_transition: LEAVE,
    exit_delay: 0.0,
};

const SWATCH_RING: &str =
    "bg-transparent shadow-[0_0_0_1.5px_color-mix(in_oklab,var(--foreground)_35%,transparent)]";

const HOLD_LAYER: &str = "bg-destructive pointer-events-none absolute inset-0 flex items-center justify-center gap-2 rounded-[inherit] text-white";

const HOLD_FILL: &str = "[clip-path:inset(0_100%_0_0)] transition-[clip-path] duration-200 ease-(--ease-out-strong) group-data-filled/button:[clip-path:inset(0)] group-data-filled/button:duration-[1600ms] group-data-filled/button:ease-linear";

const HOLD_FILL_REDUCED: &str = "opacity-0 transition-opacity duration-200 group-data-filled/button:opacity-100 group-data-filled/button:duration-[1600ms] group-data-filled/button:ease-linear";

const ROW: &str = "grid gap-x-6 gap-y-2 sm:grid-cols-[8rem_minmax(0,1fr)]";

const ROW_LABEL: &str = "text-[13px] font-medium sm:pt-1.5";

fn morph_of(should_reduce_motion: bool) -> Transition {
    if should_reduce_motion {
        return Transition::Instant;
    }
    MORPH
}

fn blur_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    BLUR_VARIANTS
}

fn hold_fill_of(should_reduce_motion: bool) -> &'static str {
    if should_reduce_motion {
        return HOLD_FILL_REDUCED;
    }
    HOLD_FILL
}

fn save_label_of(state: SaveState) -> &'static str {
    match state {
        SaveState::Saving => "Saving",
        SaveState::Saved => "Saved",
        SaveState::Idle => "Save",
    }
}

fn save_key_of(state: SaveState) -> String {
    let key = match state {
        SaveState::Saving => "saving",
        SaveState::Saved => "saved",
        SaveState::Idle => "idle",
    };
    key.to_string()
}

fn save_glyph_of(state: SaveState) -> Option<AnyView> {
    match state {
        SaveState::Saving => Some(view! { <LoaderIcon class="animate-spin" /> }.into_any()),
        SaveState::Saved => Some(view! { <CheckIcon /> }.into_any()),
        SaveState::Idle => None,
    }
}

fn visibility_hint_of(visibility: &str) -> &'static str {
    if visibility == "private" {
        return "Only the people you invite can see and join this team";
    }
    "Anyone in Fernhall can find this team and ask to join"
}

fn approval_hint_of(is_private: bool) -> &'static str {
    if is_private {
        return "Private teams only take people you invite";
    }
    "A manager approves each request before someone joins"
}

fn swatch_by_id(swatch_id: &str) -> Swatch {
    let found = SWATCHES.iter().find(|swatch| swatch.id == swatch_id);
    if let Some(swatch) = found {
        return *swatch;
    }
    SWATCHES[0]
}

fn is_hold_key(key: &str) -> bool {
    HOLD_KEYS.contains(&key)
}

fn filled_of(is_filled: bool) -> Option<&'static str> {
    if is_filled {
        return Some("true");
    }
    None
}

/// One timeout at a time, cleared when the next one starts, when it is
/// cancelled, and when the component goes away.
#[derive(Clone, Copy)]
struct Schedule {
    timer: StoredValue<Option<Timer>>,
}

impl Schedule {
    fn new() -> Self {
        let timer = StoredValue::new(None::<Timer>);
        on_cleanup(move || {
            let running = timer.get_value();
            if let Some(running) = running {
                running.clear();
            }
        });
        Self { timer }
    }

    fn cancel(self) {
        let running = self.timer.get_value();
        if let Some(running) = running {
            running.clear();
        }
        self.timer.set_value(None);
    }

    fn run(self, task: impl FnOnce() + 'static, delay_ms: u64) {
        self.cancel();
        let timer = self.timer;
        let started = start_timeout(
            move || {
                timer.set_value(None);
                task();
            },
            delay_ms,
        );
        self.timer.set_value(Some(started));
    }
}

/// The team's name, saved through Saving and Saved.
#[component]
fn NameField(saved_name: RwSignal<String>) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let input_id = use_id();
    let draft = RwSignal::new(saved_name.get_untracked());
    let save_state = RwSignal::new(SaveState::Idle);
    let schedule = Schedule::new();
    let slide = use_layout_slide();
    let trimmed = Signal::derive(move || draft.with(|text| text.trim().to_string()));
    let is_empty = Signal::derive(move || trimmed.with(String::is_empty));
    let can_save = Signal::derive(move || {
        let is_dirty = saved_name.with(|saved| trimmed.with(|text| text != saved));
        is_dirty && !is_empty.get()
    });
    let is_save_disabled = Signal::derive(move || {
        let is_busy = save_state.get() != SaveState::Idle;
        !can_save.get() && !is_busy
    });
    // The label slides to its new place as the glyph beside it changes.
    let move_to = move |next: SaveState| {
        let reduce = should_reduce_motion.get_untracked();
        slide.slide_on_change(morph_of(reduce), reduce);
        save_state.set(next);
    };
    let submit = move |event: leptos::ev::SubmitEvent| {
        event.prevent_default();
        if !can_save.get_untracked() {
            return;
        }
        move_to(SaveState::Saving);
        let finish_saving = move || {
            saved_name.set(trimmed.get_untracked());
            move_to(SaveState::Saved);
            schedule.run(move || move_to(SaveState::Idle), SAVED_RESET_MS);
        };
        schedule.run(finish_saving, SAVE_DELAY_MS);
    };
    let save_key = Signal::derive(move || save_key_of(save_state.get()));
    let value = Signal::derive(move || draft.get());
    let label_for = input_id.clone();
    view! {
        <form on:submit=submit class=ROW>
            <label for=label_for class=ROW_LABEL>
                "Name"
            </label>
            <div class="flex gap-2">
                <Input
                    id=input_id
                    value=value
                    on_value_change=move |text: String| draft.set(text)
                    attr:aria-invalid=move || is_empty.get().to_string()
                    class="flex-1"
                />
                <Button r#type="submit" variant=ButtonVariant::Outline disabled=is_save_disabled>
                    <Swap swap_key=save_key>{move || save_glyph_of(save_state.get())}</Swap>
                    <span node_ref=slide.item()>{move || save_label_of(save_state.get())}</span>
                </Button>
            </div>
        </form>
    }
}

/// The colour of the team's tile, as a row of swatches.
#[component]
fn ColourField(swatch_id: RwSignal<&'static str>) -> impl IntoView {
    let label_id = use_id();
    let pressed_values = Signal::derive(move || vec![swatch_id.get().to_string()]);
    let change_value = move |next_values: Vec<String>| {
        let Some(next_value) = next_values.first() else {
            return;
        };
        let found = SWATCHES
            .iter()
            .find(|candidate| candidate.id == next_value.as_str());
        if let Some(swatch) = found {
            swatch_id.set(swatch.id);
        }
    };
    // Built inside the group, so each item finds it.
    let swatches = move || {
        SWATCHES
            .iter()
            .map(|swatch| {
                let gem_style = format!("--gem:{}", swatch.color);
                view! {
                    <ToggleGroupItem
                        value=swatch.id
                        attr:aria-label=swatch.label
                        class="size-8 min-w-8 rounded-full p-0 hover:bg-transparent data-pressed:bg-transparent"
                    >
                        <span
                            aria-hidden="true"
                            style=gem_style
                            class="gem-plate block size-5 rounded-full"
                        ></span>
                    </ToggleGroupItem>
                }
            })
            .collect_view()
    };
    let labelled_by = label_id.clone();
    view! {
        <div class=ROW>
            <p id=label_id class=ROW_LABEL>
                "Colour"
            </p>
            <ToggleGroup
                attr:aria-labelledby=labelled_by
                value=pressed_values
                on_value_change=change_value
                travel=true
                indicator_class=SWATCH_RING
                class="gap-1"
            >
                {swatches}
            </ToggleGroup>
        </div>
    }
}

/// One hint of the visibility, entering, at rest or leaving.
#[component]
fn HintRow(
    visibility: &'static str,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    view! {
        <p
            class="text-muted-foreground text-xs"
            style=move || presence.style()
            node_ref=presence.node()
        >
            {visibility_hint_of(visibility)}
        </p>
    }
}

/// Who can find the team, with what that means below.
#[component]
fn VisibilityField(visibility: RwSignal<&'static str>) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let label_id = use_id();
    let motion = Signal::derive(move || blur_of(should_reduce_motion.get()));
    let hints = use_swap(visibility, |value: &&'static str| *value);
    view! {
        <div class=ROW>
            <p id=label_id class=ROW_LABEL>
                "Visibility"
            </p>
            <div class="flex flex-col gap-2">
                <Segments
                    value=visibility
                    segments=&VISIBILITY_SEGMENTS
                    on_value_change=move |value: &'static str| visibility.set(value)
                    label="Visibility"
                    class="w-48"
                />
                <AnimatedSize>
                    <div class="relative">
                        <For each=move || hints.rows() key=|row| row.key let:row>
                            <HintRow visibility=row.item presence=row.presence motion=motion />
                        </For>
                    </div>
                </AnimatedSize>
            </div>
        </div>
    }
}

/// Whether a manager approves each join request; private teams take none.
#[component]
fn ApprovalField(
    #[prop(into)] is_private: Signal<bool>,
    is_required: RwSignal<bool>,
) -> impl IntoView {
    let label_id = use_id();
    let hint_id = use_id();
    let is_on = Signal::derive(move || is_required.get() && !is_private.get());
    let labelled_by = label_id.clone();
    let described_by = hint_id.clone();
    view! {
        <div class=ROW>
            <p id=label_id class=ROW_LABEL>
                "Join requests"
            </p>
            <div class="flex items-start gap-3 sm:pt-1">
                <Switch
                    checked=is_on
                    disabled=is_private
                    on_checked_change=move |checked: bool| is_required.set(checked)
                    attr:aria-labelledby=labelled_by
                    attr:aria-describedby=described_by
                />
                <p id=hint_id class="text-muted-foreground text-xs">
                    {move || approval_hint_of(is_private.get())}
                </p>
            </div>
        </div>
    }
}

/// The label of the hold button, drawn twice: on the button and on the
/// fill that covers it.
#[component]
fn HoldLabel() -> impl IntoView {
    view! {
        <ArchiveIcon />
        "Hold to archive"
    }
}

/// The hold button and what it does, before the team is archived.
#[component]
fn HoldButton(hold_state: RwSignal<HoldState>, schedule: Schedule) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let is_filled = move || filled_of(hold_state.get() == HoldState::Holding);
    let fill_class = move || cn(&[HOLD_LAYER, hold_fill_of(should_reduce_motion.get())]);
    let start_hold = move || {
        if hold_state.get_untracked() != HoldState::Idle {
            return;
        }
        hold_state.set(HoldState::Holding);
        schedule.run(
            move || hold_state.set(HoldState::Archived),
            HOLD_DURATION_MS,
        );
    };
    let cancel_hold = move || {
        if hold_state.get_untracked() != HoldState::Holding {
            return;
        }
        schedule.cancel();
        hold_state.set(HoldState::Idle);
    };
    let press_pointer = move |event: leptos::ev::PointerEvent| {
        if event.button() == 0 {
            start_hold();
        }
    };
    let press_key = move |event: leptos::ev::KeyboardEvent| {
        if !is_hold_key(&event.key()) {
            return;
        }
        event.prevent_default();
        if !event.repeat() {
            start_hold();
        }
    };
    let release_key = move |event: leptos::ev::KeyboardEvent| {
        if is_hold_key(&event.key()) {
            cancel_hold();
        }
    };
    view! {
        <Button
            variant=ButtonVariant::Outline
            attr:data-filled=is_filled
            on_pointer_down=press_pointer
            on:pointerup=move |_| cancel_hold()
            on:pointerleave=move |_| cancel_hold()
            on:pointercancel=move |_| cancel_hold()
            on_key_down=press_key
            on_key_up=release_key
            on:blur=move |_| cancel_hold()
            on:contextmenu=move |event: leptos::ev::MouseEvent| event.prevent_default()
            class="touch-manipulation [-webkit-touch-callout:none]"
        >
            <HoldLabel />
            <span aria-hidden="true" class=fill_class>
                <HoldLabel />
            </span>
        </Button>
        <p class="text-muted-foreground text-xs">
            "Tasks and time stay readable. Nobody can add to the team"
        </p>
    }
}

fn archive_content_of(
    is_archived: bool,
    hold_state: RwSignal<HoldState>,
    schedule: Schedule,
) -> AnyView {
    if !is_archived {
        return view! { <HoldButton hold_state=hold_state schedule=schedule /> }.into_any();
    }
    view! {
        <div class="flex flex-wrap items-center gap-3">
            <p class="text-[13px]">"The team is archived"</p>
            <Button
                size=ButtonSize::Sm
                variant=ButtonVariant::Outline
                on_click=move |_| hold_state.set(HoldState::Idle)
            >
                <ArchiveRestoreIcon />
                "Restore"
            </Button>
        </div>
    }
    .into_any()
}

/// The archive control or its archived notice, entering, at rest or
/// leaving.
#[component]
fn ArchiveRow(
    is_archived: bool,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
    hold_state: RwSignal<HoldState>,
    schedule: Schedule,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    view! {
        <div
            class="flex flex-col items-start gap-2"
            style=move || presence.style()
            node_ref=presence.node()
        >
            {archive_content_of(is_archived, hold_state, schedule)}
        </div>
    }
}

/// Archiving the team takes a press held until the fill covers the button.
#[component]
fn ArchiveField() -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let hold_state = RwSignal::new(HoldState::Idle);
    let schedule = Schedule::new();
    let motion = Signal::derive(move || blur_of(should_reduce_motion.get()));
    let is_archived = Signal::derive(move || hold_state.get() == HoldState::Archived);
    let rows = use_swap(is_archived, |archived: &bool| *archived);
    view! {
        <div class=ROW>
            <p class=ROW_LABEL>"Archive"</p>
            <AnimatedSize>
                <div aria-live="polite" class="relative">
                    <For each=move || rows.rows() key=|row| row.key let:row>
                        <ArchiveRow
                            is_archived=row.item
                            presence=row.presence
                            motion=motion
                            hold_state=hold_state
                            schedule=schedule
                        />
                    </For>
                </div>
            </AnimatedSize>
        </div>
    }
}

/// The settings of a team: its name, colour, visibility, join requests,
/// and an archive held down to confirm.
#[component]
pub fn Teams06() -> impl IntoView {
    let name = RwSignal::new("Atlas Redesign".to_string());
    let swatch_id = RwSignal::new(SWATCHES[0].id);
    let visibility = RwSignal::new("public");
    let is_approval_required = RwSignal::new(true);
    let swatch = Signal::derive(move || swatch_by_id(swatch_id.get()));
    let is_private = Signal::derive(move || visibility.get() == "private");
    let section_label = move || format!("Settings of {}", name.get());
    let tile_key = Signal::derive(move || format!("{}-{}", swatch.get().id, name.get()));
    let tile = move || {
        let tile_name = name.get();
        let tile_color = swatch.get().color;
        view! { <TeamTile name=tile_name color=tile_color size=TileSize::Lg /> }
    };
    view! {
        <section
            aria-label=section_label
            class="bg-card hairline-ring ring-border flex w-full max-w-[34rem] flex-col gap-6 rounded-xl p-5 shadow-[0_1px_2px_rgb(0_0_0/0.04)]"
        >
            <div class="flex items-center gap-3">
                <Swap swap_key=tile_key>{tile}</Swap>
                <div class="min-w-0">
                    <h3 class="truncate text-sm font-medium">{move || name.get()}</h3>
                    <p class="text-muted-foreground text-xs">"Team settings"</p>
                </div>
            </div>
            <NameField saved_name=name />
            <ColourField swatch_id=swatch_id />
            <VisibilityField visibility=visibility />
            <ApprovalField is_private=is_private is_required=is_approval_required />
            <ArchiveField />
        </section>
    }
}
