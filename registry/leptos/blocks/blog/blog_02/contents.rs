use leptos::ev::MouseEvent;
use leptos::prelude::*;
use ndekoui_leptos::icons::ChevronDownIcon;
use ndekoui_leptos::motion::{Transition, TravelGroup, use_travel, use_travel_group};
use ndekoui_leptos::{cn, use_prefers_reduced_motion};

use crate::components::lib::demonstration::pressed_quiet_of;
use crate::components::lib::motion_presets::spring_of;
use crate::components::lib::recipes::FOCUS_RING;
use crate::components::ui::collapsible::{Collapsible, CollapsibleContent, CollapsibleTrigger};

use super::data::{SECTIONS, Section};
use super::heading_id_of;

const LINK: &str = "text-muted-foreground hover:text-foreground block rounded-sm py-1.5 text-[13px] text-pretty transition-[color,scale] duration-150";

const MARKER: &str = "bg-primary absolute inset-y-1.5 -start-px w-0.5 rounded-full";

const TRIGGER: &str = "flex h-11 w-full items-center gap-2 rounded-md text-start";

const TITLE: &str = "min-w-0 truncate text-[13px] font-medium";

const CHEVRON: &str =
    "text-muted-foreground ms-auto size-4 shrink-0 transition-transform duration-200";

fn current_of(is_active: bool) -> Option<&'static str> {
    if is_active {
        return Some("location");
    }
    None
}

fn active_look_of(is_active: bool) -> &'static str {
    if is_active {
        return "text-foreground";
    }
    ""
}

fn turn_of(is_open: bool) -> &'static str {
    if is_open {
        return "rotate-180";
    }
    ""
}

fn section_title_of(section_id: &str) -> &'static str {
    let section = SECTIONS.iter().find(|candidate| candidate.id == section_id);
    let Some(section) = section else {
        return SECTIONS[0].title;
    };
    section.title
}

/// `@starting-style` also plays when the page loads, so the title fades in only once it replaced
/// another.
fn title_entrance_of(has_changed: bool) -> &'static str {
    if has_changed {
        return "transition-opacity duration-150 starting:opacity-0";
    }
    ""
}

/// Whether the demonstration presses the contents link of `section_id`.
fn is_link_pressed(pressed: Option<&'static str>, section_id: &str) -> bool {
    let control = pressed.and_then(|control| control.strip_prefix("toc-"));
    control == Some(section_id)
}

fn href_of(base_id: &str, section_id: &str) -> String {
    let heading_id = heading_id_of(base_id, section_id);
    format!("#{heading_id}")
}

#[component]
fn ContentsLink(
    section: &'static Section,
    href: String,
    #[prop(into)] is_active: Signal<bool>,
    #[prop(into)] is_pressed: Signal<bool>,
    on_jump: Callback<&'static str>,
    #[prop(optional)] class: &'static str,
) -> impl IntoView {
    let classes = move || {
        let active_look = active_look_of(is_active.get());
        let pressed_look = pressed_quiet_of(is_pressed.get());
        cn(&[LINK, active_look, pressed_look, FOCUS_RING, class])
    };
    let jump = move |event: MouseEvent| {
        event.prevent_default();
        on_jump.run(section.id);
    };
    view! {
        <a
            href=href
            aria-current=move || current_of(is_active.get())
            on:click=jump
            class=classes
        >
            {section.title}
        </a>
    }
}

/// The line on the rail of the contents, travelling to the section being read, as a `layoutId`
/// does.
#[component]
fn Marker(travel: TravelGroup, transition: Signal<Transition>) -> impl IntoView {
    let mark = use_travel(travel, transition);
    view! { <span node_ref=mark.node() class=MARKER></span> }
}

/// The contents beside the post on wide screens, a marker on the section being read.
#[component]
pub fn TableOfContents(
    #[prop(into)] active_id: Signal<&'static str>,
    base_id: String,
    on_jump: Callback<&'static str>,
    #[prop(into)] pressed: Signal<Option<&'static str>>,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let marker = use_travel_group();
    let transition = Signal::derive(move || spring_of(should_reduce_motion.get()));
    let rows = SECTIONS.iter().map(|section| {
        let is_active = Signal::derive(move || active_id.get() == section.id);
        let is_pressed = Signal::derive(move || is_link_pressed(pressed.get(), section.id));
        let marker_view = move || {
            is_active
                .get()
                .then(|| view! { <Marker travel=marker transition=transition /> })
        };
        let href = href_of(&base_id, section.id);
        view! {
            <li class="relative">
                {marker_view}
                <ContentsLink
                    section=section
                    href=href
                    is_active=is_active
                    is_pressed=is_pressed
                    on_jump=on_jump
                    class="ps-3"
                />
            </li>
        }
    });
    let rows = rows.collect_view();
    view! {
        <nav aria-label="On this page" class="flex flex-col gap-3">
            <p class="text-muted-foreground text-xs font-medium">"On this page"</p>
            <ol class="hairline-l border-border flex flex-col">{rows}</ol>
        </nav>
    }
}

/// The contents above the post on narrow screens: the section being read, opening to the list.
#[component]
pub fn OnThisPage(
    #[prop(into)] active_id: Signal<&'static str>,
    base_id: String,
    on_jump: Callback<&'static str>,
) -> impl IntoView {
    let is_open = RwSignal::new(false);
    let open = Signal::derive(move || is_open.get());
    let first_active_id = active_id.get_untracked();
    let has_active_changed = Memo::new(move |was_changed: Option<&bool>| {
        let was_changed = was_changed.copied().unwrap_or_default();
        let is_first_change = active_id.get() != first_active_id;
        was_changed || is_first_change
    });
    let jump_and_close = Callback::new(move |section_id: &'static str| {
        is_open.set(false);
        on_jump.run(section_id);
    });
    // Drawn again for each section, as React's `key`, so the entrance plays on each change.
    let active_title = move || {
        let entrance = title_entrance_of(has_active_changed.get());
        let class = cn(&[TITLE, entrance]);
        let title = section_title_of(active_id.get());
        view! { <span class=class>{title}</span> }
    };
    let chevron_class = Signal::derive(move || {
        let turn = turn_of(is_open.get());
        cn(&[CHEVRON, turn])
    });
    let trigger_class = cn(&[TRIGGER, FOCUS_RING]);
    let stored_base_id = StoredValue::new(base_id);
    let rows = move || {
        let base_id = stored_base_id.get_value();
        let rows = SECTIONS.iter().map(|section| {
            let is_active = Signal::derive(move || active_id.get() == section.id);
            let href = href_of(&base_id, section.id);
            view! {
                <li>
                    <ContentsLink
                        section=section
                        href=href
                        is_active=is_active
                        is_pressed=false
                        on_jump=jump_and_close
                    />
                </li>
            }
        });
        rows.collect_view()
    };
    view! {
        <Collapsible
            open=open
            on_open_change=move |value: bool| is_open.set(value)
            class="bg-background hairline-b border-border sticky top-0 z-10 -mx-4 px-4 @3xl:hidden"
        >
            <CollapsibleTrigger class=trigger_class>
                <span class="text-muted-foreground shrink-0 text-xs">"On this page"</span>
                {active_title}
                <ChevronDownIcon class=chevron_class />
            </CollapsibleTrigger>
            <CollapsibleContent class="bg-background hairline-b border-border absolute inset-x-0 top-full px-4">
                <ol class="flex flex-col pb-3">{rows}</ol>
            </CollapsibleContent>
        </Collapsible>
    }
}
