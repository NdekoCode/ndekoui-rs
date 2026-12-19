pub mod data;
pub mod member_row;

use leptos::html::Section;
use leptos::prelude::*;
use ndekoui_leptos::icons::UsersIcon;
use ndekoui_leptos::{use_id, use_prefers_reduced_motion};

use crate::components::hooks::use_autoplay::{
    Autoplay, AutoplayOptions, AutoplayStep, use_autoplay,
};
use crate::components::hooks::use_kept_height::use_kept_height;
use crate::components::lib::demonstration::{PRESS_LEAD_MS, use_press};

use self::data::{GROUPS, Group, Member, SECTION};
use self::member_row::MemberRow;

const FIRST_SHOWN_ID: &str = "ben";

const SECOND_SHOWN_ID: &str = "rosa";

const READ_MS: f64 = 3600.0;

/// The open rows: `None` until someone opens one, so all closed while the
/// demonstration plays and one open under reduced motion.
type OpenIds = Option<Vec<&'static str>>;

fn open_ids_of(state: &OpenIds, should_reduce_motion: bool) -> Vec<&'static str> {
    if let Some(ids) = state {
        return ids.clone();
    }
    if should_reduce_motion {
        return vec![FIRST_SHOWN_ID];
    }
    Vec::new()
}

fn with_toggled(ids: &[&'static str], id: &'static str, is_open: bool) -> Vec<&'static str> {
    let others = ids.iter().filter(|candidate| **candidate != id);
    let mut others: Vec<&'static str> = others.copied().collect();
    if is_open {
        others.push(id);
    }
    others
}

fn people_word_of(count: usize) -> String {
    if count == 1 {
        return "1 person".to_string();
    }
    format!("{count} people")
}

fn member_row_of(
    member: &'static Member,
    open_ids: Memo<Vec<&'static str>>,
    pressed: Signal<Option<&'static str>>,
    on_toggle: Callback<&'static str>,
) -> impl IntoView {
    let member_id = member.id;
    let is_open = Signal::derive(move || open_ids.with(|ids| ids.contains(&member_id)));
    let is_pressed = Signal::derive(move || pressed.get() == Some(member_id));
    view! { <MemberRow member=member is_open=is_open is_pressed=is_pressed on_toggle=on_toggle /> }
}

/// One team: its name, how many people it holds and their rows.
#[component]
fn TeamGroup(
    group: &'static Group,
    open_ids: Memo<Vec<&'static str>>,
    pressed: Signal<Option<&'static str>>,
    on_toggle: Callback<&'static str>,
) -> impl IntoView {
    let heading_id = use_id();
    let count = people_word_of(group.members.len());
    let rows = move || {
        let rows = group
            .members
            .iter()
            .map(|member| member_row_of(member, open_ids, pressed, on_toggle));
        rows.collect_view()
    };
    view! {
        <section aria-labelledby=heading_id.clone() class="flex flex-col gap-2">
            <h3 id=heading_id.clone() class="flex items-baseline gap-2 px-3 text-[13px] font-medium">
                {group.name}
                <span class="text-muted-foreground text-xs font-normal tabular-nums">{count}</span>
            </h3>
            <ul class="flex flex-col gap-1">{rows}</ul>
        </section>
    }
}

/// The team as named groups of rows, each opening in place onto a bio. A
/// demonstration opens two rows in turn until the first press.
#[component]
pub fn TeamSections02() -> impl IntoView {
    let state = RwSignal::new(None::<Vec<&'static str>>);
    let (pressed, press) = use_press::<&'static str>();
    let should_reduce_motion = use_prefers_reduced_motion();
    let open_ids = Memo::new(move |_| {
        let is_still = should_reduce_motion.get();
        state.with(|state| open_ids_of(state, is_still))
    });
    let set_open = move |id: &'static str, is_open: bool| {
        let next = open_ids.with_untracked(|ids| with_toggled(ids, id, is_open));
        state.set(Some(next));
    };
    let toggle = Callback::new(move |id: &'static str| {
        let is_open = open_ids.with_untracked(|ids| ids.contains(&id));
        set_open(id, !is_open);
    });
    let press_lead = PRESS_LEAD_MS as f64;
    let steps = vec![
        AutoplayStep::new(2200.0, move || press.run(FIRST_SHOWN_ID)),
        AutoplayStep::new(press_lead, move || set_open(FIRST_SHOWN_ID, true)),
        AutoplayStep::new(READ_MS, move || press.run(FIRST_SHOWN_ID)),
        AutoplayStep::new(press_lead, move || set_open(FIRST_SHOWN_ID, false)),
        AutoplayStep::new(1200.0, move || press.run(SECOND_SHOWN_ID)),
        AutoplayStep::new(press_lead, move || set_open(SECOND_SHOWN_ID, true)),
        AutoplayStep::new(READ_MS, move || press.run(SECOND_SHOWN_ID)),
        AutoplayStep::new(press_lead, move || set_open(SECOND_SHOWN_ID, false)),
    ];
    let options = AutoplayOptions::new()
        .loop_after(2400.0)
        .on_reset(move || state.set(None));
    let Autoplay { node_ref, .. } = use_autoplay::<Section>(steps, options);
    use_kept_height(node_ref);
    view! {
        <section node_ref=node_ref class="@container min-h-[56rem]">
            <div class="mx-auto grid max-w-6xl gap-10 px-4 py-16 @2xl:px-6 @2xl:py-24 @4xl:grid-cols-[minmax(0,2fr)_minmax(0,3fr)] @4xl:gap-16 @5xl:px-8">
                <header class="flex max-w-xl flex-col gap-3 self-start">
                    <p class="text-primary-ink flex items-center gap-1.5 text-[13px] font-medium">
                        <UsersIcon class="size-4" />
                        {SECTION.label}
                    </p>
                    <h2 class="text-2xl font-semibold text-balance @2xl:text-3xl">{SECTION.title}</h2>
                    <p class="text-muted-foreground text-base text-pretty">{SECTION.lead}</p>
                </header>
                <div class="flex flex-col gap-8">
                    <For each=|| GROUPS.iter() key=|group| group.id let:group>
                        <TeamGroup group=group open_ids=open_ids pressed=pressed on_toggle=toggle />
                    </For>
                </div>
            </div>
        </section>
    }
}
