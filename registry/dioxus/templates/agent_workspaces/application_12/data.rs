use crate::components::lib::agent_run::SeriesSlot;
use crate::components::lib::brand_logos::BrandSlug;

pub struct Repository {
    pub owner: &'static str,
    pub name: &'static str,
    pub branch: &'static str,
    pub base: &'static str,
}

pub const REPOSITORY: Repository = Repository {
    owner: "Kettlebrook",
    name: "storefront",
    branch: "fix/discount-applied-twice",
    base: "main",
};

pub struct Agent {
    pub name: &'static str,
    pub series: SeriesSlot,
}

pub const CODER: Agent = Agent {
    name: "Coder",
    series: SeriesSlot::Five,
};

pub struct Model {
    pub name: &'static str,
    pub brand: BrandSlug,
}

pub const MODEL: Model = Model {
    name: "Claude Opus",
    brand: BrandSlug::Claude,
};

pub const TASK: &str =
    "The discount code is taken twice at checkout. Fix it and open a pull request.";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FileId {
    Summary,
    Discount,
    Total,
    Test,
}

pub struct RepoFile {
    pub id: FileId,
    pub path: &'static str,
    pub finding: &'static str,
}

pub const FILES: [RepoFile; 4] = [
    RepoFile {
        id: FileId::Summary,
        path: "src/checkout/summary.tsx",
        finding: "Shows the total it is given",
    },
    RepoFile {
        id: FileId::Discount,
        path: "src/cart/discount.ts",
        finding: "Takes a code off an amount",
    },
    RepoFile {
        id: FileId::Total,
        path: "src/cart/total.ts",
        finding: "Takes the code off, then calls discount again",
    },
    RepoFile {
        id: FileId::Test,
        path: "src/cart/total.test.ts",
        finding: "Six tests, none with a code",
    },
];

