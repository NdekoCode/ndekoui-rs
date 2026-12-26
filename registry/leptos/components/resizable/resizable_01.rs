use leptos::prelude::*;
use leptos::{ev, html};
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{ArchiveIcon, InboxIcon, MailOpenIcon, PanelLeftIcon, SendIcon};

use crate::components::hooks::use_is_narrow::use_is_narrow;
use crate::components::ui::avatar::Avatar;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::empty_state::EmptyState;
use crate::components::ui::resizable::{
    PanelRule, ResizableGroup, ResizableHandle, ResizablePanel, use_panels,
};

const FRAME: &str = "bg-card hairline-ring ring-border flex h-[26rem] w-full min-w-0 max-w-4xl flex-col overflow-hidden rounded-xl shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const ENTRY: &str = "focus-visible:bg-foreground/[0.06] flex h-8 w-full cursor-pointer items-center gap-2 rounded-md px-2 text-[13px] transition-colors duration-150 outline-none";

const LETTER: &str = "focus-visible:bg-foreground/[0.06] flex w-full cursor-pointer flex-col gap-0.5 rounded-lg px-2.5 py-2 text-left transition-colors duration-150 outline-none";

const ON: &str = "bg-foreground/[0.07]";

const OFF: &str = "hover:bg-foreground/[0.03]";

const PANELS: [PanelRule; 3] = [
    PanelRule::new(20.0).min(14.0).max(30.0).collapses_to(0.0),
    PanelRule::new(34.0).min(24.0).max(50.0),
    PanelRule::new(46.0).min(30.0),
];

const FOLDER_PANEL: usize = 0;

const ROOM_FOR_FOLDERS_REM: f64 = 32.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Folder {
    Inbox,
    Sent,
    Archive,
}

const FOLDERS: [(Folder, &str); 3] = [
    (Folder::Inbox, "Inbox"),
    (Folder::Sent, "Sent"),
    (Folder::Archive, "Archive"),
];

#[derive(Clone, Copy, Debug, PartialEq)]
struct Letter {
    id: u32,
    folder: Folder,
    from: &'static str,
    subject: &'static str,
    body: &'static str,
    time: &'static str,
}

const LETTERS: [Letter; 5] = [
    Letter {
        id: 1,
        folder: Folder::Inbox,
        from: "Amara Lindqvist",
        subject: "Greenhouse glass, second delivery",
        body: "The second crate arrived with all forty panes intact. I stacked them behind the shed, away from the path. We can start on the north wall as soon as the frame is painted.",
        time: "09:42",
    },
    Letter {
        id: 2,
        folder: Folder::Inbox,
        from: "Teo Marchetti",
        subject: "Seeds for the spring beds",
        body: "I put aside chard, borage and two kinds of beans. Tell me if you still want the climbing roses, the nursery keeps them until Friday.",
        time: "08:15",
    },
    Letter {
        id: 3,
        folder: Folder::Inbox,
        from: "Noor Haddad",
        subject: "Water meter reading",
        body: "The meter shows 418. Please send it to the town before the end of the month so that the estimate is corrected.",
        time: "Tue",
    },
    Letter {
        id: 4,
        folder: Folder::Sent,
        from: "You",
        subject: "Paint for the frame",
        body: "Dark green, matt, two litres. The old tin number is on the back of the invoice.",
        time: "Mon",
    },
    Letter {
        id: 5,
        folder: Folder::Archive,
        from: "Amara Lindqvist",
        subject: "Greenhouse glass, first delivery",
        body: "Two panes were cracked. The supplier replaces them with the second crate, free of charge.",
        time: "2 May",
    },
];

fn letters_in(letters: &[Letter], folder: Folder) -> Vec<Letter> {
    let kept = letters.iter().filter(|letter| letter.folder == folder);
    kept.copied().collect()
}

fn tone_of(is_on: bool) -> &'static str {
    if is_on {
        return ON;
    }
    OFF
}

fn toggle_label_of(is_collapsed: bool) -> &'static str {
    if is_collapsed {
        return "Show the folders";
    }
    "Hide the folders"
}

fn move_label_of(folder: Folder) -> &'static str {
    match folder {
        Folder::Archive => "Move to the inbox",
        _ => "Archive",
    }
}

fn next_folder_of(folder: Folder) -> Folder {
    match folder {
        Folder::Archive => Folder::Inbox,
        _ => Folder::Archive,
    }
}

fn moved(letters: &mut [Letter], id: u32) {
    let found = letters.iter_mut().find(|letter| letter.id == id);
    if let Some(letter) = found {
        letter.folder = next_folder_of(letter.folder);
    }
}

fn folder_icon_of(folder: Folder) -> AnyView {
    let class = "text-muted-foreground size-4 shrink-0";
    match folder {
        Folder::Inbox => view! { <InboxIcon class=class /> }.into_any(),
        Folder::Sent => view! { <SendIcon class=class /> }.into_any(),
        Folder::Archive => view! { <ArchiveIcon class=class /> }.into_any(),
    }
}

