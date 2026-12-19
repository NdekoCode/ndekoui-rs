use crate::components::lib::brand_logos::BrandSlug;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ProviderId {
    Google,
    Github,
}

#[derive(PartialEq)]
pub struct Provider {
    pub id: ProviderId,
    pub name: &'static str,
    pub brand: BrandSlug,
    /// The account the provider hands back once it lets the person in.
    pub account: &'static str,
}

#[derive(Clone, PartialEq)]
pub struct Workspace {
    pub id: String,
    pub name: String,
    pub members: u32,
}

pub const PRODUCT_NAME: &str = "Tidewell";

pub const PERSON_NAME: &str = "Dana Whitfield";

pub const CODE_LENGTH: usize = 6;

/// The preview sends no email, so it says which code it accepts.
pub const PREVIEW_CODE: &str = "428913";

pub const PREVIEW_CODE_LABEL: &str = "428 913";

pub const EMAIL_PLACEHOLDER: &str = "name@company.com";

pub const WORKSPACE_NAME_MAX_LENGTH: u32 = 40;

pub static PROVIDERS: [Provider; 2] = [
    Provider {
        id: ProviderId::Google,
        name: "Google",
        brand: BrandSlug::Google,
        account: "dana@tidewell.example",
    },
    Provider {
        id: ProviderId::Github,
        name: "GitHub",
        brand: BrandSlug::GitHub,
        account: "dana-whitfield on GitHub",
    },
];

fn workspace(id: &str, name: &str, members: u32) -> Workspace {
    Workspace {
        id: id.to_string(),
        name: name.to_string(),
        members,
    }
}

/// The workspaces the person already belongs to.
pub fn workspaces() -> Vec<Workspace> {
    vec![
        workspace("brightmoor", "Brightmoor", 24),
        workspace("saltmarsh-press", "Saltmarsh Press", 6),
        workspace("kettle-and-pine", "Kettle and Pine", 1),
    ]
}
