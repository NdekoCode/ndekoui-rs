use super::model::{Lesson, Note, Question, SceneKind};

const fn question(
    text: &'static str,
    choices: [&'static str; 3],
    right: usize,
    why: &'static str,
) -> Question {
    Question {
        text,
        choices,
        right,
        why,
    }
}

pub const LESSONS: [Lesson; 6] = [
    Lesson {
        title: "Finding the grain",
        about: "Paper bends more easily one way. Fold along it and the page lies flat.",
        scene: SceneKind::Fold,
        duration: 48_000.0,
        lines: [
            "Hold the sheet by two edges",
            "Bend it one way, then the other",
            "The soft bend follows the grain",
            "Mark it with a small pencil line",
        ],
        questions: [
            question(
                "Which bend follows the grain?",
                ["The stiff one", "The soft one", "Both the same"],
                1,
                "Fibres lie along the soft bend, so they resist less.",
            ),
            question(
                "Where should the spine run?",
                ["Along the grain", "Across the grain", "It does not matter"],
                0,
                "Pages turn softly when the spine runs with the fibres.",
            ),
        ],
    },
    Lesson {
        title: "Folding a section",
        about: "4 sheets folded together make a section of 16 pages.",
        scene: SceneKind::Fold,
        duration: 56_000.0,
        lines: [
            "Line up the 4 sheets",
            "Bring the right edge to the left",
            "Hold the corner before you press",
            "Run the bone folder down the crease",
        ],
        questions: [
            question(
                "How many pages do 4 folded sheets give?",
                ["8 pages", "12 pages", "16 pages"],
                2,
                "Each folded sheet has 2 leaves, and a leaf has 2 sides.",
            ),
            question(
                "What do you hold before pressing?",
                ["The corner", "The crease", "The spine"],
                0,
                "The corner sets the angle. The crease follows from it.",
            ),
        ],
    },
    Lesson {
        title: "Piercing the spine",
        about: "Three holes in the fold, made from the inside out.",
        scene: SceneKind::Pierce,
        duration: 44_000.0,
        lines: [
            "Open the section in the middle",
            "Lay the guide in the fold",
            "Pierce the centre first",
            "Then one hole on each side",
        ],
        questions: [
            question(
                "From which side do you pierce?",
                ["From the inside", "From the outside", "From the top edge"],
                0,
                "From the inside you see the fold, so the hole lands on it.",
            ),
            question(
                "Which hole comes first?",
                ["The top one", "The centre one", "The bottom one"],
                1,
                "The centre hole pins the sheets while you make the others.",
            ),
        ],
    },
    Lesson {
        title: "Three hole stitch",
        about: "One thread, one knot, and a booklet that opens flat.",
        scene: SceneKind::Stitch,
        duration: 72_000.0,
        lines: [
            "Go in through the centre hole",
            "Come out at the top",
            "Pass the centre and go in at the bottom",
            "Tie the knot over the long stitch",
        ],
        questions: [
            question(
                "Where does the needle start?",
                ["Top hole", "Centre hole", "Bottom hole"],
                1,
                "Starting in the centre puts the knot there too.",
            ),
            question(
                "What goes under the knot?",
                ["The long stitch", "The cover", "Nothing"],
                0,
                "Trapping the long stitch keeps the thread tight.",
            ),
        ],
    },
    Lesson {
        title: "A cover from card",
        about: "Cut it 3 millimetres larger than the pages, then score the spine.",
        scene: SceneKind::Fold,
        duration: 52_000.0,
        lines: [
            "Measure the sewn pages",
            "Add 3 millimetres on 3 sides",
            "Score the card, do not cut it",
            "Fold away from the scored line",
        ],
        questions: [
            question(
                "How much larger is the cover?",
                ["1 millimetre", "3 millimetres", "10 millimetres"],
                1,
                "3 millimetres protect the pages without catching.",
            ),
            question(
                "What does scoring do?",
                ["Cuts the card", "Prepares the fold", "Marks the title"],
                1,
                "A score crushes the card in a line, so it folds cleanly.",
            ),
        ],
    },
    Lesson {
        title: "Pressing the book",
        about: "Weight and one night of patience do the rest.",
        scene: SceneKind::Press,
        duration: 40_000.0,
        lines: [
            "Put the book between 2 boards",
            "Slip in a sheet of clean paper",
            "Add weight in the middle",
            "Leave it until the morning",
        ],
        questions: [
            question(
                "Where does the weight go?",
                ["On the spine", "In the middle", "On a corner"],
                1,
                "In the middle it spreads evenly through the board.",
            ),
            question(
                "How long does it stay?",
                ["1 minute", "1 hour", "One night"],
                2,
                "Paper needs hours to settle into its new shape.",
            ),
        ],
    },
];

pub fn first_notes() -> Vec<Note> {
    vec![
        Note::new(1, 2, 12_000.0, "Use the old phone book as a base"),
        Note::new(2, 2, 27_000.0, "Centre first, it stops the sheets sliding"),
        Note::new(3, 1, 31_000.0, "Corner, hold, then press"),
    ]
}
