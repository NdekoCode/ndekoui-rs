use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::effect::start_interval;
use ndekoui_leptos::icons::{
    HourglassIcon, Icon, IconProps, PhoneIcon, PhoneOffIcon, RotateCcwIcon, UploadCloudIcon,
};

use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::avatar::Avatar;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

const TICK_MS: u64 = 1000;

const FILES: usize = 24;

const FAILS_AT: usize = 15;

const FOCUS_SECONDS: usize = 25 * 60;

const PILL: &str = "group/pill hover:bg-foreground/5 focus-visible:ring-ring/40 aria-expanded:bg-foreground/[0.07] flex h-9 cursor-pointer items-center gap-2 rounded-full px-3 text-[13px] outline-none transition-colors duration-150 focus-visible:ring-[3px] [&_svg]:size-4";

const DOCK: &str = "surface-raised w-fit max-w-full overflow-hidden rounded-[26px]";

const PANEL: &str = "flex w-80 max-w-full flex-col gap-3 px-4 pt-4 pb-2 transition-opacity duration-200 starting:opacity-0";

const TRACK: &str = "bg-foreground/[0.07] block h-1.5 w-full overflow-hidden rounded-full";

const FILL: &str = "bg-primary block h-full origin-left rounded-full transition-transform duration-500 ease-linear motion-reduce:transition-none data-failed:bg-destructive";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Activity {
    Upload,
    Focus,
    Call,
}

#[derive(Clone, Debug, PartialEq)]
struct Desk {
    open: Option<Activity>,
    sent: usize,
    has_failed: bool,
    was_retried: bool,
    focus_left: usize,
    is_focus_paused: bool,
    call_seconds: Option<usize>,
    is_muted: bool,
}

impl Desk {
    fn new() -> Self {
        Self {
            open: Some(Activity::Upload),
            sent: 9,
            has_failed: false,
            was_retried: false,
            focus_left: FOCUS_SECONDS - 312,
            is_focus_paused: false,
            call_seconds: Some(147),
            is_muted: false,
        }
    }

    fn tick(&mut self) {
        self.tick_upload();
        if !self.is_focus_paused {
            self.focus_left = self.focus_left.saturating_sub(1);
        }
        if let Some(seconds) = self.call_seconds.as_mut() {
            *seconds += 1;
        }
    }

    fn tick_upload(&mut self) {
        let is_stopped = self.has_failed || self.sent == FILES;
        if is_stopped {
            return;
        }
        let drops_now = self.sent == FAILS_AT && !self.was_retried;
        if drops_now {
            self.has_failed = true;
            return;
        }
        self.sent += 1;
    }

    fn retry(&mut self) {
        self.has_failed = false;
        self.was_retried = true;
    }

    fn send_again(&mut self) {
        self.sent = 0;
        self.retry();
    }

    fn toggle(&mut self, activity: Activity) {
        if self.open == Some(activity) {
            self.open = None;
            return;
        }
        self.open = Some(activity);
    }

    fn hang_up(&mut self) {
        self.call_seconds = None;
        self.is_muted = false;
    }

    fn upload_text(&self) -> String {
        if self.has_failed {
            return "Upload stopped".to_string();
        }
        if self.sent == FILES {
            return "All files sent".to_string();
        }
        format!("{} of {FILES}", self.sent)
    }

    fn call_text(&self) -> String {
        match self.call_seconds {
            Some(seconds) => clock_of(seconds),
            None => "Call ended".to_string(),
        }
    }

    fn text_of(&self, activity: Activity) -> String {
        match activity {
            Activity::Upload => self.upload_text(),
            Activity::Focus => clock_of(self.focus_left),
            Activity::Call => self.call_text(),
        }
    }

    fn bar_style(&self) -> String {
        let share = self.sent as f64 / FILES as f64;
        format!("transform:scaleX({share:.3})")
    }

    fn is_sending(&self) -> bool {
        !self.has_failed && self.sent < FILES
    }
}

fn clock_of(seconds: usize) -> String {
    let minutes = seconds / 60;
    let rest = seconds % 60;
    format!("{minutes}:{rest:02}")
}

fn name_of(activity: Activity) -> &'static str {
    match activity {
        Activity::Upload => "Upload",
        Activity::Focus => "Focus time",
        Activity::Call => "Call",
    }
}

fn icon_of(activity: Activity) -> Icon {
    match activity {
        Activity::Upload => UploadCloudIcon,
        Activity::Focus => HourglassIcon,
        Activity::Call => PhoneIcon,
    }
}

fn present_if(is_present: bool) -> Option<&'static str> {
    is_present.then_some("")
}

fn pause_text_of(is_paused: bool) -> &'static str {
    if is_paused {
        return "Resume";
    }
    "Pause"
}

fn mute_text_of(is_muted: bool) -> &'static str {
    if is_muted {
        return "Unmute";
    }
    "Mute"
}

