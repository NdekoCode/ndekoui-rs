use leptos::prelude::*;
use ndekoui_leptos::icons::{CheckIcon, ChevronDownIcon, LinkIcon};
use ndekoui_leptos::motion::{PresenceRow, use_row_presence};
use ndekoui_leptos::{cn, use_id, use_prefers_reduced_motion};

use crate::components::core::word_roll::WordRoll;
use crate::components::lib::demonstration::pressed_quiet_of;
use crate::components::lib::motion_presets::row_presence_of;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::{Fold, Swap};
use crate::components::ui::chip::Chip;

use super::data::{Entry, kind_style_of};
use super::groups::day_label_of;
use super::hash::anchor_of;
use super::session::{entry_key_of, is_pressed_on};

const DETAIL_LABELS: [&str; 2] = ["Show details", "Hide details"];

const BULLET: &str = "bg-foreground/25 size-1 shrink-0 -translate-y-[0.2em] rounded-full";

const CHEVRON: &str = "transition-transform duration-200 ease-(--ease-out-strong)";

fn detail_label_of(is_open: bool) -> &'static str {
    if is_open {
        return "Hide details";
    }
    "Show details"
}

fn chevron_class_of(is_open: bool) -> &'static str {
    if is_open {
        return "rotate-180";
    }
    ""
}

fn detail_labels() -> Vec<String> {
    let labels = DETAIL_LABELS.iter().map(|label| label.to_string());
    labels.collect()
}

/// One entry of the log: its day, title, kind and summary, a button that copies its link, and
/// its changes folding open under Show details.
#[component]
pub fn EntryRow(
    entry: Entry,
    presence: PresenceRow,
    #[prop(into)] is_open: Signal<bool>,
    #[prop(into)] is_copied: Signal<bool>,
    pressed: Signal<Option<&'static str>>,
    on_toggle: Callback<&'static str>,
    on_copy: Callback<&'static str>,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let details_id = use_id();
    let motion = Signal::derive(move || row_presence_of(should_reduce_motion.get()));
    let presence = use_row_presence(presence, motion);
    let kind = kind_style_of(entry.kind);
    let anchor = anchor_of(entry.id);
    let entry_key = entry_key_of(entry.id);
    let day_label = day_label_of(entry.date);
    let copy_label = format!("Copy the link to {}", entry.title);
    let glyph_key = Signal::derive(move || is_copied.get().to_string());
    let copy_class = Signal::derive(move || {
        let is_pressed = is_pressed_on(pressed.get(), "copy-", entry.id);
        let pressed_look = pressed_quiet_of(is_pressed);
        cn(&["text-muted-foreground shrink-0", pressed_look])
    });
    let toggle_class = Signal::derive(move || {
        let is_pressed = is_pressed_on(pressed.get(), "toggle-", entry.id);
        let pressed_look = pressed_quiet_of(is_pressed);
        cn(&["text-primary-ink self-start", pressed_look])
    });
    let detail_label = Signal::derive(move || {
        let label = detail_label_of(is_open.get());
        label.to_string()
    });
    let chevron_class = Signal::derive(move || {
        let turn = chevron_class_of(is_open.get());
        cn(&[CHEVRON, turn])
    });
    let is_expanded = move || is_open.get().to_string();
    let changes = entry.changes.iter().map(|change| {
        view! {
            <li class="flex items-baseline gap-2.5">
                <span aria-hidden="true" class=BULLET></span>
                {*change}
            </li>
        }
    });
    let changes = changes.collect_view();
    view! {
        <li
            id=anchor
            data-anchor=entry_key
            style=move || presence.style()
            node_ref=presence.node()
            class="overflow-hidden"
        >
            <article class="grid gap-2 px-1.5 py-4 @2xl:grid-cols-[6rem_minmax(0,1fr)] @2xl:gap-6">
                <time
                    datetime=entry.date
                    class="text-muted-foreground text-[13px] tabular-nums @2xl:pt-1"
                >
                    {day_label}
                </time>
                <div class="flex min-w-0 flex-col gap-2">
                    <div class="flex items-start gap-2">
                        <h4 class="min-w-0 flex-1 text-base font-semibold text-balance">
                            {entry.title}
                        </h4>
                        <Button
                            r#type="button"
                            variant=ButtonVariant::Ghost
                            size=ButtonSize::IconSm
                            attr:aria-label=copy_label
                            on_click=move |_| on_copy.run(entry.id)
                            class=copy_class
                        >
                            <Swap swap_key=glyph_key>
                                <Show when=move || is_copied.get()>
                                    <CheckIcon />
                                </Show>
                                <Show when=move || !is_copied.get()>
                                    <LinkIcon />
                                </Show>
                            </Swap>
                        </Button>
                    </div>
                    <div>
                        <Chip color=kind.color>{kind.label}</Chip>
                    </div>
                    <p class="text-muted-foreground text-sm text-pretty">{entry.summary}</p>
                    <Fold open=is_open id=details_id.clone()>
                        <ul class="flex flex-col gap-1.5 pt-1 text-[13px]">{changes}</ul>
                    </Fold>
                    <Button
                        r#type="button"
                        variant=ButtonVariant::Ghost
                        size=ButtonSize::Sm
                        attr:aria-expanded=is_expanded
                        attr:aria-controls=details_id
                        on_click=move |_| on_toggle.run(entry.id)
                        class=toggle_class
                    >
                        <WordRoll text=detail_label labels=detail_labels() />
                        <ChevronDownIcon class=chevron_class />
                    </Button>
                </div>
            </article>
        </li>
    }
}
