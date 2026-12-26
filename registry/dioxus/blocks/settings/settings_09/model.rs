pub const HOME_NAME: &str = "Harbor Weavers";

const TAKEN: [&str; 2] = ["weavers", "harbor"];

pub const HEIRS: [(&str, &str); 3] = [
    ("Priya Lindholm", "Admin since March"),
    ("Tomas Achebe", "Admin since June"),
    ("Wren Castile", "Admin since last week"),
];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Identity {
    pub name: String,
    pub address: String,
}

impl Identity {
    fn first() -> Self {
        Self {
            name: HOME_NAME.to_string(),
            address: "harbor-weavers".to_string(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Danger {
    Transfer,
    Delete,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Organization {
    saved: Identity,
    pub draft: Identity,
    pub name_error: Option<String>,
    pub address_error: Option<String>,
    pub domains: Vec<String>,
    pub domain: String,
    pub domain_error: Option<String>,
    pub asking: Option<Danger>,
    pub heir: Option<&'static str>,
    pub typed: String,
    pub owner: String,
    pub is_deleting: bool,
    pub spoken: String,
}

impl Organization {
    pub fn new() -> Self {
        Self {
            saved: Identity::first(),
            draft: Identity::first(),
            name_error: None,
            address_error: None,
            domains: vec!["harborweavers.example".to_string()],
            domain: String::new(),
            domain_error: None,
            asking: None,
            heir: None,
            typed: String::new(),
            owner: "Sana Whitlock".to_string(),
            is_deleting: false,
            spoken: String::new(),
        }
    }

    pub fn name(&self) -> String {
        self.saved.name.clone()
    }

    pub fn is_changed(&self) -> bool {
        self.saved != self.draft
    }

    pub fn change_name(&mut self, name: String) {
        self.draft.name = name;
        self.name_error = None;
    }

    pub fn change_address(&mut self, address: String) {
        self.draft.address = address_of(&address);
        self.address_error = None;
    }

    pub fn save(&mut self) -> bool {
        self.name_error = name_problem_of(&self.draft.name);
        self.address_error = address_problem_of(&self.draft.address);
        let has_problem = self.name_error.is_some() || self.address_error.is_some();
        if has_problem {
            return false;
        }
        self.saved = self.draft.clone();
        true
    }

    pub fn discard(&mut self) {
        self.draft = self.saved.clone();
        self.name_error = None;
        self.address_error = None;
    }

    pub fn change_domain(&mut self, domain: String) {
        self.domain = domain.trim().to_lowercase();
        self.domain_error = None;
    }

    pub fn add_domain(&mut self) {
        let is_known = self.domains.contains(&self.domain);
        if is_known {
            self.domain_error = Some("This domain is already in the list".to_string());
            return;
        }
        if !is_domain(&self.domain) {
            self.domain_error = Some("Write a domain such as studio.example".to_string());
            return;
        }
        let domain = std::mem::take(&mut self.domain);
        self.spoken = format!("{domain} added");
        self.domains.push(domain);
    }

    pub fn remove_domain(&mut self, domain: &str) {
        self.domains.retain(|known| known != domain);
        self.spoken = format!("{domain} removed");
    }

    pub fn ask(&mut self, danger: Danger) {
        self.asking = Some(danger);
        self.typed.clear();
        self.heir = None;
    }

    pub fn stop_asking(&mut self) {
        self.asking = None;
    }

    pub fn is_asking(&self, danger: Danger) -> bool {
        self.asking == Some(danger)
    }

    pub fn transfer(&mut self) {
        let Some(heir) = self.heir else {
            return;
        };
        self.owner = heir.to_string();
        self.asking = None;
        self.spoken = format!("{heir} is now the owner");
    }

    pub fn can_delete(&self) -> bool {
        self.typed.trim() == self.saved.name
    }

    pub fn delete(&mut self) {
        if !self.can_delete() {
            return;
        }
        self.asking = None;
        self.is_deleting = true;
        self.spoken = "The organization will be deleted in 14 days".to_string();
    }

    pub fn keep(&mut self) {
        self.is_deleting = false;
        self.spoken = "The organization is kept".to_string();
    }
}

fn address_of(text: &str) -> String {
    let lower = text.to_lowercase();
    let spaced = lower.replace(' ', "-");
    let characters = spaced.chars();
    let kept = characters.filter(|character| is_address_character(*character));
    kept.collect()
}

fn is_address_character(character: char) -> bool {
    let is_plain = character.is_ascii_alphanumeric();
    is_plain || character == '-'
}

fn name_problem_of(name: &str) -> Option<String> {
    if name.trim().is_empty() {
        return Some("Write a name for the organization".to_string());
    }
    None
}

fn address_problem_of(address: &str) -> Option<String> {
    if address.len() < 3 {
        return Some("Use at least 3 characters".to_string());
    }
    if TAKEN.contains(&address) {
        return Some("This address is taken, try another one".to_string());
    }
    None
}

fn is_domain(text: &str) -> bool {
    let Some((name, ending)) = text.rsplit_once('.') else {
        return false;
    };
    let has_name = !name.is_empty();
    let has_ending = ending.len() >= 2;
    let has_space = text.contains(char::is_whitespace);
    let has_sign = text.contains('@');
    let is_clean = !has_space && !has_sign;
    has_name && has_ending && is_clean
}
