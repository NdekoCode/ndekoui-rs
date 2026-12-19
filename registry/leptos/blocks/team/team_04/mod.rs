pub mod activity_feed;
pub mod data;
pub mod member_list;
pub mod parts;

use leptos::prelude::*;
use ndekoui_leptos::icons::{ChevronRightIcon, SettingsIcon, UserRoundPlusIcon, XIcon};
use ndekoui_leptos::motion::{
    PresenceMode, PresenceMotion, PresenceRow, Target, Transition, use_presence_list,
    use_row_presence, use_swap,
};
use ndekoui_leptos::{use_id, use_prefers_reduced_motion};

use crate::components::lib::motion_presets::EASE_OUT_STRONG;
use crate::components::ui::animated_size::{AnimatedSize, AnimatedSizeAs, SizeAxis};
use crate::components::ui::avatar::Avatar;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::toggle::ToggleSize;
use crate::components::ui::toggle_group::{ToggleGroup, ToggleGroupItem};

use self::activity_feed::ActivityFeed;
use self::data::{
    ACTIVITY, Activity, MEMBERS, Member, Period, Presence, TEAM, WORKSPACE_NAME, figures_of,
    period_label_of,
};
use self::member_list::MemberList;
use self::parts::{SlidingFigure, TeamTile, format_minutes};

const PERIODS: [Period; 2] = [Period::This, Period::Last];

const FACE_COUNT: usize = 4;

const THUMB: &str = "bg-card shadow-[0_1px_2px_rgb(0_0_0/0.08)] hairline-ring ring-foreground/10 dark:bg-foreground/[0.09] dark:ring-foreground/15";

const SURFACE: &str =
    "bg-card hairline-ring ring-border rounded-xl shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const ARRIVE: Transition = Transition::tween(0.18, EASE_OUT_STRONG);

const LEAVE: Transition = Transition::tween(0.12, EASE_OUT_STRONG);

const BLUR_VARIANTS: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        blur: Some(2.0),
        ..Target::NONE
    },
    animate: Target {
        opacity: Some(1.0),
        blur: Some(0.0),
        ..Target::NONE
    },
    exit: Target {
        opacity: Some(0.0),
        blur: Some(2.0),
        ..Target::NONE
    },
    transition: ARRIVE,
    delay: 0.0,
    exit_transition: LEAVE,
    exit_delay: 0.0,
};

const FADE_VARIANTS: PresenceMotion = PresenceMotion {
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
    transition: ARRIVE,
    delay: 0.0,
    exit_transition: LEAVE,
    exit_delay: 0.0,
};

const CLEAR_KEY: &str = "clear";

fn blur_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    BLUR_VARIANTS
}

fn period_value_of(period: Period) -> &'static str {
    match period {
        Period::This => "this",
        Period::Last => "last",
    }
}

fn period_of(value: &str) -> Option<Period> {
    PERIODS
        .into_iter()
        .find(|period| period_value_of(*period) == value)
}

fn count_of(value: usize) -> String {
    value.to_string()
}

fn tracking_label_of(count: usize) -> String {
    let total = MEMBERS.len();
    format!("{count} of {total}")
}

fn tracking_count_of() -> usize {
    let tracking = MEMBERS
        .iter()
        .filter(|member| member.presence == Presence::Tracking);
    tracking.count()
}

fn activity_title_of(member_name: Option<&str>) -> String {
    let Some(member_name) = member_name else {
        return "Recent activity".to_string();
    };
    format!("Activity of {member_name}")
}

fn member_name_of(member_id: Option<&str>) -> Option<&'static str> {
    let member_id = member_id?;
    let member = MEMBERS.iter().find(|candidate| candidate.id == member_id)?;
    Some(member.name)
}

fn activity_of(selected_id: Option<&str>) -> Vec<Activity> {
    let Some(selected_id) = selected_id else {
        return ACTIVITY.to_vec();
    };
    let picked = ACTIVITY.iter().filter(|item| item.member_id == selected_id);
    picked.copied().collect()
}

/// A second press on the picked member shows everyone again.
fn toggled_of(current: Option<&'static str>, member_id: &'static str) -> Option<&'static str> {
    if current == Some(member_id) {
        return None;
    }
    Some(member_id)
}

/// The way back to everyone, present while someone is picked.
fn clear_items_of(has_selection: bool) -> Vec<&'static str> {
    if has_selection {
        return vec![CLEAR_KEY];
    }
    Vec::new()
}

