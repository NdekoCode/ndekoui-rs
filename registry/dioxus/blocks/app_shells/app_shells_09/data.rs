#[derive(Debug, PartialEq, Eq)]
pub struct Part {
    pub id: &'static str,
    pub title: &'static str,
    pub text: &'static str,
    pub steps: &'static [&'static str],
}

#[derive(Debug, PartialEq, Eq)]
pub struct Article {
    pub id: &'static str,
    pub section: &'static str,
    pub title: &'static str,
    pub lead: &'static str,
    pub parts: &'static [Part],
}

const fn part(
    id: &'static str,
    title: &'static str,
    text: &'static str,
    steps: &'static [&'static str],
) -> Part {
    Part {
        id,
        title,
        text,
        steps,
    }
}

pub const SECTIONS: [&str; 3] = ["First day", "Growing", "When something goes wrong"];

pub static ARTICLES: [Article; 8] = [
    Article {
        id: "unbox",
        section: "First day",
        title: "Unbox the planter",
        lead: "Four parts come out of the box. The lamp is wrapped inside the lid.",
        parts: &[
            part(
                "unbox-parts",
                "What is in the box",
                "Keep the box for a week, in case a part has to travel back.",
                &[
                    "The base with its water tank",
                    "The lid with the lamp",
                    "Twelve empty pods",
                    "A power cord",
                ],
            ),
            part(
                "unbox-place",
                "Where to put it",
                "A flat shelf away from a radiator works best. The lamp gives enough light, so a dark corner is fine.",
                &[],
            ),
        ],
    },
    Article {
        id: "first-water",
        section: "First day",
        title: "Fill the tank",
        lead: "The tank holds two liters, which lasts about ten days.",
        parts: &[
            part(
                "water-fill",
                "Pour the water",
                "Use water at room temperature and stop at the line.",
                &[
                    "Lift the small cap at the front",
                    "Pour until the float reaches the line",
                    "Close the cap",
                ],
            ),
            part(
                "water-light",
                "Read the light",
                "The ring turns off once the pump has water. It blinks when the tank is almost empty.",
                &[],
            ),
        ],
    },
    Article {
        id: "sow",
        section: "First day",
        title: "Sow the first pods",
        lead: "Start with four pods. Basil and lettuce are the easiest.",
        parts: &[
            part(
                "sow-seeds",
                "Place the seeds",
                "Two seeds in each pod are enough.",
                &[
                    "Wet the pod",
                    "Drop two seeds in the hole",
                    "Cover the pod with its cap",
                ],
            ),
            part(
                "sow-wait",
                "Wait for the first leaves",
                "Lettuce shows in four days, basil in eight. Remove the cap when the leaves touch it.",
                &[],
            ),
        ],
    },
    Article {
        id: "light",
        section: "Growing",
        title: "Set the lamp hours",
        lead: "The lamp follows one schedule for the whole planter.",
        parts: &[
            part(
                "light-hours",
                "Choose the hours",
                "Leaves like fourteen hours, tomatoes like sixteen.",
                &[
                    "Hold the button until it glows",
                    "Press once for each extra hour",
                ],
            ),
            part(
                "light-night",
                "Keep the nights dark",
                "Plants need a night too. Leave at least six dark hours.",
                &[],
            ),
        ],
    },
    Article {
        id: "feed",
        section: "Growing",
        title: "Feed the plants",
        lead: "One spoon of plant food at every refill is enough.",
        parts: &[
            part(
                "feed-when",
                "When to add it",
                "Add it after the water, never on the dry roots.",
                &[],
            ),
            part(
                "feed-too-much",
                "Signs of too much",
                "Brown leaf tips mean the water is too rich. Empty the tank and fill it with plain water.",
                &[],
            ),
        ],
    },
    Article {
        id: "harvest",
        section: "Growing",
        title: "Harvest without stopping the plant",
        lead: "Take the outer leaves and leave the heart.",
        parts: &[part(
            "harvest-cut",
            "Where to cut",
            "Cut one finger above the pod. Lettuce grows back three times.",
            &[
                "Pick the outer leaves",
                "Leave five leaves on the plant",
                "Wait a week",
            ],
        )],
    },
    Article {
        id: "pump",
        section: "When something goes wrong",
        title: "The pump is loud",
        lead: "A loud pump almost always means there is air in it.",
        parts: &[part(
            "pump-air",
            "Let the air out",
            "The noise stops within a minute.",
            &[
                "Unplug the planter",
                "Tilt the base to the left",
                "Plug it in again",
            ],
        )],
    },
    Article {
        id: "algae",
        section: "When something goes wrong",
        title: "Green water",
        lead: "Algae grow when light reaches the tank. They do not harm the plants.",
        parts: &[
            part(
                "algae-clean",
                "Clean the tank",
                "Empty it, wipe it and fill it again.",
                &[
                    "Lift the lid with the pods",
                    "Wipe the tank with a cloth",
                    "Fill it to the line",
                ],
            ),
            part(
                "algae-stop",
                "Keep it away",
                "Cover the empty holes with the caps that came with the pods.",
                &[],
            ),
        ],
    },
];
