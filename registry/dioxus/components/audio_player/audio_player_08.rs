use crate::components::ui::audio_player::{
    AudioPlayer, ClockReading, MediaClock, MediaControls, MediaOptions, PlayButton, SpeedButton,
    use_media_player,
};
use crate::components::ui::avatar::Avatar;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Fold;
use crate::components::ui::waveform::{Waveform, sketched_samples};
use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{CheckCheckIcon, ChevronDownIcon};
use ndekoui_dioxus::use_id;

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
    transcript: &'static str,
}

const NOTES: [VoiceNote; 2] = [
    VoiceNote {
        id: "keys",
        sender: "Noor Haddad",
        sent_at: "18:04",
        duration: 21_000.0,
        seed: 2.0,
        is_mine: false,
        transcript: "I left the keys with the bakery downstairs. They close at seven, so ring me if you are running late and I will ask them to wait.",
    },
    VoiceNote {
        id: "train",
        sender: "You",
        sent_at: "18:09",
        duration: 12_000.0,
        seed: 7.0,
        is_mine: true,
        transcript: "Perfect, my train gets in at half past six. I will pick them up on the way.",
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
fn VoiceBubble(note: VoiceNote, active: Signal<Option<&'static str>>) -> Element {
    let mut active = active;
    let transcript_id = use_id();
    let player = use_media_player(MediaOptions::simulated(note.duration));
    let samples = use_hook(|| sketched_samples(BAR_COUNT, note.seed));
    let mut is_open = use_signal(|| false);
    use_effect(move || {
        if player.is_playing() {
            active.set(Some(note.id));
        }
    });
    use_effect(move || {
        let is_other = active() != Some(note.id);
        if is_other {
            player.pause();
        }
    });
    rsx! {
        div { class: cn(&["flex items-end gap-2", row_class_of(note.is_mine)]),
            if !note.is_mine {
                Avatar { seed: note.sender, class: "size-7" }
            }
            AudioPlayer {
                player,
                label: "Voice message from {note.sender}",
                class: cn(&[BUBBLE, bubble_class_of(note.is_mine)]),
                MediaControls { class: "flex flex-col gap-1.5",
                    div { class: "flex items-center gap-2.5",
                        PlayButton { player }
                        Waveform {
                            samples,
                            position: player.position(),
                            duration: player.duration(),
                            on_seek: move |target| player.seek(target),
                            label: "Seek in the message",
                            class: "h-8",
                        }
                        SpeedButton { player }
                    }
                    div { class: "text-muted-foreground flex items-center gap-2 text-xs tabular-nums",
                        MediaClock { player, reading: ClockReading::Remaining }
                        Button {
                            r#type: "button",
                            variant: ButtonVariant::Ghost,
                            size: ButtonSize::Sm,
                            class: "rounded-md",
                            "aria-expanded": "{is_open}",
                            "aria-controls": transcript_id.clone(),
                            onclick: move |_| is_open.toggle(),
                            {transcript_label_of(is_open())}
                            ChevronDownIcon { class: cn(&[CHEVRON, chevron_turn_of(is_open())]) }
                        }
                        span { class: "ms-auto", "{note.sent_at}" }
                        if note.is_mine {
                            CheckCheckIcon { class: "text-primary-ink size-3.5" }
                            span { class: "sr-only", "Heard" }
                        }
                    }
                    Fold { open: is_open(), id: transcript_id,
                        p { class: "px-1 pb-1 text-[13px]", "{note.transcript}" }
                    }
                }
            }
        }
    }
}

#[component]
pub fn AudioPlayer08() -> Element {
    let active = use_signal(|| None::<&'static str>);
    rsx! {
        div { class: THREAD,
            for note in NOTES {
                VoiceBubble { key: "{note.id}", note, active }
            }
        }
    }
}