fn face_of(member: &Member) -> impl IntoView {
    view! { <Avatar class="ring-background -ms-1.5 size-7 ring-2" seed=member.name /> }
}

fn period_item_of(period: &Period) -> impl IntoView {
    let value = period_value_of(*period);
    let label = period_label_of(*period);
    view! {
        <ToggleGroupItem value=value class="h-6 rounded-md px-2.5 text-xs">
            {label}
        </ToggleGroupItem>
    }
}

/// One figure of the week, sliding as the period changes.
#[component]
fn Figure(
    label: &'static str,
    #[prop(into)] value: Signal<usize>,
    format: fn(usize) -> String,
) -> impl IntoView {
    view! {
        <div class="flex min-w-0 flex-col gap-0.5">
            <dt class="text-muted-foreground text-xs">{label}</dt>
            <dd class="text-lg font-semibold">
                <SlidingFigure value=value format=format />
            </dd>
        </div>
    }
}

/// The team's name and purpose, its faces and its actions.
#[component]
fn TeamHead() -> impl IntoView {
    let rest_count = MEMBERS.len() - FACE_COUNT;
    let rest_label = format!("+{rest_count}");
    let faces = move || {
        let faces = MEMBERS[..FACE_COUNT].iter().map(face_of);
        faces.collect_view()
    };
    view! {
        <div class="flex flex-col gap-4 sm:flex-row sm:items-start sm:justify-between">
            <div class="flex min-w-0 items-start gap-3">
                <TeamTile name=TEAM.name color=TEAM.color />
                <div class="min-w-0">
                    <h1 class="text-lg font-semibold">{TEAM.name}</h1>
                    <p class="text-muted-foreground text-[13px] text-balance">
                        {TEAM.description}
                    </p>
                </div>
            </div>
            <div class="flex shrink-0 items-center gap-3">
                <span class="flex items-center ps-1.5">
                    {faces}
                    <span class="bg-muted text-muted-foreground ring-background -ms-1.5 inline-flex h-7 min-w-7 items-center justify-center rounded-full px-1 text-[10px] font-medium tabular-nums ring-2">
                        {rest_label}
                    </span>
                </span>
                <Button variant=ButtonVariant::Outline size=ButtonSize::Sm>
                    <UserRoundPlusIcon />
                    "Invite"
                </Button>
                <Button
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::IconSm
                    attr:aria-label="Team settings"
                    class="text-muted-foreground"
                >
                    <SettingsIcon />
                </Button>
            </div>
        </div>
    }
}

/// The figures of the week, with the period they count.
#[component]
fn Figures(period: RwSignal<Period>) -> impl IntoView {
    let figures = Signal::derive(move || figures_of(period.get()));
    let open_tasks = Signal::derive(move || figures.get().open_tasks);
    let done_tasks = Signal::derive(move || figures.get().done_tasks);
    let tracked_minutes = Signal::derive(move || figures.get().tracked_minutes);
    let tracking_count = tracking_count_of();
    let pressed_periods = Signal::derive(move || {
        let value = period_value_of(period.get());
        vec![value.to_string()]
    });
    let change_period = Callback::new(move |values: Vec<String>| {
        let Some(value) = values.first() else {
            return;
        };
        let Some(picked) = period_of(value) else {
            return;
        };
        period.set(picked);
    });
    // Built inside the group, so each item finds it.
    let items = move || {
        let items = PERIODS.iter().map(period_item_of);
        items.collect_view()
    };
    view! {
        <section aria-label="Figures" class="flex flex-col gap-3">
            <ToggleGroup
                attr:aria-label="Period"
                value=pressed_periods
                on_value_change=change_period
                travel=true
                size=ToggleSize::Sm
                indicator_class=THUMB
                class="bg-foreground/[0.05] rounded-lg p-0.5"
            >
                {items}
            </ToggleGroup>
            <dl class="grid grid-cols-2 gap-x-6 gap-y-4 sm:grid-cols-4">
                <Figure label="Open tasks" value=open_tasks format=count_of />
                <Figure label="Done" value=done_tasks format=count_of />
                <Figure label="Tracked" value=tracked_minutes format=format_minutes />
                <Figure label="Tracking now" value=tracking_count format=tracking_label_of />
            </dl>
        </section>
    }
}