#[component]
pub fn Resizable01() -> impl IntoView {
    let layout = use_panels(&PANELS);
    let frame = NodeRef::<html::Div>::new();
    let is_narrow = use_is_narrow(frame, ROOM_FOR_FOLDERS_REM);
    Effect::new(move |_| {
        if is_narrow.get() {
            layout.fold(FOLDER_PANEL);
        }
    });
    let letters = RwSignal::new(LETTERS.to_vec());
    let folder = RwSignal::new(Folder::Inbox);
    let open_id = RwSignal::new(1_u32);
    let listed = Memo::new(move |_| letters.with(|letters| letters_in(letters, folder.get())));
    let opened = Memo::new(move |_| {
        let id = open_id.get();
        let listed = listed.get();
        listed.into_iter().find(|letter| letter.id == id)
    });
    let count_in = move |folder: Folder| letters.with(|letters| letters_in(letters, folder).len());
    let toggle_label = move || toggle_label_of(layout.is_collapsed(FOLDER_PANEL));
    let folders = FOLDERS.into_iter().map(move |(value, name)| {
        let is_on = move || folder.get() == value;
        view! {
            <button
                type="button"
                aria-current=move || is_on().then_some("true")
                class=move || cn(&[ENTRY, tone_of(is_on())])
                on:click=move |_| folder.set(value)
            >
                {folder_icon_of(value)}
                <span class="min-w-0 flex-1 truncate text-left">{name}</span>
                <span class="text-muted-foreground text-xs tabular-nums">
                    {move || count_in(value)}
                </span>
            </button>
        }
    });
    let row = move |letter: Letter| {
        let is_on = move || open_id.get() == letter.id;
        view! {
            <li>
                <button
                    type="button"
                    aria-pressed=move || is_on().to_string()
                    class=move || cn(&[LETTER, tone_of(is_on())])
                    on:click=move |_| open_id.set(letter.id)
                >
                    <span class="flex items-baseline gap-2">
                        <span class="min-w-0 flex-1 truncate text-[13px] font-medium">
                            {letter.from}
                        </span>
                        <span class="text-muted-foreground shrink-0 text-xs tabular-nums">
                            {letter.time}
                        </span>
                    </span>
                    <span class="text-muted-foreground truncate text-xs">{letter.subject}</span>
                </button>
            </li>
        }
    };
    let reader = move || {
        let Some(letter) = opened.get() else {
            return view! {
                <EmptyState
                    title="No letter open"
                    description="Pick one in the list to read it here."
                    icon=|| view! { <MailOpenIcon /> }
                />
            }
            .into_any();
        };
        view! {
            <article class="flex flex-col gap-4 p-4">
                <header class="flex flex-col items-start gap-2.5 sm:flex-row sm:items-center">
                    <Avatar seed=letter.from class="size-8 shrink-0" />
                    <div class="w-full min-w-0 flex-1">
                        <h3 class="text-sm font-medium text-balance">{letter.subject}</h3>
                        <p class="text-muted-foreground truncate text-xs">{letter.from}</p>
                    </div>
                </header>
                <p class="text-[13px] leading-relaxed text-pretty">{letter.body}</p>
                <Button
                    variant=ButtonVariant::Outline
                    class="w-fit"
                    on_click=move |_: ev::MouseEvent| {
                        letters.update(|letters| moved(letters, letter.id))
                    }
                >
                    {move_label_of(letter.folder)}
                </Button>
            </article>
        }
        .into_any()
    };
    view! {
        <div node_ref=frame class=FRAME>
            <div class="bg-foreground/[0.02] flex h-11 shrink-0 items-center gap-2 px-2">
                <Button
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::IconSm
                    attr:aria-label=toggle_label
                    on_click=move |_: ev::MouseEvent| layout.toggle(FOLDER_PANEL)
                >
                    <PanelLeftIcon />
                </Button>
                <p class="truncate text-[13px] font-medium">"Garden association mail"</p>
            </div>
            <ResizableGroup layout=layout class="flex-1">
                <ResizablePanel index=0>
                    <nav aria-label="Folders" class="flex min-w-28 flex-col gap-0.5 p-2">
                        {folders.collect_view()}
                    </nav>
                </ResizablePanel>
                <ResizableHandle index=0 label="Width of the folders" />
                <ResizablePanel index=1 class="overflow-y-auto">
                    <Show when=move || listed.with(Vec::is_empty)>
                        <p class="text-muted-foreground p-4 text-center text-xs">
                            "No letter in this folder."
                        </p>
                    </Show>
                    <ul class="flex flex-col gap-0.5 p-2">
                        <For each=move || listed.get() key=|letter| letter.id children=row />
                    </ul>
                </ResizablePanel>
                <ResizableHandle index=1 label="Width of the list" with_grip=true />
                <ResizablePanel index=2 class="overflow-y-auto">
                    {reader}
                </ResizablePanel>
            </ResizableGroup>
        </div>
    }
}
