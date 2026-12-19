pub mod data;
pub mod member_bio;
pub mod member_card;
pub mod opening_card;

use leptos::html::Section;
use leptos::prelude::*;
use ndekoui_leptos::icons::UsersIcon;
use ndekoui_leptos::use_prefers_reduced_motion;

use crate::components::hooks::use_autoplay::{
    Autoplay, AutoplayOptions, AutoplayStep, use_autoplay,
};
use crate::components::hooks::use_kept_height::use_kept_height;
use crate::components::lib::demonstration::{PRESS_LEAD_MS, use_press};

use self::data::{MEMBERS, Member, SECTION};
use self::member_card::MemberCard;
use self::opening_card::OpeningCard;

/// From two columns on, this card sits in the last row, so opening its bio
/// moves no other card.
const SHOWN_ID: &str = "mei";

/// The open bios: `None` until someone opens one, so closed while the
/// demonstration plays and one open under reduced motion.
type OpenIds = Option<Vec<&'static str>>;

fn open_ids_of(state: &OpenIds, should_reduce_motion: bool) -> Vec<&'static str> {
    if let Some(ids) = state {
        return ids.clone();
    }
    if should_reduce_motion {
        return vec![SHOWN_ID];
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

fn member_item_of(
    member: &'static Member,
    open_ids: Memo<Vec<&'static str>>,
    pressed: Signal<Option<&'static str>>,
    on_toggle: Callback<&'static str>,
) -> impl IntoView {
    let member_id = member.id;
    let is_open = Signal::derive(move || open_ids.with(|ids| ids.contains(&member_id)));
    let is_pressed = Signal::derive(move || pressed.get() == Some(member_id));
    view! {
        <li>
            <MemberCard member=member is_open=is_open is_pressed=is_pressed on_toggle=on_toggle />
        </li>
    }
}

/// A grid of the team, each card with a bio that opens in place, and one
/// dashed seat for the role still open. A demonstration opens one bio and
/// closes it again until the first press.
#[component]
pub fn TeamSections01() -> impl IntoView {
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
        AutoplayStep::new(2600.0, move || press.run(SHOWN_ID)),
        AutoplayStep::new(press_lead, move || set_open(SHOWN_ID, true)),
        AutoplayStep::new(4200.0, move || press.run(SHOWN_ID)),
        AutoplayStep::new(press_lead, move || set_open(SHOWN_ID, false)),
    ];
    let options = AutoplayOptions::new()
        .loop_after(2400.0)
        .on_reset(move || state.set(None));
    let Autoplay { node_ref, .. } = use_autoplay::<Section>(steps, options);
    use_kept_height(node_ref);
    let members = move || {
        let members = MEMBERS
            .iter()
            .map(|member| member_item_of(member, open_ids, pressed, toggle));
        members.collect_view()
    };
    view! {
        <section node_ref=node_ref class="@container min-h-[61rem]">
            <div class="mx-auto flex max-w-6xl flex-col gap-10 px-4 py-16 @2xl:px-6 @2xl:py-24 @5xl:px-8">
                <header class="flex max-w-2xl flex-col gap-3">
                    <p class="text-primary-ink flex items-center gap-1.5 text-[13px] font-medium">
                        <UsersIcon class="size-4" />
                        {SECTION.label}
                    </p>
                    <h2 class="text-2xl font-semibold text-balance @2xl:text-3xl">{SECTION.title}</h2>
                    <p class="text-muted-foreground text-base text-pretty">{SECTION.lead}</p>
                </header>
                <ul class="grid items-start gap-3 @xl:grid-cols-2 @4xl:grid-cols-3 @6xl:grid-cols-4">
                    {members}
                    <li>
                        <OpeningCard />
                    </li>
                </ul>
            </div>
        </section>
    }
}
