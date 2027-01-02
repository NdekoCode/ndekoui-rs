use super::model::{Author, Block, BlockKind, Chat, Document, Turn};

pub const APP_NAME: &str = "Draftmill";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Project {
    pub name: &'static str,
    pub other_title: &'static str,
    pub steps: [&'static str; 3],
}

pub static PROJECTS: [Project; 3] = [
    Project {
        name: "Harbour museum relaunch",
        other_title: "A museum you can hear from the quay",
        steps: [
            "Confirm the opening weekend with the harbour office",
            "Record the three foghorn stories before the end of January",
            "Print the floor plan at A2 for the entrance",
        ],
    },
    Project {
        name: "Winter menu",
        other_title: "Six plates for cold evenings",
        steps: [
            "Taste the smoked beet broth with the evening team",
            "Ask the mill for a price on forty kilos of rye",
            "Photograph the plates in daylight",
        ],
    },
    Project {
        name: "Field guide app",
        other_title: "Name the bird before it leaves",
        steps: [
            "Test the sound match with ten recordings from the marsh",
            "Write the text shown when there is no signal",
            "Invite five walkers to a first outing",
        ],
    },
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ProjectFile {
    pub id: u32,
    pub project: usize,
    pub name: &'static str,
    pub note: &'static str,
}

pub static FILES: [ProjectFile; 8] = [
    ProjectFile {
        id: 1,
        project: 0,
        name: "visitor-interviews.txt",
        note: "14 interviews, 38 KB",
    },
    ProjectFile {
        id: 2,
        project: 0,
        name: "floor-plan-v4.pdf",
        note: "2 pages, 1.1 MB",
    },
    ProjectFile {
        id: 3,
        project: 0,
        name: "budget-relaunch.csv",
        note: "62 rows, 9 KB",
    },
    ProjectFile {
        id: 4,
        project: 1,
        name: "supplier-prices.csv",
        note: "118 rows, 16 KB",
    },
    ProjectFile {
        id: 5,
        project: 1,
        name: "last-winter-notes.txt",
        note: "6 pages, 21 KB",
    },
    ProjectFile {
        id: 6,
        project: 2,
        name: "species-list.csv",
        note: "240 rows, 44 KB",
    },
    ProjectFile {
        id: 7,
        project: 2,
        name: "outing-notes.txt",
        note: "9 pages, 30 KB",
    },
    ProjectFile {
        id: 8,
        project: 2,
        name: "screens-sketch.pdf",
        note: "7 pages, 3.2 MB",
    },
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Model {
    pub id: &'static str,
    pub name: &'static str,
    pub note: &'static str,
    pub words_per_beat: usize,
}

pub static MODELS: [Model; 3] = [
    Model {
        id: "ostrel-large",
        name: "Ostrel Large",
        note: "Careful with long documents",
        words_per_beat: 1,
    },
    Model {
        id: "ostrel-quick",
        name: "Ostrel Quick",
        note: "Fast answers and small edits",
        words_per_beat: 3,
    },
    Model {
        id: "ferrule-reason",
        name: "Ferrule Reason",
        note: "Plans before it writes",
        words_per_beat: 2,
    },
];

pub static SUGGESTIONS: [&str; 3] = [
    "Make it shorter",
    "Add a checklist of next steps",
    "Suggest another title",
];

fn heading(text: &str) -> Block {
    Block {
        kind: BlockKind::Heading,
        text: text.to_string(),
    }
}

fn text(text: &str) -> Block {
    Block {
        kind: BlockKind::Text,
        text: text.to_string(),
    }
}

fn document(project: usize, blocks: Vec<Block>) -> Document {
    Document {
        project,
        versions: vec![blocks],
        place: 0,
    }
}

pub fn starting_documents() -> Vec<Document> {
    vec![
        document(
            0,
            vec![
                heading("The harbour museum opens again in spring"),
                text(
                    "After two winters of repairs, the old customs house is ready for visitors. The new rooms follow the path of a single crate, from the ship to the shop.",
                ),
                heading("What visitors asked for"),
                text(
                    "People told us they wanted fewer panels and more voices. Every room now has one story you listen to, told by someone who worked on the quay.",
                ),
                text(
                    "Families asked for a place to sit. The rope loft has benches, a low table and a window over the water.",
                ),
                heading("The opening weekend"),
                text(
                    "Doors open on a Saturday at ten. Entry is free for the first two days, and the ferry stops at the museum pier every half hour.",
                ),
            ],
        ),
        document(
            1,
            vec![
                heading("Winter menu, first draft"),
                text(
                    "Six plates, all cooked on the stove or in the bread oven. The list stays short so the kitchen can change one plate a week.",
                ),
                heading("What we keep from last winter"),
                text(
                    "The smoked beet broth sold out on most evenings. We keep it, with rye crumbs in place of the cream.",
                ),
            ],
        ),
        document(
            2,
            vec![
                heading("Field guide, what the first version does"),
                text(
                    "You point the phone at a sound and the guide proposes three birds. Each one comes with a drawing and the call to compare.",
                ),
                heading("When there is no signal"),
                text(
                    "The marsh has almost no coverage. The guide keeps the 240 local species on the phone and syncs the sightings later.",
                ),
            ],
        ),
    ]
}

fn turn(author: Author, words: &str, files: Vec<u32>) -> Turn {
    Turn {
        author,
        text: words.to_string(),
        quote: None,
        files,
        version: None,
    }
}

pub fn starting_chats() -> Vec<Chat> {
    let mut first_answer = turn(
        Author::Model,
        "I wrote a first announcement in the canvas. It opens with the repairs, then uses what visitors said in the interviews, and ends with the opening weekend. The prices were not in your files, so I left them out.",
        Vec::new(),
    );
    first_answer.version = Some(1);
    vec![
        Chat {
            id: 1,
            project: 0,
            title: "Relaunch announcement".to_string(),
            turns: vec![
                turn(
                    Author::Person,
                    "Write the announcement for the reopening. Use the interviews, and keep it warm but plain.",
                    vec![1],
                ),
                first_answer,
            ],
        },
        Chat {
            id: 2,
            project: 0,
            title: "Budget questions".to_string(),
            turns: vec![
                turn(
                    Author::Person,
                    "Which line grew the most since the last plan?",
                    vec![3],
                ),
                turn(
                    Author::Model,
                    "Sound equipment. It went from 6 to 11 of the 62 lines, because every room now has a listening point.",
                    Vec::new(),
                ),
            ],
        },
        Chat {
            id: 3,
            project: 1,
            title: "Six plates".to_string(),
            turns: vec![
                turn(
                    Author::Person,
                    "Draft the winter menu note for the team.",
                    vec![5],
                ),
                turn(
                    Author::Model,
                    "The note is in the canvas. I kept the beet broth because last winter's notes mention it on most evenings.",
                    Vec::new(),
                ),
            ],
        },
        Chat {
            id: 4,
            project: 2,
            title: "First version scope".to_string(),
            turns: vec![
                turn(
                    Author::Person,
                    "Describe the first version in one page.",
                    vec![6, 7],
                ),
                turn(
                    Author::Model,
                    "Done, in the canvas. The outing notes mention lost signal nine times, so it has its own section.",
                    Vec::new(),
                ),
            ],
        },
    ]
}
