use super::data::{PEOPLE, Person};

pub fn person_of(person_id: &str) -> &'static Person {
    let found = PEOPLE.iter().find(|person| person.id == person_id);
    let Some(found) = found else {
        return &PEOPLE[0];
    };
    found
}
