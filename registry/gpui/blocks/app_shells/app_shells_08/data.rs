use super::model::Page;

#[derive(Debug, PartialEq, Eq, Clone)]
pub struct Entry {
    pub page: Page,
    pub title: &'static str,
    pub hint: &'static str,
    pub meta: &'static str,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Workspace {
    pub id: &'static str,
    pub name: &'static str,
    pub plan: &'static str,
    pub rooms: &'static [&'static str],
    pub entries: &'static [Entry],
}

const fn entry(page: Page, title: &'static str, hint: &'static str, meta: &'static str) -> Entry {
    Entry {
        page,
        title,
        hint,
        meta,
    }
}

pub static WORKSPACES: [Workspace; 3] = [
    Workspace {
        id: "northlight",
        name: "Northlight Studio",
        plan: "12 people",
        rooms: &[
            "Winter catalog",
            "Gallery site",
            "Type library",
            "Studio shelf",
        ],
        entries: &[
            entry(
                Page::Today,
                "Proof the catalog cover",
                "Winter catalog",
                "10:00",
            ),
            entry(
                Page::Today,
                "Call with the printer",
                "Winter catalog",
                "11:30",
            ),
            entry(
                Page::Today,
                "Choose the gallery photos",
                "Gallery site",
                "15:00",
            ),
            entry(
                Page::Projects,
                "Winter catalog",
                "Goes to print on 12 January",
                "18 tasks",
            ),
            entry(
                Page::Projects,
                "Gallery site",
                "Second round of drawings",
                "7 tasks",
            ),
            entry(
                Page::Projects,
                "Type library",
                "Paused until February",
                "3 tasks",
            ),
            entry(
                Page::Calendar,
                "Print check",
                "Warehouse, with Odile",
                "Mon 28",
            ),
            entry(Page::Calendar, "Gallery opening", "Everyone", "Thu 31"),
            entry(Page::People, "Odile Brennan", "Print and paper", "Here"),
            entry(Page::People, "Samir Kowal", "Photography", "Away"),
            entry(Page::People, "June Adeyemi", "Layouts", "Here"),
        ],
    },
    Workspace {
        id: "copperline",
        name: "Copperline Events",
        plan: "5 people",
        rooms: &["Harvest dinner", "Rooftop concert"],
        entries: &[
            entry(Page::Today, "Confirm 60 chairs", "Harvest dinner", "9:00"),
            entry(
                Page::Today,
                "Send the stage plan",
                "Rooftop concert",
                "13:00",
            ),
            entry(Page::Projects, "Harvest dinner", "In 9 days", "11 tasks"),
            entry(
                Page::Projects,
                "Rooftop concert",
                "Waiting for a permit",
                "5 tasks",
            ),
            entry(Page::Calendar, "Sound check", "Rooftop concert", "Tue 29"),
            entry(Page::People, "Ines Falk", "Venues", "Here"),
            entry(Page::People, "Theo Marsh", "Stage", "Here"),
        ],
    },
    Workspace {
        id: "own",
        name: "Personal",
        plan: "Only you",
        rooms: &[],
        entries: &[entry(Page::Today, "Water the fern", "Home", "Evening")],
    },
];
