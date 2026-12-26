use crate::components::ui::audio_player::{MediaClock, MediaPlayer, PlayButton, VolumeControl};
use crate::components::ui::button::ButtonVariant;
use crate::components::ui::media_scrubber::share_of;
use crate::components::ui::video_player::FullscreenButton;
use leptos::prelude::*;

pub const CARD: &str =
    "bg-card hairline-ring ring-border rounded-xl shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

pub fn mark_style_of(at: f64, duration: f64) -> String {
    let percent = share_of(at, duration) * 100.0;
    format!("left:clamp(0.75rem,{percent}%,calc(100% - 0.75rem))")
}

#[component]
pub fn ControlRow(
    player: MediaPlayer,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    view! {
        <div class="flex items-center gap-1">
            <PlayButton player=player variant=ButtonVariant::Ghost />
            <VolumeControl player=player class="@max-md:[&>div]:hidden" />
            <MediaClock player=player class="text-foreground ms-3" />
            <div class="ms-auto flex items-center gap-1">
                {children.map(|children| children())} <FullscreenButton player=player />
            </div>
        </div>
    }
}
