use leptos::ev::MouseEvent;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{BellIcon, CheckIcon};
use ndekoui_leptos::motion::{PresenceMotion, Target, Transition, use_presence};
use ndekoui_leptos::use_prefers_reduced_motion;

use crate::components::lib::agent_run::series_color_of;
use crate::components::lib::motion_presets::EASE_OUT_STRONG;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::mesh_tile::{MeshTile, MeshTileSize};
use crate::components::ui::popover::{
    Align, Popover, PopoverContent, PopoverTitle, PopoverTrigger,
};

use super::data::agent_of;
use super::session::NotificationEntry;

const DOT_TRANSITION: Transition = Transition::tween(0.18, EASE_OUT_STRONG);

const DOT: &str = "bg-primary ring-background absolute end-1 top-1 size-2 rounded-full ring-2";

fn dot_scale_of(should_reduce_motion: bool) -> f64 {
    if should_reduce_motion {
        return 1.0;
    }
    0.4
}

/// The dot pops in from a smaller size, or only fades with reduced motion.
fn dot_motion_of(should_reduce_motion: bool) -> PresenceMotion {
    let scale = dot_scale_of(should_reduce_motion);
    let hidden = Target {
        opacity: Some(0.0),
        scale: Some(scale),
        ..Target::NONE
    };
    PresenceMotion {
        initial: hidden,
        animate: Target {
            opacity: Some(1.0),
            scale: Some(1.0),
            ..Target::NONE
        },
        exit: hidden,
        transition: DOT_TRANSITION,
        delay: 0.0,
        exit_transition: DOT_TRANSITION,
        exit_delay: 0.0,
    }
}

fn bell_label_of(unread_count: usize) -> String {
    if unread_count == 0 {
        return "Notifications, nothing unread".to_string();
    }
    format!("Notifications, {unread_count} unread")
}

fn unread_line_of(unread_count: usize) -> String {
    if unread_count == 0 {
        return "All read".to_string();
    }
    format!("{unread_count} unread")
}

fn unread_count_of(notifications: &[NotificationEntry]) -> usize {
    let unread = notifications.iter().filter(|note| note.is_unread);
    unread.count()
}

/// A row keeps its place by its id, and draws again once it is read.
fn row_key_of(note: &NotificationEntry) -> (String, bool) {
    (note.id.clone(), note.is_unread)
}

/// One notification: the agent it is about, what happened and when, and a
/// dot while it is unread.
#[component]
fn NotificationRow(note: NotificationEntry) -> impl IntoView {
    let agent = agent_of(note.agent_id);
    let color = series_color_of(agent.series);
    let unread_mark = note.is_unread.then(|| {
        view! {
            <span aria-hidden="true" class="bg-primary mt-2 size-1.5 shrink-0 rounded-full"></span>
            <span class="sr-only">"Unread"</span>
        }
    });
    view! {
        <li class="flex items-start gap-2.5 rounded-lg px-2 py-2">
            <MeshTile seed=agent.name color=color size=MeshTileSize::Lg />
            <div class="flex min-w-0 flex-1 flex-col">
                <p class="text-[13px] leading-5 text-pretty">{note.text}</p>
                <p class="text-muted-foreground text-xs">{note.age}</p>
            </div>
            {unread_mark}
        </li>
    }
}

/// The bell of the top bar: a dot while something is unread, and the list
/// of what the agents did and asked, newest first.
#[component]
pub fn NotificationMenu(
    #[prop(into)] notifications: Signal<Vec<NotificationEntry>>,
    on_read_all: Callback<()>,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let dot_motion = Signal::derive(move || dot_motion_of(should_reduce_motion.get()));
    let unread_count = Signal::derive(move || notifications.with(|notes| unread_count_of(notes)));
    let has_unread = Signal::derive(move || unread_count.get() > 0);
    let has_none_unread = Signal::derive(move || !has_unread.get());
    let dot = use_presence(has_unread, dot_motion);
    let bell_label = move || bell_label_of(unread_count.get());
    let unread_line = move || unread_line_of(unread_count.get());
    let trigger_variant = button_variants(ButtonVariant::Ghost, ButtonSize::IconSm);
    let trigger_class = cn(&[&trigger_variant, "text-muted-foreground"]);
    let read_all = move |_: MouseEvent| on_read_all.run(());
    view! {
        <Popover>
            <PopoverTrigger class=trigger_class attr:aria-label=bell_label>
                <BellIcon />
                <Show when=move || dot.is_mounted()>
                    <span
                        aria-hidden="true"
                        class=DOT
                        style=move || dot.style()
                        node_ref=dot.node()
                    ></span>
                </Show>
            </PopoverTrigger>
            <PopoverContent align=Align::End class="w-[24rem] max-w-[calc(100vw-1rem)] p-0">
                <div class="flex h-11 items-center justify-between gap-2 ps-4 pe-2">
                    <div class="flex items-baseline gap-2">
                        <PopoverTitle class="text-[13px] leading-none font-semibold">
                            "Notifications"
                        </PopoverTitle>
                        <span class="text-muted-foreground text-xs tabular-nums">{unread_line}</span>
                    </div>
                    <Button
                        variant=ButtonVariant::Ghost
                        size=ButtonSize::Sm
                        disabled=has_none_unread
                        on_click=read_all
                        class="text-muted-foreground"
                    >
                        <CheckIcon />
                        "Mark all as read"
                    </Button>
                </div>
                <ul aria-label="Notifications" class="max-h-[22rem] overflow-y-auto px-1.5 pb-1.5">
                    <For each=move || notifications.get() key=row_key_of let:note>
                        <NotificationRow note=note />
                    </For>
                </ul>
            </PopoverContent>
        </Popover>
    }
}
