pub mod data;
pub mod dom;
pub mod insights;
pub mod meetings;
pub mod model;
pub mod recorder_bar;
pub mod share_dialog;
pub mod store;
pub mod transcript;

use leptos::ev;
use leptos::html::Div;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::effect::{start_interval, start_timeout};
use ndekoui_leptos::icons::{MenuIcon, ShareIcon};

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
fn MeetingHeader(
    store: Store,
    tab: Memo<Tab>,
    #[prop(into)] on_open_list: Callback<()>,
) -> impl IntoView {
    let title = move || {
        let title = store.with(|recorder| recorder.meeting().map(|meeting| meeting.title.clone()));
        title.unwrap_or_default()
    };
    let segments = vec![
        Segment::new("transcript", "Transcript"),
        Segment::new("notes", "Summary"),
    ];
    let value = Signal::derive(move || tab_value_of(tab.get()).to_string());
    let change = move |value: String| {
        let tab = tab_from(&value);
        act(store, |recorder| recorder.tab = tab);
    };
    let rename = move |event: ev::Event| {
        let title = event_target_value(&event);
        act(store, |recorder| recorder.rename(title));
    };
    view! {
        <header class="flex shrink-0 flex-col gap-2 px-3 pt-3 pb-2 @4xl:px-6">
            <div class="flex items-center gap-1.5">
                <Button
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::Icon
                    class="@4xl:hidden"
                    attr:aria-label="Open the meetings"
                    attr:data-sheet-open="meetings"
                    on_click=move |_: ev::MouseEvent| on_open_list.run(())
                >
                    <MenuIcon />
                </Button>
                <input
                    type="text"
                    aria-label="Meeting title"
                    placeholder="Untitled meeting"
                    class="hover:bg-foreground/[0.04] focus:bg-foreground/[0.04] placeholder:text-muted-foreground -mx-2 min-w-0 flex-1 truncate rounded-md bg-transparent px-2 py-1 text-base font-semibold outline-none transition-colors duration-150"
                    prop:value=title
                    on:input=rename
                    on:keydown=move |event| hold_typing(&event)
                />
                <Button
                    variant=ButtonVariant::Outline
                    size=ButtonSize::Sm
                    class="ms-2"
                    on_click=move |_: ev::MouseEvent| {
                        act(store, |recorder| recorder.is_sharing = true);
                    }
                >
                    <ShareIcon />
                    "Share"
                </Button>
            </div>
            <Segments
                label="Meeting view"
                value=value
                segments=segments
                on_value_change=change
                class="@4xl:hidden"
            />
        </header>
    }
}

#[component]
fn DiscardDialog(store: Store) -> impl IntoView {
    let is_open = Memo::new(move |_| store.with(|recorder| recorder.is_discarding));
    let change = move |is_open: bool| act(store, |recorder| recorder.is_discarding = is_open);
    let discard = move |_: ev::MouseEvent| act(store, |recorder| recorder.discard());
    view! {
        <AlertDialog open=is_open on_open_change=change>
            <AlertDialogContent>
                <AlertDialogHeader>
                    <AlertDialogTitle>"Discard this recording?"</AlertDialogTitle>
                    <AlertDialogDescription>
                        "The sound and the transcript are deleted. This cannot be undone."
                    </AlertDialogDescription>
                </AlertDialogHeader>
                <AlertDialogFooter>
                    <AlertDialogCancel>"Keep recording"</AlertDialogCancel>
                    <AlertDialogAction variant=ButtonVariant::Destructive on_click=discard>
                        "Discard it"
                    </AlertDialogAction>
                </AlertDialogFooter>
            </AlertDialogContent>
        </AlertDialog>
    }
}

#[component]
pub fn App03() -> impl IntoView {
    let store: Store = RwSignal::new(first_recorder());
    let node_ref = NodeRef::<Div>::new();
    let is_narrow = use_is_narrow(node_ref, SHEETS_BELOW_REM);
    let phase = Memo::new(move |_| store.with(|recorder| recorder.phase));
    let is_list_open = Memo::new(move |_| store.with(|recorder| recorder.is_list_open));
    let is_list_shown = Signal::derive(move || is_narrow.get() && is_list_open.get());
    let tab = Memo::new(move |_| store.with(|recorder| recorder.tab));
    let message = Signal::derive(move || store.with(|recorder| recorder.message.clone()));

    Effect::new(move |_| match phase.get() {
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

    let press = move |event: ev::KeyboardEvent| {
        let is_asking =
            store.with_untracked(|recorder| recorder.is_sharing || recorder.is_discarding);
        let is_ignored = is_asking || has_command(&event);
        if is_ignored {
            return;
        }
        if press_shortcut(store, &event.key()) {
            event.prevent_default();
        }
    };
    let open_list = move |()| {
        act(store, |recorder| recorder.is_list_open = true);
        focus_later("[data-sheet-close=\"meetings\"]");
    };
    let close_list = Callback::new(move |()| {
        act(store, |recorder| recorder.is_list_open = false);
        focus_later("[data-sheet-open=\"meetings\"]");
    });
    let transcript_class = move || {
        let is_shown = tab.get() == Tab::Transcript;
        cn(&[PANEL, "@4xl:flex-1", shown_when(is_shown)])
    };
    let notes_class = move || {
        let is_shown = tab.get() == Tab::Notes;
        cn(&[
            PANEL,
            "px-3 pt-2 @4xl:w-80 @4xl:flex-none",
            shown_when(is_shown),
        ])
    };

    view! {
        <div node_ref=node_ref class=ROOT tabindex="-1" on:keydown=press>
            <div class="relative flex h-full overflow-hidden">
                <div inert=move || is_list_shown.get() class="flex min-w-0 flex-1">
                    <aside
                        aria-label="Meetings"
                        class="bg-sidebar hidden w-64 shrink-0 p-3 @4xl:flex"
                    >
                        <Meetings store=store />
                    </aside>
                    <main class="relative flex min-w-0 flex-1 flex-col">
                        <MeetingHeader store=store tab=tab on_open_list=open_list />
                        <div class="flex min-h-0 flex-1">
                            <section aria-label="Transcript" class=transcript_class>
                                <Transcript store=store />
                            </section>
                            <section aria-label="Summary and actions" class=notes_class>
                                <Insights store=store />
                            </section>
                        </div>
                        <div class="pointer-events-none absolute inset-x-3 bottom-5 flex justify-center">
                            <RecorderBar store=store />
                        </div>
                    </main>
                </div>
                <InlineSheet
                    name="meetings"
                    label="Meetings"
                    close_label="Close the meetings"
                    side=InlineSheetSide::Start
                    is_open=is_list_shown
                    class="@4xl:hidden"
                    panel_class="bg-sidebar gap-1 p-3"
                    on_close=close_list
                >
                    <Show when=move || is_narrow.get()>
                        <Meetings store=store />
                    </Show>
                </InlineSheet>
                <LiveRegion message=message />
            </div>
            <ShareDialog store=store />
            <DiscardDialog store=store />
        </div>
    }
}
