use super::model::{Move, Person, Room, RoomId, Status, Talk};

const fn room(
    id: RoomId,
    name: &'static str,
    hint: &'static str,
    place: [f64; 4],
    seats: usize,
) -> Room {
    Room {
        id,
        name,
        hint,
        place,
        seats,
    }
}

pub const ROOMS: [Room; 7] = [
    room(
        RoomId::Studio,
        "Studio",
        "Open desks, talk freely",
        [1.0, 1.5, 40.0, 45.0],
        8,
    ),
    room(
        RoomId::Library,
        "Library",
        "Quiet, no calls",
        [42.5, 1.5, 26.0, 45.0],
        6,
    ),
    room(
        RoomId::Focus,
        "Focus booth",
        "Knock before you enter",
        [70.0, 1.5, 29.0, 27.0],
        2,
    ),
    room(
        RoomId::Kitchen,
        "Kitchen",
        "Coffee and small talk",
        [70.0, 31.0, 29.0, 30.0],
        6,
    ),
    room(
        RoomId::Atlas,
        "Atlas room",
        "Weekly review until 11:30",
        [1.0, 49.5, 33.0, 49.0],
        8,
    ),
    room(
        RoomId::Harbor,
        "Harbor room",
        "Free until 14:00",
        [35.5, 49.5, 33.0, 49.0],
        4,
    ),
    room(
        RoomId::Garden,
        "Garden",
        "Out for a walk",
        [70.0, 63.5, 29.0, 35.0],
        8,
    ),
];

const fn person(
    id: u32,
    name: &'static str,
    role: &'static str,
    room: RoomId,
    status: Status,
    doing: &'static str,
) -> Person {
    Person {
        id,
        name,
        role,
        room,
        status,
        doing,
    }
}

pub const PEOPLE: [Person; 11] = [
    person(
        1,
        "Noor Halabi",
        "Design",
        RoomId::Studio,
        Status::Free,
        "Icons for the new map",
    ),
    person(
        2,
        "Teo Marchetti",
        "Design",
        RoomId::Studio,
        Status::Busy,
        "Type scale, round 3",
    ),
    person(
        3,
        "Ines Okafor",
        "Support",
        RoomId::Studio,
        Status::Free,
        "Morning questions",
    ),
    person(
        4,
        "Kofi Brandt",
        "Engineering",
        RoomId::Library,
        Status::Focus,
        "Offline mode",
    ),
    person(
        5,
        "Lena Sorokin",
        "Engineering",
        RoomId::Library,
        Status::Focus,
        "Reading a long review",
    ),
    person(
        6,
        "Ravi Castellan",
        "Finance",
        RoomId::Focus,
        Status::Busy,
        "Closing the month",
    ),
    person(
        7,
        "Pia Nakagawa",
        "Marketing",
        RoomId::Kitchen,
        Status::Free,
        "Second coffee",
    ),
    person(
        8,
        "Joss Lindqvist",
        "Engineering",
        RoomId::Atlas,
        Status::Busy,
        "Weekly review",
    ),
    person(
        9,
        "Mara Delacroix",
        "Product",
        RoomId::Atlas,
        Status::Busy,
        "Weekly review",
    ),
    person(
        10,
        "Oskar Bellamy",
        "Product",
        RoomId::Atlas,
        Status::Busy,
        "Weekly review",
    ),
    person(
        11,
        "Wren Castile",
        "Marketing",
        RoomId::Garden,
        Status::Away,
        "Back at 11",
    ),
];

pub const MOVES: [Move; 8] = [
    Move::new(6, 1, RoomId::Kitchen),
    Move::new(12, 7, RoomId::Studio),
    Move::new(18, 11, RoomId::Harbor),
    Move::new(24, 3, RoomId::Harbor),
    Move::new(32, 1, RoomId::Studio),
    Move::new(40, 7, RoomId::Kitchen),
    Move::new(48, 3, RoomId::Studio),
    Move::new(56, 11, RoomId::Garden),
];

pub fn first_talks() -> Vec<Talk> {
    vec![
        Talk::new(
            1,
            RoomId::Studio,
            "Noor Halabi",
            "The pins read well at small sizes now",
        ),
        Talk::new(
            2,
            RoomId::Studio,
            "Teo Marchetti",
            "Can you try them on the dark map",
        ),
        Talk::new(
            3,
            RoomId::Atlas,
            "Mara Delacroix",
            "Two points left, then we are done",
        ),
        Talk::new(
            4,
            RoomId::Kitchen,
            "Pia Nakagawa",
            "There is cake next to the sink",
        ),
    ]
}
