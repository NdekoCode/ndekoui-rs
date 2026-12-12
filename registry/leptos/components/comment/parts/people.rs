/// Someone on the team.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Person {
    pub id: &'static str,
    pub name: &'static str,
    pub first_name: &'static str,
}

pub const CURRENT_USER_ID: &str = "amara";

pub const PEOPLE: [Person; 6] = [
    Person {
        id: "amara",
        name: "Amara Okafor",
        first_name: "Amara",
    },
    Person {
        id: "leo",
        name: "Léo Martin",
        first_name: "Léo",
    },
    Person {
        id: "sana",
        name: "Sana Iqbal",
        first_name: "Sana",
    },
    Person {
        id: "tomas",
        name: "Tomás Rivera",
        first_name: "Tomás",
    },
    Person {
        id: "mei",
        name: "Mei Lin",
        first_name: "Mei",
    },
    Person {
        id: "jonah",
        name: "Jonah Brandt",
        first_name: "Jonah",
    },
];

pub fn person_of(id: &str) -> Person {
    let mut candidates = PEOPLE.iter();
    let found = candidates.find(|person| person.id == id);
    found.copied().unwrap_or(PEOPLE[0])
}

pub fn is_current_user(id: &str) -> bool {
    id == CURRENT_USER_ID
}

pub fn actor_name_of(id: &str) -> &'static str {
    if is_current_user(id) {
        return "You";
    }
    person_of(id).name
}

pub fn current_user() -> Person {
    person_of(CURRENT_USER_ID)
}
