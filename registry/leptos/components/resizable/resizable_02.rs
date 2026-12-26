use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::effect::start_timeout;
use ndekoui_leptos::icons::{FileTextIcon, PlayIcon, TerminalIcon};

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::resizable::{
    Orientation, PanelRule, ResizableGroup, ResizableHandle, ResizablePanel, use_panels,
};

const FRAME: &str = "bg-card hairline-ring ring-border h-[28rem] w-full min-w-0 max-w-4xl overflow-hidden rounded-xl shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const FILE: &str = "focus-visible:bg-foreground/[0.06] flex h-7 w-full cursor-pointer items-center gap-2 rounded-md px-2 text-left text-[13px] transition-colors duration-150 outline-none";

const STRIP: &str = "bg-foreground/[0.02] flex h-9 shrink-0 items-center gap-2 px-3 text-xs";

const LINE_MS: u64 = 420;

const ACROSS: [PanelRule; 2] = [
    PanelRule::new(26.0).min(18.0).max(40.0),
    PanelRule::new(74.0).min(50.0),
];

const DOWN: [PanelRule; 2] = [
    PanelRule::new(64.0).min(30.0),
    PanelRule::new(36.0).min(20.0).max(70.0).collapses_to(9.0),
];

const OUTPUT_PANEL: usize = 1;

#[derive(Clone, Copy, Debug, PartialEq)]
struct Source {
    name: &'static str,
    lines: &'static [&'static str],
}

const SOURCES: [Source; 3] = [
    Source {
        name: "tides.rs",
        lines: &[
            "pub struct Tide {",
            "    pub hour: u8,",
            "    pub height: f32,",
            "}",
            "",
            "pub fn highest(tides: &[Tide]) -> Option<&Tide> {",
            "    let heights = |a: &&Tide, b: &&Tide| {",
            "        a.height.total_cmp(&b.height)",
            "    };",
            "    tides.iter().max_by(heights)",
            "}",
        ],
    },
    Source {
        name: "harbour.rs",
        lines: &[
            "use crate::tides::{highest, Tide};",
            "",
            "pub fn can_leave(tides: &[Tide], draught: f32) -> bool {",
            "    let Some(top) = highest(tides) else {",
            "        return false;",
            "    };",
            "    top.height > draught + 0.5",
            "}",
        ],
    },
    Source {
        name: "harbour_test.rs",
        lines: &[
            "#[test]",
            "fn stays_in_at_low_water() {",
            "    let tides = [Tide { hour: 6, height: 1.1 }];",
            "    assert!(!can_leave(&tides, 1.4));",
            "}",
        ],
    },
];

const OUTPUT: [&str; 5] = [
    "Checking harbour",
    "running 3 tests",
    "test leaves_at_high_water ... ok",
    "test stays_in_at_low_water ... ok",
    "test no_tide_means_no_sailing ... ok",
];

fn tone_of(is_on: bool) -> &'static str {
    if is_on {
        return "bg-foreground/[0.07]";
    }
    "hover:bg-foreground/[0.03] text-muted-foreground"
}

fn state_of(shown: usize) -> &'static str {
    match shown {
        0 => "Not run yet",
        count if count < OUTPUT.len() => "Running",
        _ => "3 tests passed",
    }
}

fn toggle_label_of(is_collapsed: bool) -> &'static str {
    if is_collapsed {
        return "Open the output";
    }
    "Fold the output"
}

#[component]
pub fn Resizable02() -> impl IntoView {
    let across = use_panels(&ACROSS);
    let down = use_panels(&DOWN);
    let file = RwSignal::new(0_usize);
    let shown = RwSignal::new(0_usize);
    let is_running = Signal::derive(move || {
        let count = shown.get();
        count > 0 && count < OUTPUT.len()
    });
    Effect::new(move |_| {
        let count = shown.get();
        let is_running = count > 0 && count < OUTPUT.len();
        if !is_running {
            return;
        }
        let timer = start_timeout(move || shown.set(count + 1), LINE_MS);
        on_cleanup(move || timer.clear());
    });
    let run = move |_: ev::MouseEvent| {
        if down.is_collapsed(OUTPUT_PANEL) {
            down.toggle(OUTPUT_PANEL);
        }
        shown.set(1);
    };
    let source = move || SOURCES[file.get()];
    let toggle_label = move || toggle_label_of(down.is_collapsed(OUTPUT_PANEL));
    let files = SOURCES.into_iter().enumerate().map(move |(index, listed)| {
        let is_on = move || file.get() == index;
        view! {
            <button
                type="button"
                aria-current=move || is_on().then_some("true")
                class=move || cn(&[FILE, tone_of(is_on())])
                on:click=move |_| file.set(index)
            >
                <FileTextIcon class="size-3.5 shrink-0" />
                <span class="min-w-0 truncate">{listed.name}</span>
            </button>
        }
    });
    let code = move || {
        let lines = source().lines.iter().enumerate().map(|(index, line)| {
            view! {
                <li class="flex pe-4">
                    <span
                        aria-hidden="true"
                        class="text-muted-foreground/70 w-10 shrink-0 pe-3 text-right tabular-nums select-none"
                    >
                        {index + 1}
                    </span>
                    <code class="whitespace-pre">{*line}</code>
                </li>
            }
        });
        lines.collect_view()
    };
    let output = move || {
        OUTPUT
            .into_iter()
            .take(shown.get())
            .collect::<Vec<&'static str>>()
    };
    let output_row = |line: &'static str| {
        view! { <li class="transition-opacity duration-150 starting:opacity-0">{line}</li> }
    };
    view! {
        <div class=FRAME>
            <ResizableGroup layout=across>
                <ResizablePanel index=0 class="overflow-y-auto">
                    <nav aria-label="Files" class="flex flex-col gap-0.5 p-2">
                        {files.collect_view()}
                    </nav>
                </ResizablePanel>
                <ResizableHandle index=0 label="Width of the files" />
                <ResizablePanel index=1>
                    <ResizableGroup layout=down orientation=Orientation::Vertical>
                        <ResizablePanel index=0 class="flex flex-col">
                            <div class=STRIP>
                                <p class="min-w-0 flex-1 truncate font-medium">
                                    {move || source().name}
                                </p>
                                <Button size=ButtonSize::Sm disabled=is_running on_click=run>
                                    <PlayIcon />
                                    "Run the tests"
                                </Button>
                            </div>
                            <div
                                tabindex="0"
                                role="region"
                                aria-label=move || source().name
                                class="min-h-0 flex-1 overflow-auto py-2 outline-none"
                            >
                                <ol class="w-max min-w-full font-mono text-xs leading-5">{code}</ol>
                            </div>
                        </ResizablePanel>
                        <ResizableHandle index=0 label="Height of the output" with_grip=true />
                        <ResizablePanel index=1 class="flex flex-col">
                            <div class=STRIP>
                                <TerminalIcon class="text-muted-foreground size-3.5" />
                                <p aria-live="polite" class="min-w-0 flex-1 truncate">
                                    {move || state_of(shown.get())}
                                </p>
                                <Button
                                    variant=ButtonVariant::Ghost
                                    size=ButtonSize::Sm
                                    on_click=move |_: ev::MouseEvent| down.toggle(OUTPUT_PANEL)
                                >
                                    {toggle_label}
                                </Button>
                            </div>
                            <ul class="min-h-0 flex-1 overflow-auto px-3 py-2 font-mono text-xs leading-5">
                                <For each=output key=|line| *line children=output_row />
                            </ul>
                        </ResizablePanel>
                    </ResizableGroup>
                </ResizablePanel>
            </ResizableGroup>
        </div>
    }
}
