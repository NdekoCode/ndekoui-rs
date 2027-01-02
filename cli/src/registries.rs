//! Every registry one command reads: the chosen one, and those its items name.

use std::cell::OnceCell;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use crate::directory;
use crate::flavour::Flavour;
use crate::project::{self, Project};
use crate::registry::{self, History, Item, PUBLIC_ADDRESS, Registry};
use crate::settings::{self, NamedRegistry};
use crate::{ProjectOptions, RegistryOptions};

const NAME_MARK: char = '@';
const PATH_MARK: char = '/';
const REFERENCE_MARK: char = '#';
const SCHEME_MARK: &str = "://";
const SECURE_SCHEME: &str = "https://";
const ITEM_EXTENSION: &str = ".json";
/// The chosen registry is opened first.
const CHOSEN: usize = 0;

pub struct Registries {
    flavour: Flavour,
    manifest: Option<PathBuf>,
    named: OnceCell<BTreeMap<String, NamedRegistry>>,
    opened: Vec<Opened>,
    is_chosen_own: bool,
    own_history: OnceCell<Option<History>>,
}

struct Opened {
    /// How the registry was asked for, so that it is opened once.
    key: String,
    registry: Registry,
    /// The name that ndekoui's directory gave, when the project does not hold it.
    listed_as: Option<String>,
}

struct Gathering {
    seen: BTreeSet<(usize, String)>,
    items: Vec<Item>,
}

/// The registry that `--registry` names. A name such as `@acme` is looked up in the project.
pub fn chosen(
    options: &RegistryOptions,
    project: &ProjectOptions,
    start: Option<&Path>,
) -> Result<Registry, String> {
    let Some(name) = options.registry.strip_prefix(NAME_MARK) else {
        return Registry::open(&options.registry);
    };
    let is_own = name == settings::OWN_NAME;
    if is_own {
        return Registry::open(PUBLIC_ADDRESS);
    }
    settings::check_registry_name(name)?;
    let manifest = project::find_manifest(project, start)?;
    if let Some(manifest) = manifest {
        let named = settings::read(&manifest)?;
        if let Some(registry) = named.get(name) {
            return Registry::named(name, registry);
        }
    }
    let own = Registry::open(PUBLIC_ADDRESS)?;
    open_listed(&own, name)
}

/// Opens a registry that the project does not name, from ndekoui's directory.
fn open_listed(own: &Registry, name: &str) -> Result<Registry, String> {
    let listed = directory::find(own, name).map_err(|error| {
        format!(
            "The project names no registry @{name}, and ndekoui's directory gives none. {error}"
        )
    })?;
    let Some(registry) = listed else {
        return Err(format!(
            "Neither the project nor ndekoui's directory names a registry @{name}. Add it to Cargo.toml, under [package.metadata.ndekoui.registries]: {name} = \"https://...\""
        ));
    };
    Registry::named(name, &registry)
}

impl Registries {
    pub fn open(
        options: &RegistryOptions,
        project_options: &ProjectOptions,
        project: &Project,
    ) -> Result<Self, String> {
        let registry = chosen(options, project_options, None)?;
        Self::with(registry, project.flavour, Some(&project.manifest))
    }

    pub fn with(
        registry: Registry,
        flavour: Flavour,
        manifest: Option<&Path>,
    ) -> Result<Self, String> {
        let is_chosen_own = registry.is_own(flavour)?;
        let key = registry.option_value().unwrap_or_default();
        Ok(Self {
            flavour,
            manifest: manifest.map(Path::to_path_buf),
            named: OnceCell::new(),
            opened: vec![Opened {
                key,
                registry,
                listed_as: None,
            }],
            is_chosen_own,
            own_history: OnceCell::new(),
        })
    }

    /// The items a person names, each after the items it needs.
    pub fn items_with_needs(&mut self, names: &[String]) -> Result<Vec<Item>, String> {
        let mut gathering = Gathering {
            seen: BTreeSet::new(),
            items: Vec::new(),
        };
        for name in names {
            let (place, item) = self.find(CHOSEN, name)?;
            self.gather(place, &item, &mut gathering)?;
        }
        Ok(gathering.items)
    }

    /// One item, without the items it needs.
    pub fn item(&mut self, name: &str) -> Result<Item, String> {
        let (place, item) = self.find(CHOSEN, name)?;
        self.read(place, &item)
    }