#[component]
fn UploadPanel(desk: RwSignal<Desk>) -> impl IntoView {
    view! {
        <div class=PANEL>
            <div class="flex items-baseline justify-between gap-2">
                <h3 class="text-sm font-medium">"Shop window photos"</h3>
                <p class="text-muted-foreground text-xs tabular-nums">
                    {move || desk.read().upload_text()}
                </p>
            </div>
            <span class=TRACK>
                <span
                    data-failed=move || present_if(desk.read().has_failed)
                    class=FILL
                    style=move || desk.read().bar_style()
                ></span>
            </span>
            <Show when=move || desk.read().has_failed>
                <div role="alert" class="flex items-center justify-between gap-2">
                    <p class="text-destructive-ink text-xs">
                        "The connection dropped after 15 files."
                    </p>
                    <Button
                        size=ButtonSize::Sm
                        variant=ButtonVariant::Outline
                        on_click=move |_: ev::MouseEvent| desk.write().retry()
                    >
                        <RotateCcwIcon />
                        "Go on"
                    </Button>
                </div>
            </Show>
            <Show when=move || desk.read().is_sending()>
                <p class="text-muted-foreground text-xs">
                    "You can close this, the upload goes on."
                </p>
            </Show>
            <Show when=move || desk.read().sent == FILES>
                <div class="flex items-center justify-between gap-2">
                    <p class="text-success-foreground text-xs">
                        "24 photos are in the shared folder."
                    </p>
                    <Button
                        size=ButtonSize::Sm
                        variant=ButtonVariant::Ghost
                        on_click=move |_: ev::MouseEvent| desk.write().send_again()
                    >
                        "Send again"
                    </Button>
                </div>
            </Show>
        </div>
    }
}

#[component]
fn FocusPanel(desk: RwSignal<Desk>) -> impl IntoView {
    let toggle_pause = move |_: ev::MouseEvent| {
        let is_paused = desk.read_untracked().is_focus_paused;
        desk.write().is_focus_paused = !is_paused;
    };
    view! {
        <div class=PANEL>
            <div class="flex items-center justify-between gap-2">
                <div class="flex flex-col">
                    <h3 class="text-sm font-medium">"Write the spring menu"</h3>
                    <p class="text-muted-foreground text-xs">"Notifications wait until the end"</p>
                </div>
                <p class="text-2xl font-semibold tabular-nums">
                    {move || clock_of(desk.read().focus_left)}
                </p>
            </div>
            <div class="flex gap-1.5">
                <Button size=ButtonSize::Sm variant=ButtonVariant::Outline on_click=toggle_pause>
                    {move || pause_text_of(desk.read().is_focus_paused)}
                </Button>
                <Button
                    size=ButtonSize::Sm
                    variant=ButtonVariant::Ghost
                    on_click=move |_: ev::MouseEvent| desk.write().focus_left = FOCUS_SECONDS
                >
                    "Start over"
                </Button>
            </div>
        </div>
    }
}

#[component]
fn CallPanel(desk: RwSignal<Desk>) -> impl IntoView {
    let toggle_mute = move |_: ev::MouseEvent| {
        let is_muted = desk.read_untracked().is_muted;
        desk.write().is_muted = !is_muted;
    };
    view! {
        <div class=PANEL>
            <div class="flex items-center gap-3">
                <Avatar seed="Tove Lindahl" class="size-9" />
                <div class="flex min-w-0 flex-1 flex-col">
                    <h3 class="truncate text-sm font-medium">"Tove Lindahl"</h3>
                    <p class="text-muted-foreground text-xs tabular-nums">
                        {move || desk.read().call_text()}
                    </p>
                </div>
                <Show
                    when=move || desk.read().call_seconds.is_some()
                    fallback=move || {
                        view! {
                            <Button
                                size=ButtonSize::Sm
                                variant=ButtonVariant::Outline
                                on_click=move |_: ev::MouseEvent| desk.write().call_seconds = Some(0)
                            >
                                <PhoneIcon />
                                "Call back"
                            </Button>
                        }
                    }
                >
                    <div class="flex gap-1.5">
                        <Button
                            size=ButtonSize::Sm
                            variant=ButtonVariant::Outline
                            attr:aria-pressed=move || desk.read().is_muted.to_string()
                            on_click=toggle_mute
                        >
                            {move || mute_text_of(desk.read().is_muted)}
                        </Button>
                        <Button
                            size=ButtonSize::Sm
                            variant=ButtonVariant::Destructive
                            on_click=move |_: ev::MouseEvent| desk.write().hang_up()
                        >
                            <PhoneOffIcon />
                            "Hang up"
                        </Button>
                    </div>
                </Show>
            </div>
        </div>
    }
}

#[component]
pub fn Dock04() -> impl IntoView {
    let desk = RwSignal::new(Desk::new());
    Effect::new(move |_| {
        let timer = start_interval(move || desk.write().tick(), TICK_MS);
        on_cleanup(move || timer.clear());
    });
    let press_key = move |event: ev::KeyboardEvent| {
        if event.key() == "Escape" {
            desk.write().open = None;
        }
    };
    view! {
        <section
            aria-label="Activity dock"
            class="flex h-56 w-full max-w-md items-end justify-center"
            on:keydown=press_key
        >
            <div class=DOCK>
                <AnimatedSize>
                    <Show when=move || desk.read().open == Some(Activity::Upload)>
                        <UploadPanel desk=desk />
                    </Show>
                    <Show when=move || desk.read().open == Some(Activity::Focus)>
                        <FocusPanel desk=desk />
                    </Show>
                    <Show when=move || desk.read().open == Some(Activity::Call)>
                        <CallPanel desk=desk />
                    </Show>
                    <div class="flex items-center justify-center gap-0.5 p-1.5">
                        <For
                            each=move || [Activity::Upload, Activity::Focus, Activity::Call]
                            key=|activity| *activity
                            let:activity
                        >
                            <button
                                type="button"
                                aria-label=name_of(activity)
                                aria-expanded=move || (desk.read().open == Some(activity)).to_string()
                                class=PILL
                                on:click=move |_| desk.write().toggle(activity)
                            >
                                {(icon_of(activity))(IconProps::builder().build())}
                                <span class="tabular-nums">
                                    {move || desk.read().text_of(activity)}
                                </span>
                            </button>
                        </For>
                    </div>
                </AnimatedSize>
            </div>
        </section>
    }
}
