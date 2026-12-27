use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{BellIcon, MailIcon, SmartphoneIcon};

use crate::components::ui::checkbox::Checkbox;

use super::model::{CHANNELS, Channel, EVENTS, GROUPS, Matrix, Reach, rows_in};

const COLUMNS: &str = "grid grid-cols-[minmax(0,1fr)_repeat(3,3rem)] items-center gap-x-1 @xl:grid-cols-[minmax(0,1fr)_repeat(3,6rem)]";

fn channel_icon_of(channel: Channel) -> AnyView {
    match channel {
        Channel::App => view! { <BellIcon /> }.into_any(),
        Channel::Email => view! { <MailIcon /> }.into_any(),
        Channel::Phone => view! { <SmartphoneIcon /> }.into_any(),
    }
}

#[component]
fn ChannelHead(channel: Channel, matrix: RwSignal<Matrix>) -> impl IntoView {
    let reach = Memo::new(move |_| matrix.with(|matrix| matrix.column(channel)));
    let is_full = Signal::derive(move || reach.get() == Reach::All);
    let is_partial = Signal::derive(move || reach.get() == Reach::Some);
    let is_paused = Signal::derive(move || matrix.with(|matrix| matrix.is_paused));
    view! {
        <div class="flex flex-col items-center gap-1.5 text-center">
            <span aria-hidden="true" class="text-muted-foreground [&_svg]:size-4">
                {channel_icon_of(channel)}
            </span>
            <span class="text-xs font-medium @xl:hidden">{channel.short()}</span>
            <span class="hidden text-xs font-medium @xl:block">{channel.label()}</span>
            <Checkbox
                checked=is_full
                indeterminate=is_partial
                disabled=is_paused
                attr:aria-label=format!("All events: {}", channel.label())
                on_checked_change=move |_: bool| {
                    matrix.update(|matrix| matrix.toggle_column(channel));
                }
            />
        </div>
    }
}

#[component]
fn Cell(row: usize, channel: Channel, matrix: RwSignal<Matrix>) -> impl IntoView {
    let is_on = Signal::derive(move || matrix.with(|matrix| matrix.is_on(row, channel)));
    let is_disabled =
        Signal::derive(move || !matrix.with(|matrix| matrix.can_change(row, channel)));
    view! {
        <span class="flex justify-center">
            <Checkbox
                checked=is_on
                disabled=is_disabled
                attr:aria-label=format!("{}: {}", EVENTS[row].label, channel.label())
                on_checked_change=move |_: bool| {
                    matrix.update(|matrix| matrix.toggle(row, channel));
                }
            />
        </span>
    }
}

#[component]
fn EventRow(row: usize, matrix: RwSignal<Matrix>) -> impl IntoView {
    let event = &EVENTS[row];
    let cells = CHANNELS
        .into_iter()
        .map(|channel| view! { <Cell row=row channel=channel matrix=matrix /> })
        .collect_view();
    let classes = cn(&[
        COLUMNS,
        "hover:bg-foreground/[0.02] -mx-2 rounded-lg px-2 py-2.5 transition-colors duration-150",
    ]);
    view! {
        <li class=classes>
            <div class="min-w-0 pr-2">
                <p class="text-[13px] font-medium">{event.label}</p>
                <p class="text-muted-foreground text-xs">{event.hint}</p>
            </div>
            {cells}
        </li>
    }
}

#[component]
pub fn MatrixGrid(matrix: RwSignal<Matrix>) -> impl IntoView {
    let heads = CHANNELS
        .into_iter()
        .map(|channel| view! { <ChannelHead channel=channel matrix=matrix /> })
        .collect_view();
    let groups = GROUPS
        .into_iter()
        .map(|group| {
            let rows = rows_in(group)
                .into_iter()
                .map(|row| view! { <EventRow row=row matrix=matrix /> })
                .collect_view();
            view! {
                <section aria-label=group class="flex flex-col">
                    <h2 class="text-muted-foreground pb-1 text-xs font-medium">{group}</h2>
                    <ul>{rows}</ul>
                </section>
            }
        })
        .collect_view();
    view! {
        <div class="flex flex-col gap-5">
            <div class=COLUMNS>
                <p class="text-muted-foreground self-end text-xs">"Tell me when"</p>
                {heads}
            </div>
            {groups}
        </div>
    }
}
