use super::model::{Body, Presence, Reaction};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Person {
    pub name: &'static str,
    pub role: &'static str,
    pub presence: Presence,
}

#[derive(Clone)]
pub struct FirstRoom {
    pub id: u32,
    pub name: &'static str,
    pub topic: &'static str,
    pub person: Option<usize>,
    pub unread: usize,
}

pub struct FirstMessage {
    pub id: u32,
    pub room: u32,
    pub parent: Option<u32>,
    pub author: usize,
    pub time: &'static str,
    pub body: Body<&'static str>,
    pub reactions: &'static [(Reaction, &'static [usize])],
}

pub const ME: usize = 0;

pub static PEOPLE: [Person; 6] = [
    Person {
        name: "Noor Haddad",
        role: "You",
        presence: Presence::Active,
    },
    Person {
        name: "Elio Marchetti",
        role: "Set design",
        presence: Presence::Active,
    },
    Person {
        name: "Saoirse Quinn",
        role: "Lighting",
        presence: Presence::Away,
    },
    Person {
        name: "Bram de Wit",
        role: "Workshop",
        presence: Presence::Active,
    },
    Person {
        name: "Aiko Tanabe",
        role: "Stage manager",
        presence: Presence::Busy,
    },
    Person {
        name: "Femi Adeyemi",
        role: "Tickets",
        presence: Presence::Offline,
    },
];

pub static FIRST_ROOMS: [FirstRoom; 7] = [
    FirstRoom {
        id: 1,
        name: "stage-build",
        topic: "Everything that gets a screw or a coat of paint",
        person: None,
        unread: 0,
    },
    FirstRoom {
        id: 2,
        name: "opening-night",
        topic: "Friday the 14th, doors at half past seven",
        person: None,
        unread: 2,
    },
    FirstRoom {
        id: 3,
        name: "lighting",
        topic: "Cues, lamps and the haze machine",
        person: None,
        unread: 0,
    },
    FirstRoom {
        id: 4,
        name: "canteen",
        topic: "Lunch and other emergencies",
        person: None,
        unread: 0,
    },
    FirstRoom {
        id: 5,
        name: "",
        topic: "",
        person: Some(4),
        unread: 1,
    },
    FirstRoom {
        id: 6,
        name: "",
        topic: "",
        person: Some(3),
        unread: 0,
    },
    FirstRoom {
        id: 7,
        name: "",
        topic: "",
        person: Some(5),
        unread: 0,
    },
];

const fn said(
    id: u32,
    room: u32,
    author: usize,
    time: &'static str,
    text: &'static str,
) -> FirstMessage {
    FirstMessage {
        id,
        room,
        parent: None,
        author,
        time,
        body: Body::Text(text),
        reactions: &[],
    }
}

pub static FIRST_MESSAGES: [FirstMessage; 18] = [
    said(
        1,
        1,
        3,
        "09:04",
        "The staircase is glued and clamped. Nobody touches it until two.",
    ),
    FirstMessage {
        id: 2,
        room: 1,
        parent: None,
        author: 1,
        time: "09:11",
        body: Body::Text(
            "Lovely. I moved the window flat 30 cm to the left so the door can open all the way.",
        ),
        reactions: &[(Reaction::Like, &[3, 4]), (Reaction::Done, &[0])],
    },
    said(
        3,
        1,
        1,
        "09:12",
        "@Saoirse that means your second lamp needs a longer arm.",
    ),
    FirstMessage {
        id: 4,
        room: 1,
        parent: None,
        author: 2,
        time: "09:26",
        body: Body::Voice(23),
        reactions: &[(Reaction::Smile, &[1])],
    },
    said(
        5,
        1,
        0,
        "09:31",
        "Got it. Can the arm go up before the paint dries?",
    ),
    said(6, 1, 3, "09:33", "Give me until four and it is yours."),
    FirstMessage {
        id: 7,
        room: 1,
        parent: Some(2),
        author: 4,
        time: "09:14",
        body: Body::Text("Does the actor still reach the handle from the sofa?"),
        reactions: &[],
    },
    FirstMessage {
        id: 8,
        room: 1,
        parent: Some(2),
        author: 1,
        time: "09:16",
        body: Body::Text("With one step more. I taped the spot so we can try it after lunch."),
        reactions: &[(Reaction::Like, &[4])],
    },
    said(
        9,
        2,
        5,
        "Yesterday",
        "212 seats sold, 38 left. The balcony went first this time.",
    ),
    said(
        10,
        2,
        4,
        "08:40",
        "Full run on Thursday at 18:00. Costumes on, phones off.",
    ),
    said(
        11,
        2,
        1,
        "08:52",
        "The printer promised the programmes for Wednesday noon.",
    ),
    said(
        12,
        3,
        2,
        "Monday",
        "Cue 14 is slower now. It reads as dusk and no longer as a power cut.",
    ),
    said(13, 3, 0, "Monday", "Much better. Keep it."),
    said(
        14,
        4,
        3,
        "Yesterday",
        "There is soup. There is also a queue for the soup.",
    ),
    said(
        15,
        5,
        4,
        "08:15",
        "Could you stand in for the prompt desk tomorrow morning? One hour, I promise.",
    ),
    said(
        16,
        6,
        3,
        "Yesterday",
        "Your ladder is back in the paint store.",
    ),
    said(17, 6, 0, "Yesterday", "Thank you. I will stop hiding it."),
    said(
        18,
        7,
        5,
        "Friday",
        "Two wheelchair places were added in row C.",
    ),
];

pub static REPLIES: [&str; 5] = [
    "On it, give me ten minutes.",
    "That works for me.",
    "Let me check with the workshop and come back to you.",
    "Good call. I will add it to the list for tomorrow.",
    "Yes, and I will bring the long ladder.",
];
