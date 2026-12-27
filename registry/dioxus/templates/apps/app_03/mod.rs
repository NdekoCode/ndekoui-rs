pub mod data;
pub mod dom;
pub mod insights;
pub mod meetings;
pub mod model;
pub mod recorder_bar;
pub mod share_dialog;
pub mod store;
pub mod transcript;

use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::effect::{on_cleanup, start_interval, start_timeout, use_cleanup_effect};
use ndekoui_dioxus::icons::{MenuIcon, ShareIcon};

use crate::components::hooks::use_is_narrow::use_is_narrow;
use crate::components::ui::alert_dialog::{
    AlertDialog, AlertDialogAction, AlertDialogCancel, AlertDialogContent, AlertDialogDescription,
    AlertDialogFooter, AlertDialogHeader, AlertDialogTitle,
};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::inline_sheet::{InlineSheet, InlineSheetSide};
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::segments::{Segment, Segments};

use self::dom::{focus_later, has_command, hold_typing};
use self::insights::Insights;
use self::meetings::Meetings;
use self::model::{Phase, Tab, first_recorder};
use self::recorder_bar::RecorderBar;
use self::share_dialog::ShareDialog;
use self::store::{Store, act};
use self::transcript::Transcript;

const SHEETS_BELOW_REM: f64 = 56.0;

const TICK_MS: u64 = 250;

const TICK_SECONDS: f64 = 0.25;

const WRITING_MS: u64 = 1800;

const ROOT: &str =
    "bg-background text-foreground @container h-dvh min-h-[40rem] w-full outline-none";

const PANEL: &str = "min-h-0 min-w-0 flex-col overflow-y-auto @4xl:flex";

fn shown_when(is_shown: bool) -> &'static str {
    if is_shown {
        return "flex flex-1";
    }
    "hidden"
}

fn inert_of(is_inert: bool) -> Option<bool> {
    is_inert.then_some(true)
}

fn tab_value_of(tab: Tab) -> &'static str {
    match tab {
        Tab::Transcript => "transcript",
        Tab::Notes => "notes",
    }
}

fn tab_from(value: &str) -> Tab {
    if value == "notes" {
        return Tab::Notes;
    }
    Tab::Transcript
}

fn press_shortcut(store: Store, key: &str) -> bool {
    match key {
        "r" => act(store, |recorder| recorder.toggle()),
        "b" => act(store, |recorder| recorder.mark()),
        "f" => act(store, |recorder| recorder.stop()),
        _ => return false,
    }
    true
}

#[component]
fn MeetingHeader(store: Store, on_open_list: EventHandler<()>) -> Element {
    let title = store.read().meeting().map(|meeting| meeting.title.clone());
    let title = title.unwrap_or_default();
    let tab = store.read().tab;
    let segments = vec![
        Segment::new("transcript", "Transcript"),
        Segment::new("notes", "Summary"),
    ];
    let change = move |value: String| {
        let tab = tab_from(&value);
        act(store, |recorder| recorder.tab = tab);
    };
    rsx! {
        header { class: "flex shrink-0 flex-col gap-2 px-3 pt-3 pb-2 @4xl:px-6",
            div { class: "flex items-center gap-1.5",
                Button {
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::Icon,
                    class: "@4xl:hidden",
                    aria_label: "Open the meetings",
                    "data-sheet-open": "meetings",
                    onclick: move |_| on_open_list.call(()),
                    MenuIcon {}
                }
                input {
                    r#type: "text",
                    aria_label: "Meeting title",
                    placeholder: "Untitled meeting",
                    class: "hover:bg-foreground/[0.04] focus:bg-foreground/[0.04] placeholder:text-muted-foreground -mx-2 min-w-0 flex-1 truncate rounded-md bg-transparent px-2 py-1 text-base font-semibold outline-none transition-colors duration-150",
                    value: "{title}",
                    oninput: move |event| act(store, |recorder| recorder.rename(event.value())),
                    onkeydown: move |event| hold_typing(&event),
                }
                Button {
                    variant: ButtonVariant::Outline,
                    size: ButtonSize::Sm,
                    class: "ms-2",
                    onclick: move |_| act(store, |recorder| recorder.is_sharing = true),
                    ShareIcon {}
                    "Share"
                }
            }
            Segments {
                label: "Meeting view",
                value: tab_value_of(tab),
                segments,
                on_value_change: change,
                class: "@4xl:hidden",
            }
        }
    }
}

