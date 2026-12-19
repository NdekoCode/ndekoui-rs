#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Speaker {
    Person,
    Assistant,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TranscriptLine {
    pub id: &'static str,
    pub speaker: Speaker,
    pub text: &'static str,
}

pub const CALL_TITLE: &str = "Tallis launch plan";

pub static TRANSCRIPT: [TranscriptLine; 6] = [
    TranscriptLine {
        id: "l1",
        speaker: Speaker::Person,
        text: "Let us plan the Tallis launch. The pricing page goes live on the 14th.",
    },
    TranscriptLine {
        id: "l2",
        speaker: Speaker::Assistant,
        text: "Noted. Who writes the announcement?",
    },
    TranscriptLine {
        id: "l3",
        speaker: Speaker::Person,
        text: "Maren drafts it by Friday. And book the launch review with the team.",
    },
    TranscriptLine {
        id: "l4",
        speaker: Speaker::Assistant,
        text: "Booked for Tuesday at 10. Should I send the agenda to everyone?",
    },
    TranscriptLine {
        id: "l5",
        speaker: Speaker::Person,
        text: "Yes, send it. Legal still has to check the new terms.",
    },
    TranscriptLine {
        id: "l6",
        speaker: Speaker::Assistant,
        text: "Agenda sent. I added the legal review as a to-do for Jonas.",
    },
];

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Note {
    pub id: &'static str,
    pub text: &'static str,
}

pub static NOTES: [Note; 3] = [
    Note {
        id: "n1",
        text: "The pricing page goes live on 14 May",
    },
    Note {
        id: "n2",
        text: "Launch review on Tuesday 13 May at 10:00",
    },
    Note {
        id: "n3",
        text: "Legal has to check the new terms before launch",
    },
];

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Owner {
    pub name: &'static str,
    pub is_assistant: bool,
}

const MAREN: Owner = Owner {
    name: "Maren Holt",
    is_assistant: false,
};

const JONAS: Owner = Owner {
    name: "Jonas Weber",
    is_assistant: false,
};

const ASSISTANT: Owner = Owner {
    name: "Assistant",
    is_assistant: true,
};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Todo {
    pub id: &'static str,
    pub text: &'static str,
    pub owner: Owner,
    pub due: &'static str,
}

pub static TODOS: [Todo; 4] = [
    Todo {
        id: "t1",
        text: "Draft the announcement",
        owner: MAREN,
        due: "Fri 9 May",
    },
    Todo {
        id: "t2",
        text: "Book the launch review",
        owner: ASSISTANT,
        due: "Today",
    },
    Todo {
        id: "t3",
        text: "Send the agenda to the team",
        owner: ASSISTANT,
        due: "Today",
    },
    Todo {
        id: "t4",
        text: "Ask legal to review the terms",
        owner: JONAS,
        due: "Mon 12 May",
    },
];

fn note_line_of(note: &Note) -> String {
    format!("- {}", note.text)
}

fn todo_line_of(todo: &Todo) -> String {
    format!("- {} ({}, {})", todo.text, todo.owner.name, todo.due)
}

/// The notes and to-dos as plain text, for the clipboard.
pub fn summary_text_of(notes: &[Note], todos: &[Todo]) -> String {
    let note_lines = notes.iter().map(note_line_of);
    let todo_lines = todos.iter().map(todo_line_of);
    let mut lines = vec![CALL_TITLE.to_string(), String::new(), "Notes".to_string()];
    lines.extend(note_lines);
    lines.push(String::new());
    lines.push("To-dos".to_string());
    lines.extend(todo_lines);
    lines.join("\n")
}
