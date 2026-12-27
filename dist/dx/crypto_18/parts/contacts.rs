#![allow(dead_code, reason = "each screen uses only some of the parts")]

use crate::components::crypto_18::parts::wallet::{ADDRESS_LENGTH, Network};

#[derive(Clone, Debug, PartialEq)]
pub struct Contact {
    pub name: String,
    pub address: String,
    pub network: &'static str,
}

struct KnownContact {
    name: &'static str,
    address: &'static str,
    network: &'static str,
}

const KNOWN_CONTACTS: [KnownContact; 4] = [
    KnownContact {
        name: "Ines Varga",
        address: "trn1qykym3pysd2jh6nmektvmtezmspf20xj33a4z6",
        network: "tarnway",
    },
    KnownContact {
        name: "Studio rent",
        address: "trn1562xpgm5ae2gg3k9f040tm3umbcuekzw7ghhev",
        network: "tarnway",
    },
    KnownContact {
        name: "Tomas Lindqvist",
        address: "vld1u7e96v5yxkf28yku0sp8yraxetjqpcx7zujrxw",
        network: "veldra",
    },
    KnownContact {
        name: "Savings vault",
        address: "lmh133qbrnw9294rndh5vwstqc86cye0w5etru7cp0",
        network: "lumeth",
    },
];

pub const LOOKALIKE_ADDRESS: &str = "trn1qykymq4n7ndwxr3xwvcf2uz83h8jec3v33a4z6";

const EDGE: usize = 6;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AddressReport {
    Empty,
    Invalid(String),
    Lookalike(String),
    Known(String),
    New,
}

impl AddressReport {
    pub fn can_continue(&self) -> bool {
        matches!(self, Self::Known(_) | Self::New)
    }
}

pub fn contacts() -> Vec<Contact> {
    KNOWN_CONTACTS
        .iter()
        .map(|known| Contact {
            name: known.name.to_string(),
            address: known.address.to_string(),
            network: known.network,
        })
        .collect()
}

pub fn address_problem_of(address: &str, network: &Network) -> Option<String> {
    let has_prefix = address.starts_with(network.prefix);
    if !has_prefix {
        return Some(format!(
            "{} addresses start with {}",
            network.name, network.prefix
        ));
    }
    let count = address.chars().count();
    if count != ADDRESS_LENGTH {
        return Some(format!(
            "An address has {ADDRESS_LENGTH} characters, this one has {count}"
        ));
    }
    let is_plain = address
        .chars()
        .all(|character| character.is_ascii_lowercase() || character.is_ascii_digit());
    if !is_plain {
        return Some("Use only small letters and digits".to_string());
    }
    None
}

fn looks_like(address: &str, known: &str) -> bool {
    let has_same_start = address.get(..EDGE) == known.get(..EDGE);
    let tail_start = ADDRESS_LENGTH - EDGE;
    let has_same_end = address.get(tail_start..) == known.get(tail_start..);
    has_same_start && has_same_end
}

pub fn address_report_of(typed: &str, network: &Network) -> AddressReport {
    let address = typed.trim();
    if address.is_empty() {
        return AddressReport::Empty;
    }
    if let Some(problem) = address_problem_of(address, network) {
        return AddressReport::Invalid(problem);
    }
    let known = KNOWN_CONTACTS
        .iter()
        .find(|contact| contact.address == address);
    if let Some(contact) = known {
        return AddressReport::Known(contact.name.to_string());
    }
    let lookalike = KNOWN_CONTACTS
        .iter()
        .find(|contact| looks_like(address, contact.address));
    if let Some(contact) = lookalike {
        return AddressReport::Lookalike(contact.name.to_string());
    }
    AddressReport::New
}
