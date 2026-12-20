/// Where a person stands in the workspace.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Presence {
    Tracking,
    Online,
    Away,
    Offline,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Person {
    pub id: &'static str,
    pub name: &'static str,
    pub email: &'static str,
    pub title: &'static str,
    pub presence: Presence,
}

pub const PEOPLE: [Person; 7] = [
    Person {
        id: "amara",
        name: "Amara Okafor",
        email: "amara@lattice.example",
        title: "Product designer",
        presence: Presence::Tracking,
    },
    Person {
        id: "lucas",
        name: "Lucas Moreau",
        email: "lucas@lattice.example",
        title: "Engineering lead",
        presence: Presence::Online,
    },
    Person {
        id: "priya",
        name: "Priya Raman",
        email: "priya@lattice.example",
        title: "Frontend engineer",
        presence: Presence::Online,
    },
    Person {
        id: "mateo",
        name: "Mateo Silva",
        email: "mateo@lattice.example",
        title: "Backend engineer",
        presence: Presence::Away,
    },
    Person {
        id: "hana",
        name: "Hana Kobayashi",
        email: "hana@lattice.example",
        title: "Product manager",
        presence: Presence::Tracking,
    },
    Person {
        id: "jonas",
        name: "Jonas Weber",
        email: "jonas@lattice.example",
        title: "QA engineer",
        presence: Presence::Offline,
    },
    Person {
        id: "zola",
        name: "Zola Mbeki",
        email: "zola@lattice.example",
        title: "Content designer",
        presence: Presence::Online,
    },
];

pub fn person_by_id(id: &str) -> Option<Person> {
    let mut people = PEOPLE.iter();
    let found = people.find(|person| person.id == id);
    found.copied()
}

/// The known people among `ids`, in the order of `ids`.
pub fn people_by_ids(ids: &[&'static str]) -> Vec<Person> {
    let found = ids.iter().filter_map(|id| person_by_id(id));
    found.collect()
}

pub fn first_name_of(person: &Person) -> &'static str {
    let mut words = person.name.split(' ');
    let first_word = words.next();
    first_word.unwrap_or(person.name)
}
