//! The members of the team, each with their task and the time they tracked
//! over the week.

use leptos::prelude::*;
use ndekoui_leptos::motion::{Transition, TravelGroup, use_travel, use_travel_group};
use ndekoui_leptos::use_prefers_reduced_motion;

use crate::components::lib::motion_presets::spring_of;

use super::data::{Member, Period};
use super::parts::{IssueTypeGem, PresenceAvatar, SlidingFigure, format_minutes, role_label_of};

const WEEK_TARGET_MINUTES: f64 = 2400.0;

const ROW: &str = "hover:bg-foreground/[0.03] focus-visible:ring-ring/25 relative grid w-full cursor-pointer grid-cols-[minmax(0,1fr)_5.5rem] items-center gap-x-4 gap-y-1 rounded-lg px-3 py-2.5 text-left outline-none focus-visible:ring-[3px] md:grid-cols-[minmax(0,13rem)_minmax(0,1fr)_7rem]";

const BAR: &str = "bg-primary block h-full origin-left rounded-full transition-transform duration-300 ease-(--ease-out-strong)";

fn minutes_of(member: &Member, period: Period) -> usize {
    match period {
        Period::This => member.minutes.this,
        Period::Last => member.minutes.last,
    }
}

fn share_of(minutes: usize) -> f64 {
    let tracked = minutes as f64;
    let share = tracked / WEEK_TARGET_MINUTES;
    share.min(1.0)
}

fn bar_style_of(minutes: usize) -> String {
    let share = share_of(minutes);
    format!("transform:scaleX({share})")
}

/// The issue a member works on, or a quiet line when there is none.
#[component]
fn MemberTaskCell(member: Member) -> impl IntoView {
    let Some(task) = member.task else {
        return view! { <span class="text-muted-foreground text-xs">"No task in progress"</span> }
            .into_any();
    };
    view! {
        <span class="flex min-w-0 items-center gap-1.5">
            <IssueTypeGem issue_type=task.issue_type />
            <span class="text-muted-foreground shrink-0 text-xs tabular-nums">{task.key}</span>
            <span class="truncate text-[13px]">{task.title}</span>
        </span>
    }
    .into_any()
}

/// The tint behind the picked member, travelling from the last one as a
/// `layoutId` does.
#[component]
fn Indicator(travel: TravelGroup, transition: Signal<Transition>) -> impl IntoView {
    let indicator = use_travel(travel, transition);
    view! {
        <span
            node_ref=indicator.node()
            aria-hidden="true"
            class="bg-foreground/[0.05] absolute inset-0 rounded-lg"
        ></span>
    }
}

/// One member, pressed to follow their activity.
#[component]
fn MemberRow(
    member: Member,
    period: Signal<Period>,
    is_selected: Signal<bool>,
    indicator: TravelGroup,
    on_toggle: Callback<&'static str>,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let transition = Signal::derive(move || spring_of(should_reduce_motion.get()));
    let minutes = Signal::derive(move || minutes_of(&member, period.get()));
    let bar_style = move || bar_style_of(minutes.get());
    let pressed = move || is_selected.get().to_string();
    let member_id = member.id;
    let toggle = move |_| on_toggle.run(member_id);
    let role_label = role_label_of(member.role);
    let title = member.title;
    let role_line = format!("{role_label} · {title}");
    view! {
        <li class="relative">
            <Show when=move || is_selected.get()>
                <Indicator travel=indicator transition=transition />
            </Show>
            <button type="button" aria-pressed=pressed on:click=toggle class=ROW>
                <span class="flex min-w-0 items-center gap-3">
                    <PresenceAvatar member=member />
                    <span class="min-w-0">
                        <span class="block truncate text-[13px] leading-5 font-medium">
                            {member.name}
                        </span>
                        <span class="text-muted-foreground block truncate text-xs">
                            {role_line}
                        </span>
                    </span>
                </span>
                <span class="col-span-2 row-start-2 min-w-0 ps-11 md:col-span-1 md:row-start-1 md:ps-0">
                    <MemberTaskCell member=member />
                </span>
                <span class="flex flex-col items-end gap-1.5">
                    <SlidingFigure
                        value=minutes
                        format=format_minutes
                        class="text-[13px] font-medium"
                    />
                    <span
                        aria-hidden="true"
                        class="bg-foreground/[0.06] block h-1 w-full overflow-hidden rounded-full"
                    >
                        <span style=bar_style class=BAR></span>
                    </span>
                </span>
            </button>
        </li>
    }
}

/// The members of the team; the one picked carries a tint that travels to
/// the next pick.
#[component]
pub fn MemberList(
    members: &'static [Member],
    #[prop(into)] period: Signal<Period>,
    #[prop(into)] selected_id: Signal<Option<&'static str>>,
    on_toggle: Callback<&'static str>,
) -> impl IntoView {
    let indicator = use_travel_group();
    let row_of = move |member: &Member| {
        let member_id = member.id;
        let is_selected = Signal::derive(move || selected_id.get() == Some(member_id));
        view! {
            <MemberRow
                member=*member
                period=period
                is_selected=is_selected
                indicator=indicator
                on_toggle=on_toggle
            />
        }
    };
    // Built inside the list, so each row is owned by it.
    let rows = move || {
        let rows = members.iter().map(row_of);
        rows.collect_view()
    };
    view! {
        <ul aria-label="Members" class="flex flex-col">
            {rows}
        </ul>
    }
}
