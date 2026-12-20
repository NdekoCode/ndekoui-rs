//! The workspace of ndekoui's Magnified doc page, as
//! `app/docs/magnified-doc/magnified-doc-workspace.tsx` draws it.

use leptos::prelude::*;
use ndekoui_leptos::icons::{CalendarIcon, FileTextIcon, HeadphonesIcon, ImageIcon, InboxIcon};

use crate::components::core::magnified_doc::{
    MagnifiedDoc, MagnifiedDocDock, MagnifiedDocImage, MagnifiedDocItem, MagnifiedDocPanel,
    MagnifiedDocStage,
};
use crate::components::ui::avatar::Avatar;

struct Message {
    from: &'static str,
    subject: &'static str,
    time: &'static str,
}

const MESSAGES: [Message; 3] = [
    Message {
        from: "Ines Laurent",
        subject: "Cabin list for the coast trip",
        time: "09:12",
    },
    Message {
        from: "Tomas Reyes",
        subject: "Ferry times changed on Friday",
        time: "08:40",
    },
    Message {
        from: "Amara Diallo",
        subject: "Photos from the north ridge",
        time: "Mon",
    },
];

const AGENDA: [(&str, &str); 3] = [
    ("08:30", "Leave the harbour"),
    ("12:00", "Lunch at the ridge hut"),
    ("18:45", "Sunset at the dunes"),
];

const PANEL: &str = "flex h-full flex-col gap-4 p-6 pb-28";

const PANEL_TITLE: &str = "text-foreground text-sm font-medium";

const PACKING_NOTES: &str = "Two warm layers for the ridge, the evenings drop to 9 degrees. The last ferry leaves at 20:10, so dinner stays near the harbour. Bring the long lens for the dunes.";

fn message_view(message: &Message) -> impl IntoView + use<> {
    view! {
        <li class="flex items-center gap-3">
            <Avatar seed=message.from />
            <span class="flex min-w-0 flex-1 flex-col">
                <span class="text-foreground truncate text-[13px] font-medium">
                    {message.subject}
                </span>
                <span class="text-muted-foreground text-xs">{message.from}</span>
            </span>
            <span class="text-muted-foreground text-xs tabular-nums">{message.time}</span>
        </li>
    }
}

fn agenda_view((time, title): (&'static str, &'static str)) -> impl IntoView {
    view! {
        <li class="bg-foreground/[0.04] flex items-center gap-3 rounded-lg px-3 py-2">
            <span class="text-muted-foreground w-12 text-xs tabular-nums">{time}</span>
            <span class="text-foreground text-[13px]">{title}</span>
        </li>
    }
}

/// The track that plays.
#[component]
fn NowPlaying() -> impl IntoView {
    view! {
        <div class=PANEL>
            <span class=PANEL_TITLE>"Now playing"</span>
            <div class="flex items-center gap-3">
                <span class="keycap-3d grid size-12 place-items-center rounded-lg">
                    <HeadphonesIcon class="size-5" />
                </span>
                <span class="flex flex-col">
                    <span class="text-foreground text-[13px] font-medium">
                        "Coastline, side B"
                    </span>
                    <span class="text-muted-foreground text-xs tabular-nums">"Track 4 of 9"</span>
                </span>
            </div>
        </div>
    }
}

/// The dock of the workspace's apps.
#[component]
fn AppDock() -> impl IntoView {
    view! {
        <MagnifiedDocDock aria_label="Apps">
            <MagnifiedDocItem value="inbox" label="Inbox">
                <InboxIcon />
            </MagnifiedDocItem>
            <MagnifiedDocItem value="calendar" label="Calendar">
                <CalendarIcon />
            </MagnifiedDocItem>
            <MagnifiedDocItem value="notes" label="Notes">
                <FileTextIcon />
            </MagnifiedDocItem>
            <MagnifiedDocItem value="photos" label="Photos">
                <ImageIcon />
            </MagnifiedDocItem>
            <MagnifiedDocItem value="music" label="Music">
                <HeadphonesIcon />
            </MagnifiedDocItem>
        </MagnifiedDocDock>
    }
}

#[component]
pub fn MagnifiedDocWorkspace() -> impl IntoView {
    view! {
        <div class="w-full max-w-2xl px-4 py-8">
            <MagnifiedDoc default_value="inbox">
                <MagnifiedDocStage class="bg-card hairline-ring ring-border aspect-auto h-96 shadow-[0_1px_2px_rgb(0_0_0/0.04)]">
                    <MagnifiedDocPanel value="inbox">
                        <div class=PANEL>
                            <span class=PANEL_TITLE>"Inbox"</span>
                            <ul class="flex flex-col gap-3">
                                {MESSAGES.iter().map(message_view).collect_view()}
                            </ul>
                        </div>
                    </MagnifiedDocPanel>
                    <MagnifiedDocPanel value="calendar">
                        <div class=PANEL>
                            <span class=PANEL_TITLE>"Saturday, 14 June"</span>
                            <ul class="flex flex-col gap-2">
                                {AGENDA.into_iter().map(agenda_view).collect_view()}
                            </ul>
                        </div>
                    </MagnifiedDocPanel>
                    <MagnifiedDocPanel value="notes">
                        <div class=PANEL>
                            <span class=PANEL_TITLE>"Packing notes"</span>
                            <p class="text-muted-foreground max-w-prose text-[13px] leading-relaxed">
                                {PACKING_NOTES}
                            </p>
                        </div>
                    </MagnifiedDocPanel>
                    <MagnifiedDocImage
                        value="photos"
                        src="/images/scenes/scene-03.svg"
                        alt="The north ridge at midday"
                    />
                    <MagnifiedDocPanel value="music">
                        <NowPlaying />
                    </MagnifiedDocPanel>
                </MagnifiedDocStage>
                <AppDock />
            </MagnifiedDoc>
        </div>
    }
}
