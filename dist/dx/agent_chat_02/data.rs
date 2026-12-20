pub const FILE_NAME: &str = "hero-section.tsx";

pub const FIRST_PROMPT: &str = "Write a hero section for Tallis, our invoicing app";

pub const SECOND_PROMPT: &str = "Add a second button for the demo and say how long setup takes";

pub const FIRST_REPLY: &str =
    "Here is a first version: a title, one line of support and the main action.";

pub const SECOND_REPLY: &str =
    "Revised. The lead now says how long setup takes and a second button opens the demo.";

/// A line of code. Its key is stable across versions, so a line that did
/// not change keeps its place when a revision lands.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CodeLine {
    pub key: &'static str,
    pub text: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum DiffKind {
    Same,
    Added,
    Removed,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DiffLine {
    pub line: CodeLine,
    pub kind: DiffKind,
}

const OPENING: [CodeLine; 7] = [
    CodeLine {
        key: "fn",
        text: "export function Hero() {",
    },
    CodeLine {
        key: "return",
        text: "  return (",
    },
    CodeLine {
        key: "section",
        text: "    <section className='mx-auto max-w-3xl py-24 text-center'>",
    },
    CodeLine {
        key: "h1",
        text: "      <h1 className='text-4xl font-semibold'>",
    },
    CodeLine {
        key: "title",
        text: "        Invoices that chase themselves",
    },
    CodeLine {
        key: "h1-end",
        text: "      </h1>",
    },
    CodeLine {
        key: "p",
        text: "      <p className='text-muted-foreground mt-4'>",
    },
];

const LEAD_V1: CodeLine = CodeLine {
    key: "lead-v1",
    text: "        Tallis sends, reminds and reconciles.",
};

const LEAD_V2: [CodeLine; 2] = [
    CodeLine {
        key: "lead-v2",
        text: "        Tallis sends, reminds and reconciles.",
    },
    CodeLine {
        key: "lead-setup",
        text: "        Set up in ten minutes.",
    },
];

const MIDDLE: [CodeLine; 3] = [
    CodeLine {
        key: "p-end",
        text: "      </p>",
    },
    CodeLine {
        key: "actions",
        text: "      <div className='mt-8 flex justify-center gap-3'>",
    },
    CodeLine {
        key: "start",
        text: "        <Button>Start free</Button>",
    },
];

const DEMO_BUTTON: CodeLine = CodeLine {
    key: "demo",
    text: "        <Button variant='outline'>Watch the demo</Button>",
};

const CLOSING: [CodeLine; 4] = [
    CodeLine {
        key: "actions-end",
        text: "      </div>",
    },
    CodeLine {
        key: "section-end",
        text: "    </section>",
    },
    CodeLine {
        key: "return-end",
        text: "  );",
    },
    CodeLine {
        key: "fn-end",
        text: "}",
    },
];

/// The lines of version 1 or 2.
pub fn lines_of(version: u8) -> Vec<CodeLine> {
    if version == 2 {
        let parts: [&[CodeLine]; 5] = [&OPENING, &LEAD_V2, &MIDDLE, &[DEMO_BUTTON], &CLOSING];
        return parts.concat();
    }
    let parts: [&[CodeLine]; 4] = [&OPENING, &[LEAD_V1], &MIDDLE, &CLOSING];
    parts.concat()
}

fn marked(lines: &[CodeLine], kind: DiffKind) -> Vec<DiffLine> {
    let marked = lines.iter().map(|line| DiffLine { line: *line, kind });
    marked.collect()
}

/// What the revision changed, line by line.
pub fn changes() -> Vec<DiffLine> {
    let parts = [
        marked(&OPENING, DiffKind::Same),
        marked(&[LEAD_V1], DiffKind::Removed),
        marked(&LEAD_V2, DiffKind::Added),
        marked(&MIDDLE, DiffKind::Same),
        marked(&[DEMO_BUTTON], DiffKind::Added),
        marked(&CLOSING, DiffKind::Same),
    ];
    parts.concat()
}

/// The code of `lines`, as the copy button gives it.
pub fn source_of(lines: &[CodeLine]) -> String {
    let texts = lines.iter().map(|line| line.text);
    let texts: Vec<&str> = texts.collect();
    texts.join("\n")
}
