use crate::components::ui::morph_button::MorphLabels;

#[derive(Clone, PartialEq)]
pub struct Member {
    pub id: u32,
    pub name: String,
}

pub struct Hero {
    pub eyebrow: &'static str,
    pub title: &'static str,
    pub description: &'static str,
    pub email_label: &'static str,
    pub email_placeholder: &'static str,
    pub empty_error: &'static str,
    pub shape_error: &'static str,
    pub note: &'static str,
    pub done_note: &'static str,
    pub done_announcement: &'static str,
    pub use_another: &'static str,
    pub count_caption: &'static str,
    pub count_note: &'static str,
}

pub const HERO: Hero = Hero {
    eyebrow: "Opening in small groups",
    title: "A calmer inbox for people who work alone",
    description: "Your mail sorts itself into what needs a reply today and what can wait. We let people in a few at a time, in the order they joined.",
    email_label: "Email address",
    email_placeholder: "you@example.com",
    empty_error: "Enter your email address to join the waitlist",
    shape_error: "Check the address, it should look like name@example.com",
    note: "One email when a seat opens, nothing else",
    done_note: "We will email you when a seat opens",
    done_announcement: "You are on the list. We will email you when a seat opens.",
    use_another: "Use another address",
    count_caption: "on the waitlist",
    count_note: "Illustrative count",
};

/// The button's label in each state of the form: idle, busy and done.
pub fn button_labels() -> MorphLabels {
    MorphLabels {
        idle: "Join the waitlist".to_string(),
        busy: "Joining".to_string(),
        done: "You are on the list".to_string(),
    }
}

pub const DEMO_EMAIL: &str = "amara.n@example.com";

pub const INITIAL_NAMES: &[&str] = &[
    "Noor Haddad",
    "Patrick Kabongo",
    "Lea Fontaine",
    "Joseph Kasongo",
    "Ines Moreau",
];

pub const DEMO_NAMES: &[&str] = &[
    "Tomas Rivera",
    "Chantal Mbuyi",
    "Kwame Boateng",
    "Sofia Lindqvist",
    "Daniel Okoye",
    "Mireille Tshimanga",
    "Hana Sato",
    "Rafael Duarte",
    "Grace Ilunga",
    "Mateo Bianchi",
];

pub const BASE_COUNT: u32 = 2418;

/// Avatars that show, and one more tucked under the counter while it leaves.
pub const VISIBLE_COUNT: usize = 4;

pub const KEPT_COUNT: usize = VISIBLE_COUNT + 1;
