//! The invented people of the card demos. The same person keeps the same
//! picture on every card.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Person {
    pub id: &'static str,
    pub name: &'static str,
    pub role: &'static str,
    pub company: &'static str,
}

pub const AMARA: Person = Person {
    id: "amara",
    name: "Amara Diallo",
    role: "Product lead",
    company: "Halden Works",
};

pub const JONAS: Person = Person {
    id: "jonas",
    name: "Jonas Weber",
    role: "Staff engineer",
    company: "Brightwater",
};

pub const MEI: Person = Person {
    id: "mei",
    name: "Mei Tanaka",
    role: "Design director",
    company: "Kiln Studio",
};

pub const RAFAEL: Person = Person {
    id: "rafael",
    name: "Rafael Ortega",
    role: "Head of support",
    company: "Tallyard",
};

pub const INGRID: Person = Person {
    id: "ingrid",
    name: "Ingrid Solheim",
    role: "Finance manager",
    company: "Quillhouse",
};
