//! A registry kept in a GitHub repository: its `registry.json`, read at one commit.

use std::env;
use std::time::Duration;

use ureq::Agent;

use crate::source::{self, SourceItem, SourceRegistry};

pub const PREFIX: &str = "github:";
const REFERENCE_MARK: char = '#';
const TOKEN_VARIABLES: [&str; 2] = ["GH_TOKEN", "GITHUB_TOKEN"];
const SHA_TYPE: &str = "application/vnd.github.sha";
const SHA_LENGTH: usize = 40;
const SHORT_SHA_LENGTH: usize = 7;
const DEFAULT_REFERENCE: &str = "HEAD";
const PARENT: &str = "..";

/// Where GitHub answers. The token goes to these two only.
struct Hosts {
    api: String,
    files: String,
}

pub struct Repository {
    agent: Agent,
    hosts: Hosts,
    token: Option<String>,
    written: String,
    path: String,
    commit: String,
    source: SourceRegistry,
}

/// `acme/ui` or `acme/ui#v1.2.0`.
struct Address<'a> {
    owner: &'a str,
    name: &'a str,
    reference: &'a str,
}

impl Repository {
    pub fn open(written: &str, timeout: Duration, user_agent: &str) -> Result<Self, String> {
        let hosts = Hosts {
            api: String::from("https://api.github.com"),
            files: String::from("https://raw.githubusercontent.com"),
        };
        let mut config = Agent::config_builder();
        config = config.timeout_global(Some(timeout));
        config = config.user_agent(user_agent);
        config = config.https_only(true);
        let agent = Agent::new_with_config(config.build());
        Self::open_at(written, hosts, agent, token())
    }

    fn open_at(
        written: &str,
        hosts: Hosts,
        agent: Agent,
        token: Option<String>,
    ) -> Result<Self, String> {
        let address = Address::parse(written)?;
        let path = format!("{}/{}", address.owner, address.name);
        let commit_address = format!("{}/repos/{path}/commits/{}", hosts.api, address.reference);
        let Some(answer) = ask(&agent, token.as_deref(), &commit_address, Some(SHA_TYPE))? else {
            return Err(format!(
                "GitHub shows no repository {path} with `{}`. If it is private, set GH_TOKEN to a token that can read it.",
                address.reference
            ));
        };
        let commit = answer.trim().to_string();
        let is_hexadecimal = commit
            .chars()
            .all(|character| character.is_ascii_hexdigit());
        let is_commit = commit.len() == SHA_LENGTH && is_hexadecimal;
        if !is_commit {
            return Err(format!("GitHub did not name the commit of {path}"));
        }

        let source_address = format!("{}/{path}/{commit}/{}", hosts.files, source::FILE);
        let Some(text) = ask(&agent, token.as_deref(), &source_address, None)? else {
            return Err(format!(
                "{path} is not a registry: it has no {} at its root",
                source::FILE
            ));
        };
        let place = format!("{} of {path}", source::FILE);
        let source = SourceRegistry::parse(&place, &text)?;
        Ok(Self {
            agent,
            hosts,
            token,
            written: written.to_string(),
            path,
            commit,
            source,
        })
    }

    /// The repository at the commit that was read.
    pub fn location(&self) -> String {
        let short = &self.commit[..SHORT_SHA_LENGTH];
        format!("github.com/{} at {short}", self.path)
    }

    pub fn option_value(&self) -> String {
        format!("{PREFIX}{}", self.written)
    }

    pub fn source(&self) -> &SourceRegistry {
        &self.source
    }

    pub fn built(&self, item: &SourceItem) -> Result<crate::registry::Item, String> {
        item.built(&|path| {
            let address = format!("{}/{}/{}/{path}", self.hosts.files, self.path, self.commit);
            ask(&self.agent, self.token.as_deref(), &address, None)
        })
    }
}

impl<'a> Address<'a> {
    fn parse(written: &'a str) -> Result<Self, String> {
        let (path, reference) = match written.split_once(REFERENCE_MARK) {
            Some((path, reference)) => (path, reference),
            None => (written, DEFAULT_REFERENCE),
        };
        let Some((owner, name)) = path.split_once('/') else {
            return Err(not_a_repository(written));
        };
        let has_owner = is_name(owner);
        let has_name = is_name(name);
        let has_reference = is_reference(reference);
        let is_address = has_owner && has_name && has_reference;
        if !is_address {
            return Err(not_a_repository(written));
        }
        Ok(Self {
            owner,
            name,
            reference,
        })
    }
}

fn not_a_repository(written: &str) -> String {
    format!(
        "`{written}` is not a GitHub repository: write owner/repository, or owner/repository#tag"
    )
}

fn is_name(name: &str) -> bool {
    let first = name.chars().next();
    let starts_well = first.is_some_and(|character| character != '.');
    let is_clean = name.chars().all(is_name_character);
    starts_well && is_clean
}

fn is_name_character(character: char) -> bool {
    let is_alphanumeric = character.is_ascii_alphanumeric();
    let is_mark = matches!(character, '-' | '_' | '.');
    is_alphanumeric || is_mark
}

fn is_reference(reference: &str) -> bool {
    let has_characters = !reference.is_empty();
    let is_clean = reference
        .chars()
        .all(|character| is_name_character(character) || character == '/');
    let climbs = reference.contains(PARENT);
    has_characters && is_clean && !climbs
}

fn token() -> Option<String> {
    for variable in TOKEN_VARIABLES {
        let value = env::var(variable).unwrap_or_default();
        let is_set = !value.is_empty();
        if is_set {
            return Some(value);
        }
    }
    None
}