    /// Each item of the chosen registry, without the content of its files.
    pub fn index_items(&self) -> Result<Vec<Item>, String> {
        let registry = &self.opened[CHOSEN].registry;
        let index = registry.index(self.flavour)?;
        let lists_files = index.items.iter().any(|entry| !entry.files.is_empty());
        if !lists_files {
            return Err(format!(
                "The index of {} does not list the files of its items. Name the ones to update.",
                registry.location()
            ));
        }
        let mut origin = None;
        if !self.is_chosen_own {
            origin = Some(self.origin(CHOSEN));
        }
        let mut items = Vec::new();
        for entry in index.items {
            items.push(Item {
                name: entry.name,
                item_type: entry.item_type,
                title: entry.title,
                description: entry.description,
                flavour: self.flavour.name().to_string(),
                dependencies: entry.dependencies,
                registry_dependencies: Vec::new(),
                files: entry.files,
                categories: entry.categories,
                origin: origin.clone(),
            });
        }
        Ok(items)
    }

    /// What ndekoui published before. None when its registry does not tell.
    pub fn own_history(&mut self) -> Result<Option<&History>, String> {
        if self.own_history.get().is_none() {
            let own = self.place_named(settings::OWN_NAME)?;
            let history = self.opened[own].registry.history(self.flavour)?;
            self.own_history.get_or_init(|| history);
        }
        Ok(self.own_history.get().and_then(Option::as_ref))
    }

    /// Whether an item that another one needs can be found and read.
    pub fn check_need(&mut self, owner: &str, need: &str) -> Result<(), String> {
        let (place, item) = self.find_need(CHOSEN, owner, need)?;
        self.read(place, &item)?;
        Ok(())
    }

    fn gather(
        &mut self,
        place: usize,
        name: &str,
        gathering: &mut Gathering,
    ) -> Result<(), String> {
        let key = (place, name.to_string());
        let is_new = gathering.seen.insert(key);
        if !is_new {
            return Ok(());
        }
        let item = self.read(place, name)?;
        for need in &item.registry_dependencies {
            let (next, needed) = self.find_need(place, &item.name, need)?;
            self.gather(next, &needed, gathering)?;
        }
        gathering.items.push(item);
        Ok(())
    }

    fn read(&self, place: usize, name: &str) -> Result<Item, String> {
        let registry = &self.opened[place].registry;
        let mut item = registry.named_item(self.flavour, name)?;
        let is_own = self.is_own(place);
        if !is_own {
            item.origin = Some(self.origin(place));
        }
        Ok(item)
    }

    fn origin(&self, place: usize) -> String {
        let opened = &self.opened[place];
        let location = opened.registry.location();
        let Some(name) = &opened.listed_as else {
            return location;
        };
        format!("{location}, @{name} in ndekoui's directory")
    }

    fn is_own(&self, place: usize) -> bool {
        if place == CHOSEN {
            return self.is_chosen_own;
        }
        self.opened[place].registry.is_public()
    }

    fn find_need(
        &mut self,
        from: usize,
        owner: &str,
        need: &str,
    ) -> Result<(usize, String), String> {
        let is_address = need.contains(SCHEME_MARK);
        let is_secure = need.starts_with(SECURE_SCHEME);
        if is_address && !is_secure {
            return Err(format!(
                "`{owner}` needs {need}: an item names the address of another one over https only"
            ));
        }
        self.find(from, need)
            .map_err(|error| format!("`{owner}` needs {need}. {error}"))
    }

    /// The registry that a written name means, and the item in it.
    fn find(&mut self, from: usize, written: &str) -> Result<(usize, String), String> {
        let is_address = written.contains(SCHEME_MARK);
        if is_address {
            return self.find_address(written);
        }
        if let Some(rest) = written.strip_prefix(NAME_MARK) {
            let Some((registry, item)) = rest.split_once(PATH_MARK) else {
                return Err(format!("`{written}` names no item: write {written}/<item>"));
            };
            registry::check_name(item)?;
            let place = self.place_named(registry)?;
            return Ok((place, item.to_string()));
        }
        let is_path = written.contains(PATH_MARK);
        if is_path {
            return self.find_on_github(written);
        }
        registry::check_name(written)?;
        Ok((from, written.to_string()))
    }

    fn find_address(&mut self, written: &str) -> Result<(usize, String), String> {
        let Some(path) = written.strip_suffix(ITEM_EXTENSION) else {
            return Err(self.not_an_item(written));
        };
        let Some((folder, item)) = path.rsplit_once(PATH_MARK) else {
            return Err(self.not_an_item(written));
        };
        let Some(base) = folder.strip_suffix(self.flavour.name()) else {
            return Err(self.not_an_item(written));
        };
        let is_folder = base.ends_with(PATH_MARK);
        if !is_folder {
            return Err(self.not_an_item(written));
        }
        registry::check_name(item)?;
        let is_own = base == PUBLIC_ADDRESS;
        if is_own {
            let place = self.place_named(settings::OWN_NAME)?;
            return Ok((place, item.to_string()));
        }
        let place = self.place_of(base, || Registry::open(base))?;
        Ok((place, item.to_string()))
    }

