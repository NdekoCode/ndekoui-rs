//! The reading bar of ndekoui's Scroll Progress page, as
//! `app/docs/scroll-progress/scroll-progress-basic-1.tsx` draws it: a bar at
//! the top of an article that fades out at its bottom.

use leptos::html::Div;
use leptos::prelude::*;

use crate::components::core::scroll_progress::ScrollProgress;

const ARTICLE: [&str; 10] = [
    "Harbor Lane started as a spreadsheet. Three volunteers kept the stall bookings for the Saturday market in one shared file, and every Friday night someone overwrote someone else.",
    "When the market grew to sixty stalls, the file stopped working. Traders called to ask whether their pitch was confirmed, and the answer was often a guess.",
    "We spent the first week watching. Léa sat at the welcome desk with a notebook and wrote down every question a trader asked before nine in the morning.",
    "Most questions were the same four: where is my pitch, can I swap with a neighbour, when do I pay, and who do I call if it rains.",
    "The new booking page answers those four questions on one screen. A trader sees the map of the street, their pitch in the brand colour and the neighbours on either side.",
    "Swapping became a request instead of a phone call. The other trader gets a message, accepts or declines, and the map updates for both of them.",
    "Payment moved to the end of the week. Kofi argued for it after noticing that most traders waited for the weather forecast before committing.",
    "The rain plan is a single switch for the organisers. When it is on, every trader gets the covered pitch assigned to them and a short note with the new time.",
    "We kept the spreadsheet as an export. The volunteers still like to print it on Saturday morning, and nothing about the new tool should take that away from them.",
    "Six weeks in, the Friday night calls have stopped. The welcome desk now hands out coffee instead of answers.",
];

#[component]
pub fn ScrollProgressBasic1() -> impl IntoView {
    let container_ref = NodeRef::<Div>::new();
    let paragraphs = ARTICLE.map(|paragraph| {
        view! { <p class="text-muted-foreground pb-4 text-sm">{paragraph}</p> }
    });

    view! {
        <div class="h-[350px] overflow-auto px-8 pt-16 pb-16" node_ref=container_ref>
            <div class="bg-card pointer-events-none absolute bottom-0 left-0 h-12 w-full backdrop-blur-xl [-webkit-mask-image:linear-gradient(to_top,white,transparent)]"></div>
            <div class="pointer-events-none absolute top-0 left-0 w-full">
                <div class="bg-primary/10 absolute top-0 left-0 h-1 w-full"></div>
                <ScrollProgress container_ref=container_ref class="bg-primary absolute top-0" />
            </div>
            {paragraphs.collect_view()}
        </div>
    }
}
