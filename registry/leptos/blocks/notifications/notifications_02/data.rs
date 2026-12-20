pub const TEAM_NAME: &str = "Mossline Web";

pub const INVITE_EMAIL: &str = "sana@example.com";

pub const REPORT_NAME: &str = "October report";

pub const REPORT_RECIPIENT: &str = "amara@example.com";

pub const EXPORT_DURATION_MS: u64 = 1800;

pub const ESTIMATE_VALUE: &str = "2h 30m";

/// A task of the board, by its key and its title.
pub struct ArchivableTask {
    pub key: &'static str,
    pub title: &'static str,
}

pub const ARCHIVABLE_TASK: ArchivableTask = ArchivableTask {
    key: "MOS-148",
    title: "Booking calendar skips the first week on Safari",
};
