use leptos::ev::MouseEvent;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{BellIcon, CheckIcon};
use ndekoui_leptos::motion::{CubicBezier, PresenceMotion, Target, Transition, use_presence};
use ndekoui_leptos::use_prefers_reduced_motion;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::popover::{
    Align, OpenChangeReason, Popover, PopoverContent, PopoverTitle, PopoverTrigger,
};

use super::data::InboxItem;
use super::inbox_list::{InboxList, unread_label_of};

const DOT_TRANSITION: Transition = Transition::tween(0.18, CubicBezier::new(0.23, 1.0, 0.32, 1.0));

fn dot_scale_of(should_reduce_motion: bool) -> f64 {
    if should_reduce_motion {
        return 1.0;
    }
    0.4
}

fn dot_motion_of(should_reduce_motion: bool) -> PresenceMotion {
    let scale = dot_scale_of(should_reduce_motion);
    let hidden = Target {
        opacity: Some(0.0),
        scale: Some(scale),
        ..Target::NONE
    };
    let shown = Target {
        opacity: Some(1.0),
        scale: Some(1.0),
        ..Target::NONE
    };
    PresenceMotion {
        initial: hidden,
        animate: shown,
        exit: hidden,
        transition: DOT_TRANSITION,
        delay: 0.0,
        exit_transition: DOT_TRANSITION,
        exit_delay: 0.0,
    }
}

fn bell_label_of(unread_count: usize) -> String {
    if unread_count == 0 {
        return "Inbox, nothing unread".to_string();
    }
    if unread_count == 1 {
        return "Inbox, 1 unread".to_string();
    }
    format!("Inbox, {unread_count} unread")
}

fn unread_count_of(items: &[InboxItem]) -> usize {
    let unread = items.iter().filter(|item| item.is_unread);
    unread.count()
}

/// The bell of the top bar: its dot tells something is unread, and it opens
/// the inbox. Opening a notification closes it.
#[component]
pub fn InboxPopover(
    #[prop(into)] items: Signal<Vec<InboxItem>>,
    on_mark_all_read: Callback<()>,
    on_open: Callback<&'static str>,
    on_toggle_read: Callback<&'static str>,
    on_archive: Callback<&'static str>,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let is_open = RwSignal::new(false);
    let unread_count = Signal::derive(move || items.with(|all| unread_count_of(all)));
    let has_unread = Signal::derive(move || unread_count.get() > 0);
    let has_none_unread = Signal::derive(move || !has_unread.get());
    let dot_motion = Signal::derive(move || dot_motion_of(should_reduce_motion.get()));
    let dot = use_presence(has_unread, dot_motion);
    let bell_label = move || bell_label_of(unread_count.get());
    let unread_label = move || unread_label_of(unread_count.get());
    let change_open = Callback::new(move |(next_open, _reason): (bool, OpenChangeReason)| {
        is_open.set(next_open);
    });
    let open_item = Callback::new(move |item_id: &'static str| {
        is_open.set(false);
        on_open.run(item_id);
    });
    let read_all = move |_: MouseEvent| on_mark_all_read.run(());
    let trigger_variants = button_variants(ButtonVariant::Ghost, ButtonSize::IconSm);
    let trigger_class = cn(&[&trigger_variants, "text-muted-foreground"]);
    view! {
        <Popover open=is_open on_open_change=change_open>
            <PopoverTrigger class=trigger_class attr:aria-label=bell_label>
                <BellIcon />
                <Show when=move || dot.is_mounted()>
                    <span
                        aria-hidden="true"
                        class="bg-primary ring-background absolute top-1 right-1 size-2 rounded-full ring-2"
                        style=move || dot.style()
                        node_ref=dot.node()
                    ></span>
                </Show>
            </PopoverTrigger>
            <PopoverContent align=Align::End class="w-[26rem] max-w-[calc(100vw-1rem)] p-0">
                <div class="flex h-11 items-center justify-between gap-2 ps-4 pe-2">
                    <div class="flex items-baseline gap-2">
                        <PopoverTitle class="text-[13px] leading-none font-semibold">
                            "Inbox"
                        </PopoverTitle>
                        <span class="text-muted-foreground text-xs tabular-nums">
                            {unread_label}
                        </span>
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
                <InboxList
                    items=items
                    list_class="max-h-[24rem] overflow-y-auto"
                    on_open=open_item
                    on_toggle_read=on_toggle_read
                    on_archive=on_archive
                />
            </PopoverContent>
        </Popover>
    }
}
