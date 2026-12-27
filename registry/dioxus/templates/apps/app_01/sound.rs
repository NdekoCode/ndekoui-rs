use dioxus::document::Eval;
use dioxus::prelude::*;
use ndekoui_dioxus::use_id;

use super::store::Store;

const FULL_VOLUME: f64 = 100.0;

const SONGS: [&str; 6] = [
    "/audio/harbour-light.m4a",
    "/audio/low-tide.m4a",
    "/audio/paper-lanterns.m4a",
    "/audio/orchard-in-march.m4a",
    "/audio/salt-road.m4a",
    "/audio/seven-chimneys.m4a",
];

fn song_of(track: u32) -> &'static str {
    let index = track as usize % SONGS.len();
    SONGS[index]
}

const FOLLOW: &str = r#"
const audio = document.querySelector(`[data-music-sound="__MARK__"]`);
if (!audio) {
  return;
}
const ignore = () => {};
let isPlaying = false;
let elapsed = 0;
const place = () => {
  if (Number.isFinite(audio.duration)) {
    audio.currentTime = elapsed % audio.duration;
  }
};
const follow = () => {
  if (isPlaying) {
    audio.play().catch(ignore);
    return;
  }
  audio.pause();
};
const COMMANDS = {
  place: (value) => {
    elapsed = value;
    place();
  },
  play: (value) => {
    isPlaying = value === 1;
    follow();
  },
  volume: (value) => {
    audio.volume = value;
  },
};
const settle = () => {
  place();
  follow();
};
audio.addEventListener("loadedmetadata", settle);
for (;;) {
  const [name, value] = await dioxus.recv();
  if (name === "close") {
    break;
  }
  COMMANDS[name]?.(value);
}
audio.removeEventListener("loadedmetadata", settle);
"#;

fn tell(follower: Signal<Option<Eval>>, command: &'static str, value: f64) {
    let follower = *follower.read();
    if let Some(follower) = follower {
        let _ = follower.send((command, value));
    }
}

/// Plays the song under the clock of the page, which goes on without the file.
#[component]
pub fn Sound(store: Store) -> Element {
    let mark = use_id();
    let mut follower = use_signal(|| None::<Eval>);
    let song = use_memo(move || {
        let track = store.read().playing();
        track.map(|track| song_of(track.id))
    });
    let is_playing = use_memo(move || store.read().is_playing);
    let jumps = use_memo(move || store.read().jumps);
    let volume = use_memo(move || store.read().heard_volume());

    use_effect(move || {
        let _ = jumps();
        let elapsed = store.peek().elapsed;
        tell(follower, "place", elapsed);
    });
    use_effect(move || {
        let value = f64::from(u8::from(is_playing()));
        tell(follower, "play", value);
    });
    use_effect(move || tell(follower, "volume", volume() / FULL_VOLUME));
    use_drop(move || {
        let opened = *follower.peek();
        if let Some(opened) = opened {
            let _ = opened.send(("close", 0.0));
        }
    });

    let script = FOLLOW.replace("__MARK__", &mark);
    rsx! {
        audio {
            "data-music-sound": mark,
            src: song(),
            r#loop: true,
            preload: "metadata",
            class: "hidden",
            onmounted: move |_| follower.set(Some(document::eval(&script))),
        }
    }
}
