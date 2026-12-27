use leptos::prelude::*;

use crate::components::ui::audio_player::MediaPlayer;

use super::drawing::{
    HOLES, awl_of, board_of, has_hole, page_turn_of, pages_of, progress_of, thread_of,
};
use super::model::SceneKind;

const TABLE: &str = "background:color-mix(in oklab,var(--series-2) 28%,black)";

#[component]
fn Fold(progress: Memo<f64>) -> impl IntoView {
    let lines = (0..5)
        .map(|line| {
            let y = 58 + line * 14;
            view! { <rect x="80" y=y width="64" height="2" class="fill-black/15" /> }
        })
        .collect_view();
    view! {
        <rect x="70" y="40" width="90" height="100" class="fill-white" />
        {lines}
        <g style=move || page_turn_of(progress.get())>
            <rect x="160" y="40" width="90" height="100" class="fill-neutral-200" />
        </g>
        <line x1="160" y1="40" x2="160" y2="140" stroke-width="1" class="stroke-black/30" />
    }
}

#[component]
fn Pierce(progress: Memo<f64>) -> impl IntoView {
    let holes = HOLES
        .into_iter()
        .enumerate()
        .map(|(index, hole)| {
            let is_shown = Memo::new(move |_| has_hole(progress.get(), index));
            move || {
                is_shown.get().then(|| {
                    view! { <circle cx=hole cy="116" r="3" class="fill-black" /> }
                })
            }
        })
        .collect_view();
    view! {
        <path d="M60 118 160 104 260 118 260 132 160 118 60 132Z" class="fill-white" />
        <path
            d="M60 132 160 118 260 132"
            stroke-width="1"
            class="fill-none stroke-black/30"
        />
        {holes}
        <g style=move || awl_of(progress.get())>
            <rect x="-6" y="18" width="12" height="34" rx="5" fill="var(--series-3)" />
            <path d="M-2 52 2 52 0 82Z" class="fill-neutral-300" />
        </g>
    }
}

#[component]
fn Stitch(progress: Memo<f64>) -> impl IntoView {
    let holes = HOLES
        .into_iter()
        .map(|hole| view! { <circle cx=hole cy="90" r="3.5" class="fill-black" /> })
        .collect_view();
    view! {
        <rect x="60" y="50" width="200" height="80" rx="2" class="fill-white" />
        {holes}
        <path
            d="M160 90C140 70 120 70 100 90 130 116 190 116 220 90 200 70 180 70 160 90L172 60 148 62 160 90"
            pathLength="1"
            stroke-width="3"
            stroke-linecap="round"
            stroke-linejoin="round"
            stroke="var(--series-1)"
            class="fill-none"
            style=move || thread_of(progress.get())
        />
    }
}

#[component]
fn Press(progress: Memo<f64>) -> impl IntoView {
    let pages = (0..8)
        .map(|page| {
            let y = 94 + page * 7;
            view! { <rect x="90" y=y width="140" height="6" class="fill-white" /> }
        })
        .collect_view();
    view! {
        <rect x="70" y="150" width="180" height="10" rx="2" fill="var(--series-3)" />
        <g style=move || pages_of(progress.get())>{pages}</g>
        <g style=move || board_of(progress.get())>
            <rect x="70" y="38" width="180" height="10" rx="2" fill="var(--series-3)" />
            <rect x="130" y="12" width="60" height="26" rx="4" class="fill-neutral-400" />
        </g>
    }
}

#[component]
pub fn Scene(player: MediaPlayer, #[prop(into)] kind: Signal<SceneKind>) -> impl IntoView {
    let progress = Memo::new(move |_| progress_of(player.position(), player.duration()));
    let drawing = move || match kind.get() {
        SceneKind::Fold => view! { <Fold progress=progress /> }.into_any(),
        SceneKind::Pierce => view! { <Pierce progress=progress /> }.into_any(),
        SceneKind::Stitch => view! { <Stitch progress=progress /> }.into_any(),
        SceneKind::Press => view! { <Press progress=progress /> }.into_any(),
    };
    view! {
        <svg viewBox="0 0 320 180" aria-hidden="true" class="size-full" style=TABLE>
            {drawing}
        </svg>
    }
}
