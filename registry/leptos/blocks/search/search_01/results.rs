use leptos::prelude::*;
use ndekoui_leptos::icons::{
    BookOpenIcon, ChevronRightIcon, CodeIcon, HistoryIcon, Icon, IconProps, MessageCircleIcon,
};
use ndekoui_leptos::motion::{
    PresenceMode, PresenceMotion, PresenceRow, Target, Transition, TravelGroup, use_layout_slide,
    use_presence_list, use_row_presence, use_travel, use_travel_group,
};
use ndekoui_leptos::use_prefers_reduced_motion;

use crate::components::lib::motion_presets::{EASE_OUT_STRONG, SPRING, spring_of};

use super::data::{IndexedPage, PageType};
use super::search::{MarkedPart, marked_parts_of};

const ROW_SHOWN: Target = Target {
    opacity: Some(1.0),
    ..Target::NONE
};

const ROW_HIDDEN: Target = Target {
    opacity: Some(0.0),
    ..Target::NONE
};

const ROW_ENTER: Transition = Transition::tween(0.2, EASE_OUT_STRONG);

const ROW_ENTER_REDUCED: Transition = Transition::tween(0.15, EASE_OUT_STRONG);

const ROW_LEAVE: Transition = Transition::tween(0.1, EASE_OUT_STRONG);

const LIST: &str = "bg-card hairline-ring ring-border dark:bg-foreground/[0.03] relative flex flex-col rounded-xl p-1 shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const OPTION: &str = "hover:bg-foreground/[0.03] relative isolate flex items-start gap-3 rounded-lg p-3 transition-colors duration-100 outline-none";

fn row_enter_of(should_reduce_motion: bool) -> Transition {
    if should_reduce_motion {
        return ROW_ENTER_REDUCED;
    }
    ROW_ENTER
}

fn row_motion_of(should_reduce_motion: bool) -> PresenceMotion {
    PresenceMotion {
        initial: ROW_HIDDEN,
        animate: ROW_SHOWN,
        exit: ROW_HIDDEN,
        transition: row_enter_of(should_reduce_motion),
        delay: 0.0,
        exit_transition: ROW_LEAVE,
        exit_delay: 0.0,
    }
}

fn glyph_of(kind: PageType) -> Icon {
    match kind {
        PageType::Guide => BookOpenIcon,
        PageType::Api => CodeIcon,
        PageType::Changelog => HistoryIcon,
        PageType::Community => MessageCircleIcon,
    }
}

pub fn option_id_of(list_id: &str, index: i32) -> String {
    format!("{list_id}-{index}")
}

fn position_of(results: &[&'static IndexedPage], page: &IndexedPage) -> Option<i32> {
    let position = results.iter().position(|shown| shown.id == page.id);
    let index = position?;
    i32::try_from(index).ok()
}

/// A leaving row keeps the place it had, as motion keeps the last render of a row it plays out.
fn kept_index_of(found: Option<i32>, last: Option<i32>) -> i32 {
    if let Some(index) = found {
        return index;
    }
    last.unwrap_or_default()
}

fn marked_part_of(part: MarkedPart) -> AnyView {
    if part.is_match {
        return view! { <mark class="bg-primary/15 text-foreground rounded-[3px]">{part.text}</mark> }
            .into_any();
    }
    view! { <span>{part.text}</span> }.into_any()
}

fn marked_of(text: &'static str, words: Signal<Vec<String>>) -> impl IntoView + use<> {
    move || {
        let parts = words.with(|words| marked_parts_of(text, words));
        let parts = parts.into_iter().map(marked_part_of);
        parts.collect_view()
    }
}

fn trail_step_of(index: usize, step: &'static str) -> impl IntoView + use<> {
    let has_chevron = index > 0;
    view! {
        <span class="flex min-w-0 items-center gap-1">
            <Show when=move || has_chevron>
                <ChevronRightIcon class="size-3 shrink-0" />
            </Show>
            <span class="truncate">{step}</span>
        </span>
    }
}

fn trail_of(trail: &'static [&'static str]) -> impl IntoView + use<> {
    let steps = trail.iter().enumerate();
    let steps = steps.map(|(index, step)| trail_step_of(index, step));
    let steps = steps.collect_view();
    view! {
        <span class="text-muted-foreground flex min-w-0 items-center gap-1 text-xs">{steps}</span>
    }
}

