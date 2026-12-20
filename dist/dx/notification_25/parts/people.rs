/// Someone who sends notifications.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Person {
    pub id: &'static str,
    pub name: &'static str,
}

/// The people the notifications come from.
pub struct People {
    pub amara: Person,
    pub leo: Person,
    pub sana: Person,
    pub tomas: Person,
    pub mei: Person,
    pub jonas: Person,
}

pub const PEOPLE: People = People {
    amara: Person {
        id: "amara",
        name: "Amara Okafor",
    },
    leo: Person {
        id: "leo",
        name: "Léo Martin",
    },
    sana: Person {
        id: "sana",
        name: "Sana Iqbal",
    },
    tomas: Person {
        id: "tomas",
        name: "Tomás Rivera",
    },
    mei: Person {
        id: "mei",
        name: "Mei Lin",
    },
    jonas: Person {
        id: "jonas",
        name: "Jonas Weber",
    },
};

pub fn first_name_of(person: &Person) -> &'static str {
    let first_name = person.name.split(' ').next();
    first_name.unwrap_or_default()
}
