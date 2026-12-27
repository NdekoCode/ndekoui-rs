use leptos::prelude::*;

use super::data::{
    ApiKey, Ask, Device, Domain, Grant, LogLine, Member, Profile, SESSION_LENGTHS, Section,
    clean_domain, domain_of, domains_after_check, first_devices, first_domains, first_grants,
    first_keys, first_log, first_members, first_profile, has_verified, is_granted, key_of,
    member_of, members_with_profile, members_with_role, toggled_grants,
};
use super::parts::focus_title;

#[derive(Clone, Copy, PartialEq)]
pub struct Console {
    pub is_signed_in: RwSignal<bool>,
    pub section: RwSignal<Section>,
    pub has_moved: RwSignal<bool>,
    pub is_menu_open: RwSignal<bool>,
    pub ask: RwSignal<Ask>,
    pub is_asking: RwSignal<bool>,
    pub next_id: RwSignal<usize>,
    pub profile: RwSignal<Profile>,
    pub is_two_step: RwSignal<bool>,
    pub has_alerts: RwSignal<bool>,
    pub session_length: RwSignal<String>,
    pub devices: RwSignal<Vec<Device>>,
    pub members: RwSignal<Vec<Member>>,
    pub grants: RwSignal<Vec<Grant>>,
    pub domains: RwSignal<Vec<Domain>>,
    pub sso_address: RwSignal<String>,
    pub sso_tested: RwSignal<String>,
    pub is_sso_on: RwSignal<bool>,
    pub keys: RwSignal<Vec<ApiKey>>,
    pub log: RwSignal<Vec<LogLine>>,
}

fn state_word_of(is_on: bool) -> &'static str {
    if is_on {
        return "Turned on";
    }
    "Turned off"
}

impl Console {
    pub fn go_to(self, section: Section) {
        self.is_menu_open.set(false);
        self.has_moved.set(true);
        self.section.set(section);
    }

    pub fn sign_out(self) {
        self.is_menu_open.set(false);
        self.record("Account", "Signed out".to_string());
        self.is_signed_in.set(false);
        focus_title();
    }

    pub fn sign_in(self) {
        self.record("Account", "Signed in".to_string());
        self.has_moved.set(true);
        self.is_signed_in.set(true);
    }

    pub fn ask_about(self, ask: Ask) {
        self.ask.set(ask);
        self.is_asking.set(true);
    }

    pub fn confirm(self) {
        let ask = self.ask.get_untracked();
        self.is_asking.set(false);
        match ask {
            Ask::TwoStepOff => self.set_two_step(false),
            Ask::SignOutOthers => self.sign_out_others(),
            Ask::RemoveMember(id) => self.remove_member(id),
            Ask::RemoveDomain(id) => self.remove_domain(id),
            Ask::RevokeKey(id) => self.revoke_key(id),
            Ask::SingleSignOnOff => self.set_sso(false),
        }
    }

    pub fn save_profile(self, profile: Profile) {
        let members = self
            .members
            .with_untracked(|text| members_with_profile(text, &profile));
        self.members.set(members);
        self.profile.set(profile);
        self.record("Profile", "Updated the profile".to_string());
    }

    pub fn change_password(self) {
        self.record("Security", "Changed the password".to_string());
    }

    pub fn set_two_step(self, is_on: bool) {
        self.is_two_step.set(is_on);
        let word = state_word_of(is_on);
        self.record("Security", format!("{word} two-step sign-in"));
    }

    pub fn set_alerts(self, is_on: bool) {
        self.has_alerts.set(is_on);
        let word = state_word_of(is_on);
        self.record("Security", format!("{word} sign-in emails"));
    }

    pub fn set_session_length(self, length: String) {
        let text = format!("Set the time before signing in again to {length}");
        self.session_length.set(length);
        self.record("Security", text);
    }

    pub fn sign_out_device(self, id: usize, name: &str) {
        self.devices
            .update(|list| list.retain(|device| device.id != id));
        self.record("Sessions", format!("Signed out {name}"));
        focus_title();
    }

    pub fn invite(self, email: &str, role: &str) {
        let id = self.take_id();
        let member = Member::invited(id, email, role);
        self.members.update(|list| list.push(member));
        self.record("Members", format!("Invited {email} as {role}"));
    }

    pub fn change_role(self, id: usize, role: &str) {
        let found = self.members.with_untracked(|text| member_of(text, id));
        let Some(member) = found else {
            return;
        };
        if member.role == role {
            return;
        }
        let members = self
            .members
            .with_untracked(|text| members_with_role(text, id, role));
        self.members.set(members);
        let name = member.name;
        self.record("Members", format!("Changed the role of {name} to {role}"));
    }