/// The highlight behind the active result, travelling to the next one as a `layoutId` does.
#[component]
fn Highlight(travel: TravelGroup, transition: Signal<Transition>) -> impl IntoView {
    let mark = use_travel(travel, transition);
    view! {
        <span
            node_ref=mark.node()
            class="bg-foreground/[0.06] absolute inset-0 -z-10 rounded-lg"
        ></span>
    }
}

#[component]
fn ResultRow(
    page: &'static IndexedPage,
    presence: PresenceRow,
    results: Signal<Vec<&'static IndexedPage>>,
    words: Signal<Vec<String>>,
    active_index: Signal<i32>,
    list_id: StoredValue<String>,
    travel: TravelGroup,
    travel_transition: Signal<Transition>,
    row_motion: Signal<PresenceMotion>,
) -> impl IntoView {
    let presence = use_row_presence(presence, row_motion);
    let index = Memo::new(move |last: Option<&i32>| {
        let found = results.with(|shown| position_of(shown, page));
        kept_index_of(found, last.copied())
    });
    let is_active = Memo::new(move |_| index.get() == active_index.get());
    let option_id = move || list_id.with_value(|list_id| option_id_of(list_id, index.get()));
    let is_selected = move || is_active.get().to_string();
    let glyph_props = IconProps::builder()
        .class("text-muted-foreground size-4")
        .build();
    let icon = glyph_of(page.kind);
    let glyph = icon(glyph_props);
    view! {
        <li role="none" style=move || presence.style() node_ref=presence.node()>
            <a
                id=option_id
                role="option"
                aria-selected=is_selected
                href=page.href
                tabindex="-1"
                class=OPTION
            >
                <Show when=move || is_active.get()>
                    <Highlight travel=travel transition=travel_transition />
                </Show>
                <span class="keycap-3d flex size-8 shrink-0 items-center justify-center rounded-lg">
                    {glyph}
                </span>
                <span class="flex min-w-0 flex-1 flex-col gap-1">
                    {trail_of(page.trail)}
                    <span class="text-[13px] font-medium text-pretty">
                        {marked_of(page.title, words)}
                    </span>
                    <span class="text-muted-foreground line-clamp-2 text-xs leading-5 text-pretty">
                        {marked_of(page.excerpt, words)}
                    </span>
                </span>
            </a>
        </li>
    }
}

/// The input keeps the focus; the arrows walk a highlight through these rows.
#[component]
pub fn ResultList(
    list_id: StoredValue<String>,
    #[prop(into)] results: Signal<Vec<&'static IndexedPage>>,
    #[prop(into)] words: Signal<Vec<String>>,
    #[prop(into)] active_index: Signal<i32>,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let row_motion = Signal::derive(move || row_motion_of(should_reduce_motion.get()));
    let travel = use_travel_group();
    let travel_transition = Signal::derive(move || spring_of(should_reduce_motion.get()));
    let slide = use_layout_slide();
    let drawn = RwSignal::new(results.get_untracked());
    // Effects run after mount, and never on the server. The rows are measured before the page
    // shows the new results, then slide there.
    Effect::new(move |_| {
        let next = results.get();
        let is_drawn = drawn.with_untracked(|shown| *shown == next);
        if is_drawn {
            return;
        }
        let reduce = should_reduce_motion.get_untracked();
        slide.slide_on_change(SPRING, reduce);
        drawn.set(next);
    });
    let rows = use_presence_list(
        drawn,
        |page: &&'static IndexedPage| page.id,
        PresenceMode::PopLayout,
    );
    let shown = Signal::derive(move || drawn.get());
    view! {
        <ul
            id=list_id.get_value()
            role="listbox"
            aria-label="Results"
            class=LIST
            node_ref=slide.node()
        >
            <For each=move || rows.rows() key=|row| row.key let:row>
                <ResultRow
                    page=row.item
                    presence=row.presence
                    results=shown
                    words=words
                    active_index=active_index
                    list_id=list_id
                    travel=travel
                    travel_transition=travel_transition
                    row_motion=row_motion
                />
            </For>
        </ul>
    }
}
