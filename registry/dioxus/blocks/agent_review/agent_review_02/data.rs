use crate::components::lib::agent_run::SeriesSlot;

/// The pull request under review.
pub struct PullRequest {
    pub title: &'static str,
    pub file: &'static str,
    pub commit: &'static str,
}

pub const PULL_REQUEST: PullRequest = PullRequest {
    title: "Compute the average order value",
    file: "lib/orders/average.ts",
    commit: "a1b2c3d",
};

/// The agent that replies on the threads.
pub struct Coder {
    pub name: &'static str,
    pub series: SeriesSlot,
}

pub const CODER: Coder = Coder {
    name: "Coder",
    series: SeriesSlot::Five,
};

pub const REVIEWER_NAME: &str = "Lena Brandt";

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum LineKind {
    Same,
    Added,
    Removed,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct DiffLine {
    pub key: &'static str,
    pub kind: LineKind,
    pub text: &'static str,
}

/// The line the demonstration comments on, and the one the suggestion
/// rewrites.
pub const TARGET_LINE: &str = "divide";

pub const OLD_THREAD_LINE: &str = "loop";

const BEFORE_TARGET: [DiffLine; 3] = [
    DiffLine {
        key: "signature",
        kind: LineKind::Same,
        text: "export function averageOrderValue(orders: Order[]) {",
    },
    DiffLine {
        key: "old-return",
        kind: LineKind::Removed,
        text: "  return totalOf(orders);",
    },
    DiffLine {
        key: "total",
        kind: LineKind::Added,
        text: "  const total = totalOf(orders);",
    },
];

const TARGET: DiffLine = DiffLine {
    key: TARGET_LINE,
    kind: LineKind::Added,
    text: "  return total / orders.length;",
};

const AFTER_TARGET: [DiffLine; 9] = [
    DiffLine {
        key: "close",
        kind: LineKind::Same,
        text: "}",
    },
    DiffLine {
        key: "blank",
        kind: LineKind::Same,
        text: "",
    },
    DiffLine {
        key: "total-signature",
        kind: LineKind::Same,
        text: "export function totalOf(orders: Order[]) {",
    },
    DiffLine {
        key: "let",
        kind: LineKind::Same,
        text: "  let total = 0;",
    },
    DiffLine {
        key: OLD_THREAD_LINE,
        kind: LineKind::Same,
        text: "  for (const order of orders) {",
    },
    DiffLine {
        key: "add",
        kind: LineKind::Same,
        text: "    total += order.amountCents;",
    },
    DiffLine {
        key: "loop-close",
        kind: LineKind::Same,
        text: "  }",
    },
    DiffLine {
        key: "return-total",
        kind: LineKind::Same,
        text: "  return total;",
    },
    DiffLine {
        key: "total-close",
        kind: LineKind::Same,
        text: "}",
    },
];

const GUARD_LINES: [DiffLine; 3] = [
    DiffLine {
        key: "guard",
        kind: LineKind::Added,
        text: "  if (orders.length === 0) {",
    },
    DiffLine {
        key: "guard-return",
        kind: LineKind::Added,
        text: "    return 0;",
    },
    DiffLine {
        key: "guard-close",
        kind: LineKind::Added,
        text: "  }",
    },
];

/// Whether `key` is one of the lines the suggestion adds.
pub fn is_guard_key(key: &str) -> bool {
    GUARD_LINES.iter().any(|line| line.key == key)
}

pub fn file_lines_of(has_guard: bool) -> Vec<DiffLine> {
    let mut lines = BEFORE_TARGET.to_vec();
    if has_guard {
        lines.extend(GUARD_LINES);
    }
    lines.push(TARGET);
    lines.extend(AFTER_TARGET);
    lines
}

/// The change the agent proposes, as its own small diff.
pub const SUGGESTION: [DiffLine; 4] = [
    GUARD_LINES[0],
    GUARD_LINES[1],
    GUARD_LINES[2],
    DiffLine {
        kind: LineKind::Same,
        ..TARGET
    },
];

pub const DEMO_COMMENT: &str = "This should handle an empty list";

pub const SUGGESTION_REPLY: &str = "Right: with no orders this divides by zero and returns NaN. Returning 0 keeps the dashboard readable.";

pub const NOTE_REPLY: &str =
    "Noted. I have no change to suggest on this line, tell me what you would like instead.";

pub const OLD_COMMENT: &str = "Could this be a reduce?";

pub const OLD_REPLY: &str =
    "A loop reads plainer here and matches the rest of the file, so I kept it.";

/// A line of the file with its numbers before and after the change.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct NumberedLine {
    pub line: DiffLine,
    pub old_number: Option<u32>,
    pub new_number: Option<u32>,
}

/// The file's diff starts at line 12 on both sides.
const FIRST_NUMBER: u32 = 11;

pub fn numbered(lines: &[DiffLine]) -> Vec<NumberedLine> {
    let mut result = Vec::new();
    let mut old_number = FIRST_NUMBER;
    let mut new_number = FIRST_NUMBER;
    for line in lines {
        if line.kind == LineKind::Removed {
            old_number += 1;
            result.push(NumberedLine {
                line: *line,
                old_number: Some(old_number),
                new_number: None,
            });
            continue;
        }
        if line.kind == LineKind::Added {
            new_number += 1;
            result.push(NumberedLine {
                line: *line,
                old_number: None,
                new_number: Some(new_number),
            });
            continue;
        }
        old_number += 1;
        new_number += 1;
        result.push(NumberedLine {
            line: *line,
            old_number: Some(old_number),
            new_number: Some(new_number),
        });
    }
    result
}

pub fn count_of_kind(lines: &[DiffLine], kind: LineKind) -> usize {
    lines.iter().filter(|line| line.kind == kind).count()
}
