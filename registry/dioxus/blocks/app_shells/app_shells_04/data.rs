use super::model::View;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Record {
    pub id: u32,
    pub title: &'static str,
    pub person: &'static str,
    pub time: &'static str,
    pub view: View,
}

impl Record {
    fn new(
        id: u32,
        view: View,
        title: &'static str,
        person: &'static str,
        time: &'static str,
    ) -> Self {
        Self {
            id,
            title,
            person,
            time,
            view,
        }
    }

    pub fn matches(&self, wanted: &str) -> bool {
        let title = self.title.to_lowercase();
        let person = self.person.to_lowercase();
        title.contains(wanted) || person.contains(wanted)
    }
}

pub const TEAM: &str = "Pinecrest Desk";

pub fn first_records() -> Vec<Record> {
    vec![
        Record::new(
            1,
            View::Unassigned,
            "The export stops at row 500",
            "Noor Halabi",
            "9:42",
        ),
        Record::new(
            2,
            View::Unassigned,
            "Can two people share a seat",
            "Teo Marchetti",
            "9:15",
        ),
        Record::new(
            3,
            View::Unassigned,
            "Invoice sent to an old address",
            "Ines Okafor",
            "8:58",
        ),
        Record::new(
            4,
            View::Unassigned,
            "Dark mode on the printed report",
            "Joss Lindqvist",
            "Tue",
        ),
        Record::new(
            5,
            View::Mine,
            "Moving 12 projects to a new team",
            "Mara Delacroix",
            "9:30",
        ),
        Record::new(6, View::Mine, "Webhook answers twice", "Kofi Brandt", "Tue"),
        Record::new(
            7,
            View::Waiting,
            "Asked for the browser version",
            "Lena Sorokin",
            "Mon",
        ),
        Record::new(
            8,
            View::Waiting,
            "Sent the steps to reset a key",
            "Ravi Castellan",
            "Mon",
        ),
        Record::new(
            9,
            View::Solved,
            "Language of the weekly email",
            "Pia Nakagawa",
            "Fri",
        ),
        Record::new(
            10,
            View::Active,
            "Lumen Bakery, 14 seats",
            "Noor Halabi",
            "Since March",
        ),
        Record::new(
            11,
            View::Active,
            "Fieldnote Press, 8 seats",
            "Kofi Brandt",
            "Since June",
        ),
        Record::new(
            12,
            View::Active,
            "Oster Cycles, 31 seats",
            "Mara Delacroix",
            "Since May",
        ),
        Record::new(
            13,
            View::Trials,
            "Quill and Reed, 3 seats",
            "Teo Marchetti",
            "6 days left",
        ),
        Record::new(
            14,
            View::Trials,
            "Saltmarsh Studio, 5 seats",
            "Pia Nakagawa",
            "2 days left",
        ),
        Record::new(
            15,
            View::Renewals,
            "Harrow Gardens, 9 seats",
            "Ines Okafor",
            "4 January",
        ),
        Record::new(
            16,
            View::Weekly,
            "Time to a first answer",
            "Sent to 6 people",
            "Monday",
        ),
        Record::new(
            17,
            View::Weekly,
            "Questions by topic",
            "Sent to 4 people",
            "Monday",
        ),
        Record::new(
            18,
            View::Monthly,
            "What people ask most",
            "Sent to 11 people",
            "1 December",
        ),
    ]
}
