use crate::components::lib::brand_logos::BrandSlug;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Files,
    Messages,
    Planning,
}

pub const KINDS: [Kind; 3] = [Kind::Files, Kind::Messages, Kind::Planning];

impl Kind {
    pub fn label(self) -> &'static str {
        match self {
            Self::Files => "Files",
            Self::Messages => "Messages",
            Self::Planning => "Planning",
        }
    }
}

pub const ALL: &str = "All";

#[derive(Debug, PartialEq, Eq)]
pub struct Service {
    pub brand: BrandSlug,
    pub name: &'static str,
    pub kind: Kind,
    pub hint: &'static str,
    pub rights: &'static [&'static str],
}

const fn service(
    brand: BrandSlug,
    name: &'static str,
    kind: Kind,
    hint: &'static str,
    rights: &'static [&'static str],
) -> Service {
    Service {
        brand,
        name,
        kind,
        hint,
        rights,
    }
}

pub static SERVICES: [Service; 8] = [
    service(
        BrandSlug::GoogleDrive,
        "Google Drive",
        Kind::Files,
        "Attach a file without uploading it twice",
        &["Read the files you pick", "Save a copy of your exports"],
    ),
    service(
        BrandSlug::Figma,
        "Figma",
        Kind::Files,
        "Show a drawing inside a task",
        &["Read the drawings you link"],
    ),
    service(
        BrandSlug::Dropbox,
        "Dropbox",
        Kind::Files,
        "Browse a shared folder from a project",
        &["Read the folders you pick"],
    ),
    service(
        BrandSlug::Discord,
        "Discord",
        Kind::Messages,
        "Post the daily summary in a channel",
        &["See the channels", "Post in the channel you pick"],
    ),
    service(
        BrandSlug::Zoom,
        "Zoom",
        Kind::Messages,
        "Start a call from a task",
        &["Create a meeting in your name"],
    ),
    service(
        BrandSlug::Linear,
        "Linear",
        Kind::Planning,
        "Keep a task and an issue in step",
        &["Read the issues", "Change the status of linked issues"],
    ),
    service(
        BrandSlug::GitHub,
        "GitHub",
        Kind::Planning,
        "Move a task when its branch is merged",
        &["Read the branches", "Read the pull requests"],
    ),
    service(
        BrandSlug::GoogleCalendar,
        "Google Calendar",
        Kind::Planning,
        "See due dates next to your meetings",
        &["Read the calendars you pick", "Add the due dates"],
    ),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Health {
    Working,
    Broken,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Account {
    pub name: &'static str,
    pub owner: &'static str,
    pub synced: &'static str,
    pub health: Health,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Hub {
    accounts: Vec<Account>,
    pub query: String,
    pub kind: String,
    pub asked: &'static str,
    pub consent: Option<&'static str>,
    pub working: Option<&'static str>,
    pub leaving: Option<&'static str>,
    pub opened: Option<&'static str>,
    pub spoken: String,
}

const OWNER: &str = "sana@loom.example";

pub fn service_named(name: &str) -> &'static Service {
    let mut services = SERVICES.iter();
    let found = services.find(|service| service.name == name);
    found.unwrap_or(&SERVICES[0])
}

impl Hub {
    pub fn new() -> Self {
        Self {
            accounts: vec![
                Account {
                    name: "Figma",
                    owner: OWNER,
                    synced: "Checked 4 minutes ago",
                    health: Health::Working,
                },
                Account {
                    name: "GitHub",
                    owner: "loom-house",
                    synced: "Stopped yesterday, the access ran out",
                    health: Health::Broken,
                },
            ],
            query: String::new(),
            kind: ALL.to_string(),
            asked: SERVICES[0].name,
            consent: None,
            working: None,
            leaving: None,
            opened: None,
            spoken: String::new(),
        }
    }

    pub fn accounts(&self) -> Vec<Account> {
        self.accounts.clone()
    }

    fn is_connected(&self, name: &str) -> bool {
        self.accounts.iter().any(|account| account.name == name)
    }

    pub fn offered(&self) -> Vec<&'static Service> {
        let wanted = self.query.trim().to_lowercase();
        let services = SERVICES.iter();
        let offered = services.filter(|service| {
            let is_free = !self.is_connected(service.name);
            let is_kind = self.kind == ALL || self.kind == service.kind.label();
            let is_open = is_free && is_kind;
            is_open && service.name.to_lowercase().contains(&wanted)
        });
        offered.collect()
    }

    pub fn clear(&mut self) {
        self.query.clear();
        self.kind = ALL.to_string();
    }

    pub fn ask(&mut self, name: &'static str) {
        self.asked = name;
        self.consent = Some(name);
    }

    pub fn ask_to_leave(&mut self, name: &'static str) {
        self.asked = name;
        self.leaving = Some(name);
    }

    pub fn stop_asking(&mut self) {
        if self.working.is_none() {
            self.consent = None;
        }
    }

    pub fn allow(&mut self) {
        self.working = self.consent;
    }

    pub fn finish(&mut self) {
        let Some(name) = self.working.take() else {
            return;
        };
        self.consent = None;
        self.accounts.retain(|account| account.name != name);
        self.accounts.push(Account {
            name,
            owner: OWNER,
            synced: "Checked just now",
            health: Health::Working,
        });
        self.opened = Some(name);
        self.spoken = format!("{name} is connected");
    }

    pub fn toggle_open(&mut self, name: &'static str) {
        if self.opened == Some(name) {
            self.opened = None;
            return;
        }
        self.opened = Some(name);
    }

    pub fn disconnect(&mut self) {
        let Some(name) = self.leaving.take() else {
            return;
        };
        self.accounts.retain(|account| account.name != name);
        self.spoken = format!("{name} is disconnected");
    }
}
