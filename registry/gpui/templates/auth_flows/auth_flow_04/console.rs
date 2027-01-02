use ndekoui_gpui::prelude::*;

use super::data::{
    ApiKey, Ask, Device, Domain, Grant, LogLine, Member, Profile, SESSION_LENGTHS, Section,
    clean_domain, domain_of, domains_after_check, first_devices, first_domains, first_grants,
    first_keys, first_log, first_members, first_profile, has_verified, is_granted, key_of,
    member_of, members_with_profile, members_with_role, toggled_grants,
};
use super::parts::focus_title;

#[derive(Clone, Copy, PartialEq)]
pub struct Console {
    pub is_signed_in: Signal<bool>,
    pub section: Signal<Section>,
    pub has_moved: Signal<bool>,
    pub is_menu_open: Signal<bool>,
    pub ask: Signal<Ask>,
    pub is_asking: Signal<bool>,
    pub next_id: Signal<usize>,
    pub profile: Signal<Profile>,
    pub is_two_step: Signal<bool>,
    pub has_alerts: Signal<bool>,
    pub session_length: Signal<String>,
    pub devices: Signal<Vec<Device>>,
    pub members: Signal<Vec<Member>>,
    pub grants: Signal<Vec<Grant>>,
    pub domains: Signal<Vec<Domain>>,
    pub sso_address: Signal<String>,
    pub sso_tested: Signal<String>,
    pub is_sso_on: Signal<bool>,
    pub keys: Signal<Vec<ApiKey>>,
    pub log: Signal<Vec<LogLine>>,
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
        let ask = *self.ask.peek();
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
        let members = members_with_profile(&self.members.peek(), &profile);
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
        self.devices.write().retain(|device| device.id != id);
        self.record("Sessions", format!("Signed out {name}"));
        focus_title();
    }

    pub fn invite(self, email: &str, role: &str) {
        let id = self.take_id();
        let member = Member::invited(id, email, role);
        self.members.write().push(member);
        self.record("Members", format!("Invited {email} as {role}"));
    }

    pub fn change_role(self, id: usize, role: &str) {
        let found = member_of(&self.members.peek(), id);
        let Some(member) = found else {
            return;
        };
        if member.role == role {
            return;
        }
        let members = members_with_role(&self.members.peek(), id, role);
        self.members.set(members);
        let name = member.name;
        self.record("Members", format!("Changed the role of {name} to {role}"));
    }

    pub fn toggle_grant(self, role: &str, permission: &'static str, label: &str) {
        let grants = toggled_grants(&self.grants.peek(), role, permission);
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
        self.domains.write().push(domain);
        self.record("Domains", line);
    }

    pub fn check_domain(self, id: usize) {
        let domains = domains_after_check(&self.domains.peek(), id);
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
        let address = self.sso_address.peek().clone();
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
        self.keys.write().push(key);
        self.record("API keys", format!("Created the key {name}"));
        id
    }

    fn sign_out_others(self) {
        self.devices.write().retain(|device| device.is_current);
        self.record("Sessions", "Signed out every other device".to_string());
        focus_title();
    }

    fn remove_member(self, id: usize) {
        let found = member_of(&self.members.peek(), id);
        let Some(member) = found else {
            return;
        };
        self.members.write().retain(|member| member.id != id);
        let name = member.name;
        self.record("Members", format!("Removed {name}"));
        focus_title();
    }

    fn remove_domain(self, id: usize) {
        let found = domain_of(&self.domains.peek(), id);
        let Some(domain) = found else {
            return;
        };
        self.domains.write().retain(|domain| domain.id != id);
        let name = domain.name;
        self.record("Domains", format!("Removed {name}"));
        focus_title();
        let is_sso_on = *self.is_sso_on.peek();
        let can_keep_sso = has_verified(&self.domains.peek());
        if is_sso_on && !can_keep_sso {
            self.set_sso(false);
        }
    }

    fn revoke_key(self, id: usize) {
        let found = key_of(&self.keys.peek(), id);
        let Some(key) = found else {
            return;
        };
        self.keys.write().retain(|key| key.id != id);
        let name = key.name;
        self.record("API keys", format!("Revoked the key {name}"));
        focus_title();
    }

    fn take_id(self) -> usize {
        let id = *self.next_id.peek();
        self.next_id.set(id + 1);
        id
    }

    fn record(self, area: &str, text: String) {
        let id = self.take_id();
        let profile = self.profile.peek().clone();
        let line = LogLine {
            id,
            area: area.to_string(),
            who: profile.name,
            text,
            when: "Just now",
        };
        self.log.write().insert(0, line);
    }
}

#[track_caller]
pub fn use_console(window: &mut Window, cx: &mut App) -> Console {
    Console {
        is_signed_in: use_signal(window, cx, || true),
        section: use_signal(window, cx, || Section::Profile),
        has_moved: use_signal(window, cx, || false),
        is_menu_open: use_signal(window, cx, || false),
        ask: use_signal(window, cx, || Ask::TwoStepOff),
        is_asking: use_signal(window, cx, || false),
        next_id: use_signal(window, cx, || 10),
        profile: use_signal(window, cx, first_profile),
        is_two_step: use_signal(window, cx, || true),
        has_alerts: use_signal(window, cx, || true),
        session_length: use_signal(window, cx, || SESSION_LENGTHS[1].to_string()),
        devices: use_signal(window, cx, first_devices),
        members: use_signal(window, cx, first_members),
        grants: use_signal(window, cx, first_grants),
        domains: use_signal(window, cx, first_domains),
        sso_address: use_signal(window, cx, String::new),
        sso_tested: use_signal(window, cx, String::new),
        is_sso_on: use_signal(window, cx, || false),
        keys: use_signal(window, cx, first_keys),
        log: use_signal(window, cx, first_log),
    }
}
