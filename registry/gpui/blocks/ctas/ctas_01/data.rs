#[derive(Clone)]
pub struct Band {
    pub title: &'static str,
    pub description: &'static str,
    pub action: &'static str,
}

pub const BAND: Band = Band {
    title: "Bring Monday’s plan onto one board",
    description: "Import cards from a spreadsheet or start from a template. Your first board stays free for as long as you use it.",
    action: "Create your first board",
};
