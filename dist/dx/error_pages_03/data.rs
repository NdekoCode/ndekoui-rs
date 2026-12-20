#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ServiceStatus {
    Paused,
    ReadOnly,
    Working,
}

pub struct AffectedService {
    pub name: &'static str,
    pub note: &'static str,
    pub status: ServiceStatus,
}

pub struct Site {
    pub name: &'static str,
    pub home_href: &'static str,
    pub status_href: &'static str,
}

/// The planned maintenance, and how long it had run when the page loaded.
pub struct MaintenanceWindow {
    pub planned_ms: f64,
    pub started_before_load_ms: f64,
}

pub const SITE: Site = Site {
    name: "Quayside",
    home_href: "#",
    status_href: "https://status.quayside.example",
};

const MINUTE_MS: f64 = 60_000.0;

pub const WINDOW: MaintenanceWindow = MaintenanceWindow {
    planned_ms: 45.0 * MINUTE_MS,
    started_before_load_ms: 6.0 * MINUTE_MS + 48_000.0,
};

pub const SERVICES: &[AffectedService] = &[
    AffectedService {
        name: "Online booking",
        note: "Patients see this page and can still call the clinic",
        status: ServiceStatus::Paused,
    },
    AffectedService {
        name: "Clinic calendars",
        note: "Open to read while every appointment is copied",
        status: ServiceStatus::ReadOnly,
    },
    AffectedService {
        name: "Appointment reminders",
        note: "Texts and emails go out on time",
        status: ServiceStatus::Working,
    },
    AffectedService {
        name: "Card payments at the desk",
        note: "Card readers work as usual",
        status: ServiceStatus::Working,
    },
];
