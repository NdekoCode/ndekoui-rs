pub mod abilities;
pub mod ability_draft;
pub mod ability_notes;
pub mod ability_plan;
pub mod canvas_stage;
pub mod chat;
pub mod chat_parts;
pub mod chat_session;
pub mod data;
pub mod hero;
pub mod point_backdrop;
pub mod point_field;
pub mod point_shapes;
pub mod point_stops;
pub mod use_resting_state;

use leptos::prelude::*;

use self::abilities::Abilities;
use self::chat::Chat;
use self::hero::Hero;
use self::point_backdrop::PointBackdrop;
use self::point_stops::POINT_STOPS;

/// A personal assistant's landing page: a promise, a sample conversation
/// that plays on its own, and three abilities each shown at work, over a
/// field of points that gathers into one shape per part of the page.
#[component]
pub fn Heroes13() -> impl IntoView {
    view! {
        <div class="relative isolate flex min-h-screen flex-col">
            <PointBackdrop stops=POINT_STOPS.as_slice() />
            <main class="relative z-10 flex-1">
                <Hero />
                <Chat />
                <Abilities />
            </main>
        </div>
    }
}