/// The file where the bug lives: its row is flagged once every file is
/// read.
pub const CAUSE_FILE: FileId = FileId::Total;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LineKind {
    Same,
    Added,
    Removed,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DiffLine {
    pub kind: LineKind,
    pub text: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Hunk {
    pub id: &'static str,
    pub file_id: FileId,
    pub first_line: usize,
    pub lines: &'static [DiffLine],
}

const fn same(text: &'static str) -> DiffLine {
    DiffLine {
        kind: LineKind::Same,
        text,
    }
}

const fn added(text: &'static str) -> DiffLine {
    DiffLine {
        kind: LineKind::Added,
        text,
    }
}

const fn removed(text: &'static str) -> DiffLine {
    DiffLine {
        kind: LineKind::Removed,
        text,
    }
}

/// In the order the agent writes them: the test that fails first, then the
/// fix in two places.
pub const HUNKS: [Hunk; 3] = [
    Hunk {
        id: "test",
        file_id: FileId::Test,
        first_line: 41,
        lines: &[
            same("  });"),
            added("  it('applies a discount code once', () => {"),
            added("    const cart = cartOf([line(48)], 'TEN');"),
            added("    expect(totalOf(cart)).toBe(43.2);"),
            added("  });"),
            same("});"),
        ],
    },
    Hunk {
        id: "import",
        file_id: FileId::Total,
        first_line: 1,
        lines: &[
            removed("import { applyDiscount, discountOf } from './discount';"),
            added("import { applyDiscount } from './discount';"),
            same("import { shippingOf } from './shipping';"),
        ],
    },
    Hunk {
        id: "body",
        file_id: FileId::Total,
        first_line: 14,
        lines: &[
            same("export function totalOf(cart: Cart) {"),
            same("  const subtotal = subtotalOf(cart.lines);"),
            removed("  const discounted = subtotal - discountOf(subtotal, cart.code);"),
            removed("  return applyDiscount(discounted, cart.code) + shippingOf(discounted);"),
            added("  const discounted = applyDiscount(subtotal, cart.code);"),
            added("  return discounted + shippingOf(discounted);"),
            same("}"),
        ],
    },
];

fn count_of_kind(lines: &[DiffLine], kind: LineKind) -> usize {
    let matching = lines.iter().filter(|line| line.kind == kind);
    matching.count()
}

/// The lines a set of hunks adds and removes.
pub struct Changes {
    pub additions: usize,
    pub deletions: usize,
}

pub fn changes_of(hunks: &[Hunk]) -> Changes {
    let mut additions = 0;
    let mut deletions = 0;
    for hunk in hunks {
        additions += count_of_kind(hunk.lines, LineKind::Added);
        deletions += count_of_kind(hunk.lines, LineKind::Removed);
    }
    Changes {
        additions,
        deletions,
    }
}

/// "@@ -14,5 +14,5 @@": where the hunk starts and how many lines it covers
/// before and after.
pub fn header_of(hunk: &Hunk) -> String {
    let changes = changes_of(std::slice::from_ref(hunk));
    let unchanged = count_of_kind(hunk.lines, LineKind::Same);
    let before = unchanged + changes.deletions;
    let after = unchanged + changes.additions;
    let first = hunk.first_line;
    format!("@@ -{first},{before} +{first},{after} @@")
}

pub fn file_of(id: FileId) -> &'static RepoFile {
    let found = FILES.iter().find(|candidate| candidate.id == id);
    found.unwrap_or(&FILES[0])
}

pub const TEST_COUNT: usize = 7;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LogTone {
    Plain,
    Muted,
    Fail,
    Pass,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LogLine {
    pub text: &'static str,
    pub tone: LogTone,
}

const fn log(text: &'static str, tone: LogTone) -> LogLine {
    LogLine { text, tone }
}

pub const FAILING_RUN: &[LogLine] = &[
    log("$ pnpm test cart", LogTone::Muted),
    log(" FAIL  src/cart/total.test.ts", LogTone::Fail),
    log("  ✓ sums the line items", LogTone::Plain),
    log("  ✓ applies the quantity", LogTone::Plain),
    log("  ✓ rounds to two decimals", LogTone::Plain),
    log("  ✓ ignores an empty cart", LogTone::Plain),
    log("  ✓ adds shipping under the threshold", LogTone::Plain),
    log("  ✓ waives shipping above the threshold", LogTone::Plain),
    log("  ✕ applies a discount code once", LogTone::Fail),
    log("      Expected: 43.2", LogTone::Plain),
    log("      Received: 38.88", LogTone::Fail),
    log(" Tests: 1 failed, 6 passed, 7 total", LogTone::Fail),
];

pub const PASSING_RUN: &[LogLine] = &[
    log("$ pnpm test cart", LogTone::Muted),
    log(" PASS  src/cart/total.test.ts", LogTone::Pass),
    log("  ✓ sums the line items", LogTone::Plain),
    log("  ✓ applies the quantity", LogTone::Plain),
    log("  ✓ rounds to two decimals", LogTone::Plain),
    log("  ✓ ignores an empty cart", LogTone::Plain),
    log("  ✓ adds shipping under the threshold", LogTone::Plain),
    log("  ✓ waives shipping above the threshold", LogTone::Plain),
    log("  ✓ applies a discount code once", LogTone::Pass),
    log(" Tests: 7 passed, 7 total", LogTone::Pass),
];

pub struct Order {
    pub item: &'static str,
    pub subtotal: f64,
    pub code: &'static str,
    pub discount: f64,
    pub total_before: f64,
    pub total_after: f64,
}

pub const ORDER: Order = Order {
    item: "Stovetop kettle, 1.7 l",
    subtotal: 48.0,
    code: "TEN",
    discount: 4.8,
    total_before: 38.88,
    total_after: 43.2,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum StepId {
    Read,
    Reproduce,
    Edit,
    Verify,
    Preview,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PanelTab {
    Diff,
    Tests,
    Preview,
}

impl PanelTab {
    /// The tab as React names it, the value of its tab and panel.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Diff => "diff",
            Self::Tests => "tests",
            Self::Preview => "preview",
        }
    }
}

pub struct WorkStep {
    pub id: StepId,
    pub title: &'static str,
    pub detail: &'static str,
    pub done_summary: &'static str,
    pub shown_in_tab: Option<PanelTab>,
    pub tokens: f64,
    pub usd: f64,
}

/// An invented repository, order and costs. The figures are illustrative.
pub const STEPS: [WorkStep; 5] = [
    WorkStep {
        id: StepId::Read,
        title: "Read the cart and the checkout",
        detail: "Four files that touch the total",
        done_summary: "The code is taken off in two places",
        shown_in_tab: None,
        tokens: 6100.0,
        usd: 0.031,
    },
    WorkStep {
        id: StepId::Reproduce,
        title: "Reproduce the bug",
        detail: "A test that takes a code once",
        done_summary: "The new test fails: 38.88 where 43.2 is expected",
        shown_in_tab: Some(PanelTab::Tests),
        tokens: 3900.0,
        usd: 0.027,
    },
    WorkStep {
        id: StepId::Edit,
        title: "Fix total.ts",
        detail: "One subtraction too many",
        done_summary: "Two hunks in one file",
        shown_in_tab: Some(PanelTab::Diff),
        tokens: 4800.0,
        usd: 0.041,
    },
    WorkStep {
        id: StepId::Verify,
        title: "Run the tests",
        detail: "The seven tests of the cart",
        done_summary: "All 7 pass",
        shown_in_tab: Some(PanelTab::Tests),
        tokens: 1200.0,
        usd: 0.008,
    },
    WorkStep {
        id: StepId::Preview,
        title: "Check the page",
        detail: "The order summary at checkout",
        done_summary: "The total reads $43.20",
        shown_in_tab: Some(PanelTab::Preview),
        tokens: 2400.0,
        usd: 0.019,
    },
];

pub fn step_of(id: StepId) -> &'static WorkStep {
    let found = STEPS.iter().find(|candidate| candidate.id == id);
    found.unwrap_or(&STEPS[0])
}

pub const ANSWER: &str = "The code was taken off in totalOf and again inside applyDiscount. I removed the first subtraction, added a test for an order with a code, and all 7 tests pass. The checkout now reads $43.20 for this order.";

pub const PULL_REQUEST_TITLE: &str = "Take a discount code off once";

/// The pull request is number 482.
pub const OPENED_LINE: &str = "Pull request #482 opened. It waits for a review on GitHub";

pub const DECLINED_LINE: &str = "No pull request. The fix stays on its branch until you ask again";

pub const FOLLOW_UP_REPLY: &str =
    "This demonstration plays one scripted run. Replay it to watch it again.";
