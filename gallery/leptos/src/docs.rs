//! The examples of ndekoui's docs pages that have a page of their own, at
//! `/view/docs/<slug>/<example>`, with the titles and anchors that
//! `app/docs/_generated/index.ts` gives them, and the addresses of
//! `app/docs/docs-paths.ts`. An example joins the list once the motion item
//! it shows is ported.

mod motion_number;
mod word_roll;

use leptos::prelude::*;

use self::motion_number::motion_number_change::MotionNumberChange;
use self::motion_number::motion_number_counter::MotionNumberCounter;
use self::motion_number::motion_number_price::MotionNumberPrice;
use self::word_roll::word_roll_billing::WordRollBilling;
use self::word_roll::word_roll_clock::WordRollClock;
use self::word_roll::word_roll_seats::WordRollSeats;
use self::word_roll::word_roll_status::WordRollStatus;

/// Where the page of a docs example lives, as `docsFullPagePathOf` gives it.
const DOCS_VIEW_PREFIX: &str = "/view/docs/";

/// What separates the docs page from the example in that address.
const PATH_SEPARATOR: char = '/';

/// What the registry name of a motion item starts with, as
/// `motionItemNameOf` adds it.
const MOTION_ITEM_PREFIX: &str = "motion-";

/// One example of a docs page.
pub struct DocsExample {
    /// The docs page it belongs to, such as `word-roll`.
    pub slug: &'static str,
    /// Its file in that page's folder, without the extension.
    pub example: &'static str,
    /// The title its own page shows.
    pub title: &'static str,
    /// The title of its docs page, which the link back shows.
    pub page_title: &'static str,
    /// The id of the heading above it on its docs page.
    pub anchor: &'static str,
    /// Draws the example.
    pub demo: fn() -> AnyView,
}

/// The examples whose motion item is ported, in ndekoui's order.
const DOCS_EXAMPLES: &[DocsExample] = &[
    DocsExample {
        slug: "motion-number",
        example: "motion-number-price",
        title: "Price with a plan switch",
        page_title: "Motion Number",
        anchor: "price-with-a-plan-switch",
        demo: motion_number_price,
    },
    DocsExample {
        slug: "motion-number",
        example: "motion-number-counter",
        title: "Counter",
        page_title: "Motion Number",
        anchor: "counter",
        demo: motion_number_counter,
    },
    DocsExample {
        slug: "motion-number",
        example: "motion-number-change",
        title: "Signed percent change",
        page_title: "Motion Number",
        anchor: "signed-percent-change",
        demo: motion_number_change,
    },
    DocsExample {
        slug: "word-roll",
        example: "word-roll-billing",
        title: "Billing period switch",
        page_title: "Word Roll",
        anchor: "billing-period-switch",
        demo: word_roll_billing,
    },
    DocsExample {
        slug: "word-roll",
        example: "word-roll-seats",
        title: "Seat stepper",
        page_title: "Word Roll",
        anchor: "seat-stepper",
        demo: word_roll_seats,
    },
    DocsExample {
        slug: "word-roll",
        example: "word-roll-clock",
        title: "City clock",
        page_title: "Word Roll",
        anchor: "city-clock",
        demo: word_roll_clock,
    },
    DocsExample {
        slug: "word-roll",
        example: "word-roll-status",
        title: "Status label",
        page_title: "Word Roll",
        anchor: "status-label",
        demo: word_roll_status,
    },
];

fn motion_number_price() -> AnyView {
    view! { <MotionNumberPrice /> }.into_any()
}

fn motion_number_counter() -> AnyView {
    view! { <MotionNumberCounter /> }.into_any()
}

fn motion_number_change() -> AnyView {
    view! { <MotionNumberChange /> }.into_any()
}

fn word_roll_billing() -> AnyView {
    view! { <WordRollBilling /> }.into_any()
}

fn word_roll_seats() -> AnyView {
    view! { <WordRollSeats /> }.into_any()
}

fn word_roll_clock() -> AnyView {
    view! { <WordRollClock /> }.into_any()
}

fn word_roll_status() -> AnyView {
    view! { <WordRollStatus /> }.into_any()
}

fn is_example(entry: &DocsExample, slug: &str, example: &str) -> bool {
    let is_same_slug = entry.slug == slug;
    let is_same_example = entry.example == example;
    is_same_slug && is_same_example
}

/// The example that `path` names, as `docsExampleOf` finds it.
pub fn docs_example_at(path: &str) -> Option<&'static DocsExample> {
    let rest = path.strip_prefix(DOCS_VIEW_PREFIX)?;
    let (slug, example) = rest.split_once(PATH_SEPARATOR)?;
    let mut entries = DOCS_EXAMPLES.iter();
    entries.find(|entry| is_example(entry, slug, example))
}

/// The registry name of the motion item a docs page shows, as
/// `motionItemNameOf` gives it: `word-roll` is `motion-word-roll`.
pub fn motion_item_name_of(slug: &str) -> String {
    let has_prefix = slug.starts_with(MOTION_ITEM_PREFIX);
    if has_prefix {
        return slug.to_string();
    }
    format!("{MOTION_ITEM_PREFIX}{slug}")
}

/// Where the link back from an example's page points: the example on its
/// docs page, as `docsAnchorPathOf` gives it.
pub fn docs_anchor_path_of(slug: &str, anchor: &str) -> String {
    if anchor.is_empty() {
        return format!("/docs/{slug}");
    }
    format!("/docs/{slug}#{anchor}")
}
