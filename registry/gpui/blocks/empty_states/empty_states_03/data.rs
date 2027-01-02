#[derive(PartialEq, Eq, Clone)]
pub struct Person {
    pub id: &'static str,
    pub name: &'static str,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct OpenTask {
    pub id: &'static str,
    pub key: &'static str,
    pub title: &'static str,
    pub is_done: bool,
}

#[derive(PartialEq, Eq, Clone)]
pub struct TeamMember {
    pub person_id: &'static str,
    pub focus: Option<&'static str>,
}

#[derive(PartialEq, Eq, Clone)]
pub struct ActivityEntry {
    pub id: &'static str,
    pub person_id: &'static str,
    pub text: &'static str,
    pub age: &'static str,
}

pub const LOAD_DURATION_MS: u64 = 900;

pub const PEOPLE: &[Person] = &[
    Person {
        id: "amara",
        name: "Amara Okafor",
    },
    Person {
        id: "leo",
        name: "Léo Martin",
    },
    Person {
        id: "sana",
        name: "Sana Iqbal",
    },
    Person {
        id: "tomas",
        name: "Tomás Rivera",
    },
    Person {
        id: "mei",
        name: "Mei Lin",
    },
];

pub const OPEN_TASKS: &[OpenTask] = &[
    OpenTask {
        id: "mos-155",
        key: "MOS-155",
        title: "Empty states for the plant library",
        is_done: false,
    },
    OpenTask {
        id: "mos-152",
        key: "MOS-152",
        title: "Offline drafts for field notes",
        is_done: false,
    },
    OpenTask {
        id: "mos-164",
        key: "MOS-164",
        title: "Copy for the weekly digest email",
        is_done: false,
    },
    OpenTask {
        id: "mos-133",
        key: "MOS-133",
        title: "Tag colours in the sidebar",
        is_done: true,
    },
];

pub const TEAM: &[TeamMember] = &[
    TeamMember {
        person_id: "leo",
        focus: Some("MOS-148 Booking calendar on Safari"),
    },
    TeamMember {
        person_id: "sana",
        focus: Some("MOS-139 Rate limit share links"),
    },
    TeamMember {
        person_id: "tomas",
        focus: Some("MOS-152 Offline drafts"),
    },
    TeamMember {
        person_id: "mei",
        focus: None,
    },
];

pub const ACTIVITY: &[ActivityEntry] = &[
    ActivityEntry {
        id: "a-1",
        person_id: "mei",
        text: "commented on MOS-148",
        age: "12m",
    },
    ActivityEntry {
        id: "a-2",
        person_id: "leo",
        text: "set an estimate on MOS-148",
        age: "1h",
    },
    ActivityEntry {
        id: "a-3",
        person_id: "sana",
        text: "moved MOS-139 to In review",
        age: "3h",
    },
    ActivityEntry {
        id: "a-4",
        person_id: "tomas",
        text: "added the label Mobile to MOS-152",
        age: "Yesterday",
    },
];
