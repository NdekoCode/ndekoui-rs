use super::data::{PEOPLE, Person};

/// The person with this id, or the first person when none has it.
pub fn person_of(person_id: &str) -> &'static Person {
    let found = PEOPLE.iter().find(|person| person.id == person_id);
    let Some(found) = found else {
        return &PEOPLE[0];
    };
    found
}