/// The title of the activity, swapping with a blur as the pick changes.
#[component]
fn TitleRow(text: String, presence: PresenceRow, motion: Signal<PresenceMotion>) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    view! {
        <span
            class="block whitespace-nowrap"
            style=move || presence.style()
            node_ref=presence.node()
        >
            {text}
        </span>
    }
}

/// The way back to everyone's activity, shown while someone is picked.
#[component]
fn ClearRow(
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
    selected_id: RwSignal<Option<&'static str>>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    let show_everyone = move |_| selected_id.set(None);
    view! {
        <span style=move || presence.style() node_ref=presence.node()>
            <Button
                variant=ButtonVariant::Ghost
                size=ButtonSize::Sm
                on_click=show_everyone
                class="text-muted-foreground"
            >
                <XIcon />
                "Show everyone"
            </Button>
        </span>
    }
}

/// The activity of the team, or of the member picked.
#[component]
fn ActivityPanel(selected_id: RwSignal<Option<&'static str>>) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let selected_name = Signal::derive(move || member_name_of(selected_id.get()));
    let activity_title = Signal::derive(move || activity_title_of(selected_name.get()));
    let activity = Signal::derive(move || activity_of(selected_id.get()));
    let clear_items = Signal::derive(move || {
        let has_selection = selected_name.with(Option::is_some);
        clear_items_of(has_selection)
    });
    let motion = Signal::derive(move || blur_of(should_reduce_motion.get()));
    let titles = use_swap(activity_title, String::clone);
    let clears = use_presence_list(clear_items, |item: &&'static str| *item, PresenceMode::Sync);
    view! {
        <section aria-label="Activity" class=SURFACE>
            <div class="flex min-h-12 items-center justify-between gap-3 px-4 pt-2">
                <h2 class="text-sm font-medium">
                    <AnimatedSize axis=SizeAxis::Width r#as=AnimatedSizeAs::Span>
                        <For each=move || titles.rows() key=|row| row.key.clone() let:row>
                            <TitleRow text=row.item presence=row.presence motion=motion />
                        </For>
                    </AnimatedSize>
                </h2>
                <For each=move || clears.rows() key=|row| row.key let:row>
                    <ClearRow presence=row.presence motion=motion selected_id=selected_id />
                </For>
            </div>
            <div class="px-4 pt-2 pb-2">
                <ActivityFeed activity=activity />
            </div>
        </section>
    }
}

/// A team's page: its figures for the week, its members with the time they
/// tracked, and what they did lately, for everyone or for the member
/// picked.
#[component]
pub fn Team04() -> impl IntoView {
    let members_title_id = use_id();
    let period = RwSignal::new(Period::This);
    let selected_id = RwSignal::new(None::<&'static str>);
    let toggle_member = Callback::new(move |member_id: &'static str| {
        selected_id.update(|current| *current = toggled_of(*current, member_id));
    });
    let labelled_by = members_title_id.clone();
    view! {
        <div class="bg-background text-foreground flex min-h-svh w-full flex-col">
            <header class="hairline-b border-border flex h-11 shrink-0 items-center gap-3 px-3 sm:px-5">
                <nav aria-label="Breadcrumb" class="flex min-w-0 items-center gap-1.5 text-[13px]">
                    <span class="text-muted-foreground">{WORKSPACE_NAME}</span>
                    <ChevronRightIcon class="text-muted-foreground size-3.5" />
                    <span class="text-muted-foreground">"Teams"</span>
                    <ChevronRightIcon class="text-muted-foreground size-3.5" />
                    <span class="truncate font-medium">{TEAM.name}</span>
                </nav>
            </header>
            <main class="mx-auto flex w-full max-w-6xl flex-col gap-6 px-4 py-6 md:px-6">
                <TeamHead />
                <Figures period=period />
                <div class="grid gap-6 lg:grid-cols-[minmax(0,1.5fr)_minmax(0,1fr)]">
                    <section aria-labelledby=labelled_by class=SURFACE>
                        <div class="flex items-baseline justify-between gap-3 px-4 pt-4 pb-2">
                            <h2 id=members_title_id class="text-sm font-medium">
                                "Members"
                            </h2>
                            <p class="text-muted-foreground text-xs">
                                "Pick someone to see their activity"
                            </p>
                        </div>
                        <div class="px-1.5 pb-1.5">
                            <MemberList
                                members=MEMBERS
                                period=period
                                selected_id=selected_id
                                on_toggle=toggle_member
                            />
                        </div>
                    </section>
                    <ActivityPanel selected_id=selected_id />
                </div>
            </main>
        </div>
    }
}