fn ask(
    agent: &Agent,
    token: Option<&str>,
    address: &str,
    accept: Option<&str>,
) -> Result<Option<String>, String> {
    let mut request = agent.get(address);
    if let Some(accept) = accept {
        request = request.header("Accept", accept);
    }
    if let Some(token) = token {
        request = request.header("Authorization", format!("Bearer {token}"));
    }
    let mut response = match request.call() {
        Ok(response) => response,
        // NOTE: GitHub answers 422 for a reference it cannot find.
        Err(ureq::Error::StatusCode(404 | 422)) => return Ok(None),
        Err(ureq::Error::StatusCode(401)) => {
            return Err(String::from(
                "GitHub refuses the token in GH_TOKEN or GITHUB_TOKEN",
            ));
        }
        Err(ureq::Error::StatusCode(403 | 429)) => {
            return Err(String::from(
                "GitHub answers no more for now. It allows more requests with a token: set GH_TOKEN, or wait an hour.",
            ));
        }
        Err(error) => return Err(format!("Cannot read {address}: {error}")),
    };
    let text = response
        .body_mut()
        .read_to_string()
        .map_err(|error| format!("Cannot read {address}: {error}"))?;
    Ok(Some(text))
}

#[cfg(test)]
mod tests {
    use std::io::{BufRead, BufReader, Write};
    use std::net::TcpListener;
    use std::thread;

    use super::*;
    use crate::flavour::Flavour;

    const COMMIT: &str = "0123456789abcdef0123456789abcdef01234567";
    const SOURCE: &str = r#"{ "name": "acme", "homepage": "https://acme.dev", "items": [
        { "name": "tag", "type": "registry:component", "title": "Tag", "flavour": "leptos",
          "files": [{ "path": "src/tag.rs", "type": "registry:component", "target": "src/components/tag.rs" }] }
    ] }"#;

    fn answer_of(path: &str, token: Option<&str>) -> (u16, String) {
        let is_private = path.contains("/private");
        let is_known = token == Some("Bearer sesame");
        if is_private && !is_known {
            return (404, String::new());
        }
        let source_path = format!("/acme/ui/{COMMIT}/registry.json");
        let file_path = format!("/acme/ui/{COMMIT}/src/tag.rs");
        match path {
            "/repos/acme/ui/commits/HEAD"
            | "/repos/acme/ui/commits/v1.2.0"
            | "/repos/acme/bare/commits/HEAD"
            | "/repos/acme/private/commits/HEAD" => (200, COMMIT.to_string()),
            _ if path == source_path || path.ends_with("private/registry.json") => {
                (200, SOURCE.to_string())
            }
            _ if path.starts_with("/acme/private/") => (200, SOURCE.to_string()),
            _ if path == file_path => (200, String::from("pub struct Tag;\n")),
            _ => (404, String::new()),
        }
    }

    /// Answers as GitHub does, for a few repositories.
    fn server() -> String {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = format!("http://{}", listener.local_addr().unwrap());
        thread::spawn(move || {
            for stream in listener.incoming() {
                let mut stream = stream.unwrap();
                let mut lines = BufReader::new(stream.try_clone().unwrap()).lines();
                let first = lines.next().unwrap().unwrap();
                let path = first.split(' ').nth(1).unwrap().to_string();
                let mut token = None;
                for line in lines {
                    let line = line.unwrap();
                    if line.is_empty() {
                        break;
                    }
                    let (name, value) = line.split_once(": ").unwrap();
                    if name.eq_ignore_ascii_case("authorization") {
                        token = Some(value.to_string());
                    }
                }
                let (status, body) = answer_of(&path, token.as_deref());
                let length = body.len();
                let head = format!(
                    "HTTP/1.1 {status} -\r\nContent-Length: {length}\r\nConnection: close\r\n\r\n"
                );
                stream.write_all(head.as_bytes()).unwrap();
                stream.write_all(body.as_bytes()).unwrap();
            }
        });
        address
    }

    fn open(written: &str, token: Option<&str>) -> Result<Repository, String> {
        let address = server();
        let hosts = Hosts {
            api: address.clone(),
            files: address,
        };
        let config = Agent::config_builder().proxy(None).build();
        let agent = Agent::new_with_config(config);
        Repository::open_at(written, hosts, agent, token.map(str::to_string))
    }

    #[test]
    fn reads_an_item_at_one_commit() {
        for written in ["acme/ui", "acme/ui#v1.2.0"] {
            let repository = open(written, None).unwrap();
            let item = repository.source().find(Flavour::Leptos, "tag").unwrap();
            let built = repository.built(item).unwrap();
            assert_eq!(built.files[0].content, "pub struct Tag;\n");
            assert_eq!(repository.location(), "github.com/acme/ui at 0123456");
            assert_eq!(repository.option_value(), format!("github:{written}"));
        }
    }

    #[test]
    fn opens_a_private_repository_with_a_token_only() {
        let refused = open("acme/private", None).err().unwrap();
        assert!(refused.contains("GH_TOKEN"), "{refused}");
        assert!(open("acme/private", Some("sesame")).is_ok());
    }

    #[test]
    fn says_when_a_repository_is_not_a_registry() {
        let message = open("acme/bare", None).err().unwrap();
        assert!(message.contains("registry.json"), "{message}");
    }

    #[test]
    fn refuses_an_address_that_leaves_the_repository() {
        for written in [
            "acme",
            "acme/ui/../other",
            "acme/ui#../main",
            "acme/ui#a?b",
            "../ui",
        ] {
            let message = open(written, None).err().unwrap();
            assert!(message.contains("is not a GitHub repository"), "{message}");
        }
    }
}