#[component]
fn DiscardDialog(store: Store) -> Element {
    let is_open = store.read().is_discarding;
    rsx! {
        AlertDialog {
            open: is_open,
            on_open_change: move |is_open: bool| act(store, |recorder| recorder.is_discarding = is_open),
            AlertDialogContent {
                AlertDialogHeader {
                    AlertDialogTitle { "Discard this recording?" }
                    AlertDialogDescription { "The sound and the transcript are deleted. This cannot be undone." }
                }
                AlertDialogFooter {
                    AlertDialogCancel { "Keep recording" }
                    AlertDialogAction {
                        variant: ButtonVariant::Destructive,
                        onclick: move |_| act(store, |recorder| recorder.discard()),
                        "Discard it"
                    }
                }
            }
        }
    }
}

#[component]
pub fn App03() -> Element {
    let store: Store = use_signal(first_recorder);
    let narrow = use_is_narrow(SHEETS_BELOW_REM);
    let phase = use_memo(move || store.read().phase);
    let is_narrow = narrow.is_narrow();
    let is_list_shown = is_narrow && store.read().is_list_open;
    let tab = store.read().tab;
    let message = store.read().message.clone();

    use_cleanup_effect(move || match phase() {
        Phase::Recording => {
            let beat = move || act(store, |recorder| recorder.tick(TICK_SECONDS));
            let timer = start_interval(beat, TICK_MS);
            on_cleanup(move || timer.clear());
        }
        Phase::Writing => {
            let finish = move || act(store, |recorder| recorder.finish());
            let timer = start_timeout(finish, WRITING_MS);
            on_cleanup(move || timer.clear());
        }
        Phase::Idle | Phase::Paused => {}
    });

    let press = move |event: KeyboardEvent| {
        let recorder = store.peek();
        let is_asking = recorder.is_sharing || recorder.is_discarding;
        drop(recorder);
        let is_ignored = is_asking || has_command(&event);
        if is_ignored {
            return;
        }
        if press_shortcut(store, &event.key().to_string()) {
            event.prevent_default();
        }
    };
    let open_list = move |()| {
        act(store, |recorder| recorder.is_list_open = true);
        focus_later("[data-sheet-close=\"meetings\"]");
    };
    let close_list = move |()| {
        act(store, |recorder| recorder.is_list_open = false);
        focus_later("[data-sheet-open=\"meetings\"]");
    };

    rsx! {
        div {
            class: ROOT,
            tabindex: "-1",
            "data-ndekoui-narrow": narrow.mark(),
            onmounted: move |event| narrow.on_mounted(event),
            onkeydown: press,
            div { class: "relative flex h-full overflow-hidden",
                div { inert: inert_of(is_list_shown), class: "flex min-w-0 flex-1",
                    aside { aria_label: "Meetings", class: "bg-sidebar hidden w-64 shrink-0 p-3 @4xl:flex",
                        Meetings { store }
                    }
                    main { class: "relative flex min-w-0 flex-1 flex-col",
                        MeetingHeader { store, on_open_list: open_list }
                        div { class: "flex min-h-0 flex-1",
                            section {
                                aria_label: "Transcript",
                                class: cn(&[PANEL, "@4xl:flex-1", shown_when(tab == Tab::Transcript)]),
                                Transcript { store }
                            }
                            section {
                                aria_label: "Summary and actions",
                                class: cn(&[PANEL, "px-3 pt-2 @4xl:w-80 @4xl:flex-none", shown_when(tab == Tab::Notes)]),
                                Insights { store }
                            }
                        }
                        div { class: "pointer-events-none absolute inset-x-3 bottom-5 flex justify-center",
                            RecorderBar { store }
                        }
                    }
                }
                InlineSheet {
                    name: "meetings",
                    label: "Meetings",
                    close_label: "Close the meetings",
                    side: InlineSheetSide::Start,
                    is_open: is_list_shown,
                    class: "@4xl:hidden",
                    panel_class: "bg-sidebar gap-1 p-3",
                    on_close: close_list,
                    if is_narrow {
                        Meetings { store }
                    }
                }
                LiveRegion { message }
            }
            ShareDialog { store }
            DiscardDialog { store }
        }
    }
}
