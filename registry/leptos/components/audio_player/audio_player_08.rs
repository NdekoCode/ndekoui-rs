use crate::components::ui::audio_player::{
    AudioPlayer, ClockReading, MediaClock, MediaControls, MediaOptions, PlayButton, SpeedButton,
    use_media_player,
};
use crate::components::ui::avatar::Avatar;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Fold;
use crate::components::ui::waveform::{Waveform, sketched_samples};
use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{CheckCheckIcon, ChevronDownIcon};
use ndekoui_leptos::use_id;

const BAR_COUNT: usize = 44;

const THREAD: &str = "flex w-full max-w-md flex-col gap-3";

const BUBBLE: &str = "w-full max-w-76 p-2.5";

const THEIR_BUBBLE: &str = "bg-foreground/[0.05] rounded-2xl rounded-es-md";

const MY_BUBBLE: &str = "bg-primary/10 rounded-2xl rounded-ee-md";

const CHEVRON: &str = "transition-transform duration-150 motion-reduce:transition-none";

#[derive(Clone, Copy, Debug, PartialEq)]
struct VoiceNote {
    id: &'static str,
    sender: &'static str,
    sent_at: &'static str,
    duration: f64,
    seed: f64,
    is_mine: bool,
    src: &'static str,
    transcript: &'static str,
}

const NOTES: [VoiceNote; 2] = [
    VoiceNote {
        id: "call",
        sender: "You",
        sent_at: "18:04",
        duration: 16_000.0,
        seed: 7.0,
        is_mine: true,
        src: "/audio/call-me-back.m4a",
        transcript: "Hey, it\u{2019}s me again. I\u{2019}ve called, I wanna say, five times today and you haven\u{2019}t picked up once. So I\u{2019}m gonna try this again. Please call me back. I have some urgent things to talk to you about. Thanks. Bye.",
    },
    VoiceNote {
        id: "story",
        sender: "Noor Haddad",
        sent_at: "18:09",
        duration: 19_000.0,
        seed: 2.0,
        is_mine: false,
        src: "/audio/in-their-eyes.m4a",
        transcript: "I just can\u{2019}t describe it, you know. Something happened when we locked eyes yesterday, like actual, true, authentic love. It was genuine. And I\u{2019}ve never experienced that with anyone before. I just felt it, like it was in their eyes.",
    },
];

fn bubble_class_of(is_mine: bool) -> &'static str {
    if is_mine {
        return MY_BUBBLE;
    }
    THEIR_BUBBLE
}

fn row_class_of(is_mine: bool) -> &'static str {
    if is_mine {
        return "justify-end";
    }
    ""
}

fn chevron_turn_of(is_open: bool) -> &'static str {
    if is_open {
        return "rotate-180";
    }
    ""
}

fn transcript_label_of(is_open: bool) -> &'static str {
    if is_open {
        return "Hide transcript";
    }
    "Show transcript"
}

#[component]
fn VoiceBubble(note: VoiceNote, active: RwSignal<Option<&'static str>>) -> impl IntoView {
    let transcript_id = use_id();
    let player = use_media_player(MediaOptions::source(note.src).or_silent(note.duration));
    let samples = sketched_samples(BAR_COUNT, note.seed);
    let is_open = RwSignal::new(false);
    Effect::new(move |_| {
        if player.is_playing() {
            active.set(Some(note.id));
        }
    });
    Effect::new(move |_| {
        let is_other = active.get() != Some(note.id);
        if is_other {
            player.pause();
        }
    });
    let sender_mark = (!note.is_mine).then(|| view! { <Avatar seed=note.sender class="size-7" /> });
    let heard_mark = note.is_mine.then(|| {
        view! {
            <CheckCheckIcon class="text-primary-ink size-3.5" />
            <span class="sr-only">"Heard"</span>
        }
    });
    let chevron_class = Signal::derive(move || cn(&[CHEVRON, chevron_turn_of(is_open.get())]));
    view! {
        <div class=cn(&["flex items-end gap-2", row_class_of(note.is_mine)])>
            {sender_mark}
            <AudioPlayer
                player=player
                label=format!("Voice message from {}", note.sender)
                class=cn(&[BUBBLE, bubble_class_of(note.is_mine)])
            >
                <MediaControls class="flex flex-col gap-1.5">
                    <div class="flex items-center gap-2.5">
                        <PlayButton player=player />
                        <Waveform
                            samples=samples
                            position=player.position
                            duration=player.duration
                            on_seek=move |target: f64| player.seek(target)
                            label="Seek in the message"
                            class="h-8"
                        />
                        <SpeedButton player=player />
                    </div>
                    <div class="text-muted-foreground flex items-center gap-2 text-xs tabular-nums">
                        <MediaClock player=player reading=ClockReading::Remaining />
                        <Button
                            r#type="button"
                            variant=ButtonVariant::Ghost
                            size=ButtonSize::Sm
                            class="rounded-md"
                            on_click=move |_: ev::MouseEvent| is_open.update(|open| *open = !*open)
                            attr:aria-expanded=move || is_open.get().to_string()
                            attr:aria-controls=transcript_id.clone()
                        >
                            {move || transcript_label_of(is_open.get())}
                            <ChevronDownIcon class=chevron_class />
                        </Button>
                        <span class="ms-auto">{note.sent_at}</span>
                        {heard_mark}
                    </div>
                    <Fold open=is_open id=transcript_id>
                        <p class="px-1 pb-1 text-[13px]">{note.transcript}</p>
                    </Fold>
                </MediaControls>
            </AudioPlayer>
        </div>
    }
}

#[component]
pub fn AudioPlayer08() -> impl IntoView {
    let active = RwSignal::new(None::<&'static str>);
    let bubble = move |note: VoiceNote| view! { <VoiceBubble note=note active=active /> };
    let bubbles = NOTES.into_iter().map(bubble).collect_view();
    view! { <div class=THREAD>{bubbles}</div> }
}