    pub fn toggle_grant(self, role: &str, permission: &'static str, label: &str) {
        let grants = self
            .grants
            .with_untracked(|text| toggled_grants(text, role, permission));
        let is_on = is_granted(&grants, role, permission);
        self.grants.set(grants);
        let word = state_word_of(is_on);
        self.record("Roles", format!("{word} {label} for {role}"));
    }

    pub fn add_domain(self, text: &str) {
        let id = self.take_id();
        let name = clean_domain(text);
        let line = format!("Added {name}");
        let domain = Domain {
            id,
            name,
            checks: 0,
            is_verified: false,
        };
        self.domains.update(|list| list.push(domain));
        self.record("Domains", line);
    }

    pub fn check_domain(self, id: usize) {
        let domains = self
            .domains
            .with_untracked(|text| domains_after_check(text, id));
        let found = domain_of(&domains, id);
        self.domains.set(domains);
        let Some(domain) = found else {
            return;
        };
        if domain.is_verified {
            let name = domain.name;
            self.record("Domains", format!("Verified {name}"));
        }
    }

    pub fn set_sso(self, is_on: bool) {
        self.is_sso_on.set(is_on);
        let word = state_word_of(is_on);
        self.record("Single sign-on", format!("{word} single sign-on"));
    }

    pub fn finish_sso_test(self) {
        let address = self.sso_address.get_untracked();
        self.sso_tested.set(address);
        self.record("Single sign-on", "Tested the connection".to_string());
    }

    pub fn create_key(self, name: &str, scope: &str) -> usize {
        let id = self.take_id();
        let key = ApiKey {
            id,
            name: name.to_string(),
            scope: scope.to_string(),
            created: "Created just now".to_string(),
        };
        self.keys.update(|list| list.push(key));
        self.record("API keys", format!("Created the key {name}"));
        id
    }

    fn sign_out_others(self) {
        self.devices
            .update(|list| list.retain(|device| device.is_current));
        self.record("Sessions", "Signed out every other device".to_string());
        focus_title();
    }

    fn remove_member(self, id: usize) {
        let found = self.members.with_untracked(|text| member_of(text, id));
        let Some(member) = found else {
            return;
        };
        self.members
            .update(|list| list.retain(|member| member.id != id));
        let name = member.name;
        self.record("Members", format!("Removed {name}"));
        focus_title();
    }

    fn remove_domain(self, id: usize) {
        let found = self.domains.with_untracked(|text| domain_of(text, id));
        let Some(domain) = found else {
            return;
        };
        self.domains
            .update(|list| list.retain(|domain| domain.id != id));
        let name = domain.name;
        self.record("Domains", format!("Removed {name}"));
        focus_title();
        let is_sso_on = self.is_sso_on.get_untracked();
        let can_keep_sso = self.domains.with_untracked(|text| has_verified(text));
        if is_sso_on && !can_keep_sso {
            self.set_sso(false);
        }
    }

    fn revoke_key(self, id: usize) {
        let found = self.keys.with_untracked(|text| key_of(text, id));
        let Some(key) = found else {
            return;
        };
        self.keys.update(|list| list.retain(|key| key.id != id));
        let name = key.name;
        self.record("API keys", format!("Revoked the key {name}"));
        focus_title();
    }

    fn take_id(self) -> usize {
        let id = self.next_id.get_untracked();
        self.next_id.set(id + 1);
        id
    }

    fn record(self, area: &str, text: String) {
        let id = self.take_id();
        let profile = self.profile.get_untracked();
        let line = LogLine {
            id,
            area: area.to_string(),
            who: profile.name,
            text,
            when: "Just now",
        };
        self.log.update(|list| list.insert(0, line));
    }
}

pub fn use_console() -> Console {
    Console {
        is_signed_in: RwSignal::new(true),
        section: RwSignal::new(Section::Profile),
        has_moved: RwSignal::new(false),
        is_menu_open: RwSignal::new(false),
        ask: RwSignal::new(Ask::TwoStepOff),
        is_asking: RwSignal::new(false),
        next_id: RwSignal::new(10),
        profile: RwSignal::new(first_profile()),
        is_two_step: RwSignal::new(true),
        has_alerts: RwSignal::new(true),
        session_length: RwSignal::new(SESSION_LENGTHS[1].to_string()),
        devices: RwSignal::new(first_devices()),
        members: RwSignal::new(first_members()),
        grants: RwSignal::new(first_grants()),
        domains: RwSignal::new(first_domains()),
        sso_address: RwSignal::new(String::new()),
        sso_tested: RwSignal::new(String::new()),
        is_sso_on: RwSignal::new(false),
        keys: RwSignal::new(first_keys()),
        log: RwSignal::new(first_log()),
    }
}