    fn not_an_item(&self, written: &str) -> String {
        format!(
            "{written} is not the address of a {} item: it ends with /{}/<item>{ITEM_EXTENSION}",
            self.flavour.title(),
            self.flavour.name()
        )
    }

    fn find_on_github(&mut self, written: &str) -> Result<(usize, String), String> {
        let (path, reference) = match written.split_once(REFERENCE_MARK) {
            Some((path, reference)) => (path, Some(reference)),
            None => (written, None),
        };
        let Some((repository, item)) = path.rsplit_once(PATH_MARK) else {
            return Err(format!("`{written}` is not an item"));
        };
        registry::check_name(item)?;
        let mut asked = repository.to_string();
        if let Some(reference) = reference {
            asked.push(REFERENCE_MARK);
            asked.push_str(reference);
        }
        let key = format!("github:{asked}");
        let place = self.place_of(&key, || Registry::github(&asked))?;
        Ok((place, item.to_string()))
    }

    fn place_named(&mut self, name: &str) -> Result<usize, String> {
        let is_own = name == settings::OWN_NAME;
        if is_own && self.is_chosen_own {
            return Ok(CHOSEN);
        }
        if is_own {
            return self.place_of(PUBLIC_ADDRESS, || Registry::open(PUBLIC_ADDRESS));
        }
        settings::check_registry_name(name)?;
        self.read_settings()?;
        let named = self.named.get().and_then(|named| named.get(name)).cloned();
        let key = format!("{NAME_MARK}{name}");
        if let Some(registry) = named {
            return self.place_of(&key, || Registry::named(name, &registry));
        }
        self.place_listed(&key, name)
    }

    fn place_listed(&mut self, key: &str, name: &str) -> Result<usize, String> {
        let known = self.known_place(key);
        if let Some(place) = known {
            return Ok(place);
        }
        let own = self.place_named(settings::OWN_NAME)?;
        let registry = open_listed(&self.opened[own].registry, name)?;
        self.opened.push(Opened {
            key: key.to_string(),
            registry,
            listed_as: Some(name.to_string()),
        });
        Ok(self.opened.len() - 1)
    }

    fn read_settings(&self) -> Result<(), String> {
        let is_read = self.named.get().is_some();
        let Some(manifest) = &self.manifest else {
            return Ok(());
        };
        if is_read {
            return Ok(());
        }
        let named = settings::read(manifest)?;
        self.named.get_or_init(|| named);
        Ok(())
    }

    fn place_of(
        &mut self,
        key: &str,
        open: impl FnOnce() -> Result<Registry, String>,
    ) -> Result<usize, String> {
        let known = self.known_place(key);
        if let Some(place) = known {
            return Ok(place);
        }
        let registry = open()?;
        self.opened.push(Opened {
            key: key.to_string(),
            registry,
            listed_as: None,
        });
        Ok(self.opened.len() - 1)
    }

    fn known_place(&self, key: &str) -> Option<usize> {
        self.opened.iter().position(|opened| opened.key == key)
    }
}

#[cfg(test)]
mod tests {
    use std::env;
    use std::fs;
    use std::process;

    use serde_json::json;

    use super::*;

    /// Two folders of Leptos items: a copy of ndekoui, and a registry of somebody else.
    struct Sample {
        root: PathBuf,
    }

    impl Sample {
        fn new(name: &str) -> Self {
            let folder = format!("ndekoui-registries-{name}-{}", process::id());
            let root = env::temp_dir().join(folder);
            let sample = Self { root };
            sample.write_index("own", "ndekoui");
            sample.write_index("acme", "acme");
            sample.write_item("own", "button", &[]);
            sample.write_item("acme", "button", &[]);
            sample.write_item("acme", "card", &["button"]);
            sample
        }

        fn write(&self, path: &str, content: &str) {
            let path = self.root.join(path);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, content).unwrap();
        }

        fn write_index(&self, registry: &str, name: &str) {
            let index = json!({
                "name": name, "homepage": "https://acme.dev", "flavour": "leptos", "items": [],
            });
            self.write(&format!("{registry}/leptos/index.json"), &index.to_string());
        }

        fn write_item(&self, registry: &str, name: &str, needs: &[&str]) {
            let item = json!({
                "name": name, "type": "registry:ui", "flavour": "leptos",
                "registryDependencies": needs, "files": [],
            });
            self.write(&format!("{registry}/leptos/{name}.json"), &item.to_string());
        }

        fn items(&self, registry: &str, names: &[&str]) -> Result<Vec<Item>, String> {
            let folder = self.root.join(registry).display().to_string();
            let chosen = Registry::open(&folder)?;
            let mut registries = Registries::with(chosen, Flavour::Leptos, None)?;
            let names: Vec<String> = names.iter().map(|name| name.to_string()).collect();
            registries.items_with_needs(&names)
        }
    }

    impl Drop for Sample {
        fn drop(&mut self) {
            fs::remove_dir_all(&self.root).unwrap();
        }
    }

    #[test]
    fn a_bare_need_stays_in_the_registry_of_its_item() {
        let sample = Sample::new("bare");
        let items = sample.items("acme", &["card"]).unwrap();
        let names: Vec<&str> = items.iter().map(|item| item.name.as_str()).collect();
        assert_eq!(names, ["button", "card"]);
        assert!(items.iter().all(|item| item.origin.is_some()));
    }

    #[test]
    fn a_copy_of_ndekoui_answers_for_it() {
        let sample = Sample::new("copy");
        let address = format!("{PUBLIC_ADDRESS}leptos/button.json");
        let items = sample
            .items("own", &["button", "@ndeko/button", &address])
            .unwrap();
        assert_eq!(items.len(), 1);
        assert!(items[0].origin.is_none());
    }

    #[test]
    fn an_item_cannot_name_a_plain_http_address() {
        let sample = Sample::new("plain");
        sample.write_item("acme", "spy", &["http://127.0.0.1:9/leptos/x.json"]);
        let message = sample.items("acme", &["spy"]).err().unwrap();
        assert!(message.contains("over https only"), "{message}");
    }

    #[test]
    fn the_directory_answers_for_a_name_the_project_lacks() {
        let sample = Sample::new("listed");
        let listed = json!([
            { "name": "acme", "registry": "https://127.0.0.1:9/r" },
            { "name": "plain", "registry": "http://127.0.0.1:9/r" },
            { "name": "folder", "registry": sample.root.join("acme") },
        ]);
        sample.write("own/registries.json", &listed.to_string());

        let reached = sample.items("own", &["@acme/card"]).err().unwrap();
        assert!(
            reached.contains("https://127.0.0.1:9/r/leptos/card.json"),
            "{reached}"
        );
        for name in ["@plain/card", "@folder/card"] {
            let refused = sample.items("own", &[name]).err().unwrap();
            assert!(refused.contains("not an https one"), "{refused}");
        }
        let unknown = sample.items("own", &["@other/card"]).err().unwrap();
        assert!(unknown.contains("Neither the project"), "{unknown}");
    }

    #[test]
    fn an_item_says_that_the_directory_gave_its_registry() {
        let sample = Sample::new("origin");
        let own = sample.root.join("own").display().to_string();
        let acme = sample.root.join("acme").display().to_string();
        let chosen = Registry::open(&own).unwrap();
        let mut registries = Registries::with(chosen, Flavour::Leptos, None).unwrap();
        registries.opened.push(Opened {
            key: "@acme".to_string(),
            registry: Registry::open(&acme).unwrap(),
            listed_as: Some("acme".to_string()),
        });
        let item = registries.item("@acme/button").unwrap();
        let expected = format!("{acme}, @acme in ndekoui's directory");
        assert_eq!(item.origin, Some(expected));
    }

    #[test]
    fn the_project_wins_over_the_directory() {
        let sample = Sample::new("wins");
        let listed = json!([{ "name": "acme", "registry": "https://127.0.0.1:9/public" }]);
        sample.write("own/registries.json", &listed.to_string());
        sample.write(
            "Cargo.toml",
            "[package.metadata.ndekoui.registries]\nacme = \"https://127.0.0.1:9/project\"\n",
        );
        let folder = sample.root.join("own").display().to_string();
        let chosen = Registry::open(&folder).unwrap();
        let manifest = sample.root.join("Cargo.toml");
        let mut registries = Registries::with(chosen, Flavour::Leptos, Some(&manifest)).unwrap();
        let message = registries
            .items_with_needs(&["@acme/card".to_string()])
            .err()
            .unwrap();
        assert!(message.contains("9/project/leptos"), "{message}");
    }

    #[test]
    fn refuses_what_is_not_an_item() {
        let sample = Sample::new("names");
        for written in [
            "@acme",
            "@Acme/x",
            "@acme/../x",
            "acme/x",
            "https://acme.dev/r/dioxus/x.json",
            "https://acme.dev/r/leptos/x",
        ] {
            assert!(sample.items("own", &[written]).is_err(), "{written}");
        }
    }
}
