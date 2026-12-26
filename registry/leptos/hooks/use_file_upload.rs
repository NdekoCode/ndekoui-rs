#![allow(dead_code, reason = "a project calls it where it draws an upload")]

use leptos::ev::{DragEvent, Event};
use leptos::html;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::js_sys::{Date, Math, Number};
use leptos::web_sys::{FileList, Node, Url};
use ndekoui_leptos::file_drop::{File, take_picked_files};
use ndekoui_leptos::file_upload::{self, FileFacts, UploadRules, plan_added};

const RANDOM_RADIX: u8 = 36;

const IMAGE_FAMILY: &str = "image/";

pub fn format_bytes(bytes: u64, decimals: i32) -> String {
    file_upload::format_bytes(bytes, decimals)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FileMetadata {
    pub name: String,
    pub size: u64,
    pub media_type: String,
    pub url: String,
    pub id: String,
}

#[derive(Clone, Debug, PartialEq)]
pub enum UploadedFile {
    Picked(File),
    Stored(FileMetadata),
}

impl UploadedFile {
    pub fn name(&self) -> String {
        match self {
            Self::Picked(file) => file.name(),
            Self::Stored(metadata) => metadata.name.clone(),
        }
    }

    pub fn size(&self) -> u64 {
        match self {
            Self::Picked(file) => file.size() as u64,
            Self::Stored(metadata) => metadata.size,
        }
    }

    pub fn media_type(&self) -> String {
        match self {
            Self::Picked(file) => file.type_(),
            Self::Stored(metadata) => metadata.media_type.clone(),
        }
    }

    fn facts(&self) -> FileFacts {
        FileFacts::new(self.name(), self.size(), self.media_type())
    }

    fn owns_image_preview(&self) -> bool {
        let Self::Picked(file) = self else {
            return false;
        };
        let media_type = file.type_();
        media_type.starts_with(IMAGE_FAMILY)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct FileWithPreview {
    pub file: UploadedFile,
    pub id: String,
    pub preview: Option<String>,
}

impl FileWithPreview {
    fn revoke_preview(&self) {
        let owns_preview = self.file.owns_image_preview();
        if !owns_preview {
            return;
        }
        let Some(preview) = &self.preview else {
            return;
        };
        let _ = Url::revoke_object_url(preview);
    }
}

#[derive(Clone)]
pub struct FileUploadOptions {
    pub max_files: Option<usize>,
    pub max_size: Option<u64>,
    pub accept: String,
    pub multiple: bool,
    pub initial_files: Vec<FileMetadata>,
    pub on_files_change: Option<Callback<Vec<FileWithPreview>>>,
    pub on_files_added: Option<Callback<Vec<FileWithPreview>>>,
}

impl Default for FileUploadOptions {
    fn default() -> Self {
        let rules = UploadRules::default();
        Self {
            max_files: rules.max_files,
            max_size: rules.max_size,
            accept: rules.accept,
            multiple: rules.multiple,
            initial_files: Vec::new(),
            on_files_change: None,
            on_files_added: None,
        }
    }
}

#[derive(Clone, Copy)]
pub struct FileUploadState {
    pub files: Signal<Vec<FileWithPreview>, LocalStorage>,
    pub is_dragging: Signal<bool>,
    pub errors: Signal<Vec<String>>,
}

#[derive(Clone, Copy)]
pub struct FileUploadActions {
    files: RwSignal<Vec<FileWithPreview>, LocalStorage>,
    is_dragging: RwSignal<bool>,
    errors: RwSignal<Vec<String>>,
    rules: StoredValue<UploadRules>,
    on_files_change: Option<Callback<Vec<FileWithPreview>>>,
    on_files_added: Option<Callback<Vec<FileWithPreview>>>,
    input: NodeRef<html::Input>,
}

fn unique_id_of(name: &str) -> String {
    let now = Date::now();
    let random = Math::random();
    let random_number = Number::from(random);
    let random_js_text = random_number.to_string_with_radix(RANDOM_RADIX);
    let random_text: String = random_js_text.map(String::from).unwrap_or_default();
    let suffix: String = random_text.chars().skip(2).take(7).collect();
    format!("{name}-{now}-{suffix}")
}

fn with_preview(file: File) -> FileWithPreview {
    let name = file.name();
    let id = unique_id_of(&name);
    let preview = Url::create_object_url_with_blob(&file).ok();
    FileWithPreview {
        file: UploadedFile::Picked(file),
        id,
        preview,
    }
}

fn stored(metadata: FileMetadata) -> FileWithPreview {
    let id = metadata.id.clone();
    let preview = Some(metadata.url.clone());
    FileWithPreview {
        file: UploadedFile::Stored(metadata),
        id,
        preview,
    }
}

fn files_of(list: &FileList) -> Vec<File> {
    let count = list.length();
    (0..count).filter_map(|index| list.get(index)).collect()
}

fn dropped_files(event: &DragEvent) -> Vec<File> {
    let transfer = event.data_transfer();
    let list = transfer.and_then(|transfer| transfer.files());
    let Some(list) = list else {
        return Vec::new();
    };
    files_of(&list)
}

fn facts_of_kept(files: &[FileWithPreview]) -> Vec<FileFacts> {
    files.iter().map(|kept| kept.file.facts()).collect()
}

fn facts_of_file(file: &File) -> FileFacts {
    let size = file.size() as u64;
    FileFacts::new(file.name(), size, file.type_())
}

fn revoke_all(files: &[FileWithPreview]) {
    for file in files {
        file.revoke_preview();
    }
}

fn stop_drag(event: &DragEvent) {
    event.prevent_default();
    event.stop_propagation();
}

impl FileUploadActions {
    fn tell_change(self, files: &[FileWithPreview]) {
        let Some(on_files_change) = self.on_files_change else {
            return;
        };
        on_files_change.run(files.to_vec());
    }

    fn empty_input(self) {
        let Some(input) = self.input.get_untracked() else {
            return;
        };
        input.set_value("");
    }

    pub fn add_files(self, added: Vec<File>) {
        if added.is_empty() {
            return;
        }
        self.errors.set(Vec::new());
        let rules = self.rules.get_value();
        let existing = self.files.with_untracked(|files| facts_of_kept(files));
        let added_facts: Vec<FileFacts> = added.iter().map(facts_of_file).collect();
        let plan = plan_added(&existing, &added_facts, &rules);
        if plan.clears_first {
            self.clear_files();
        }
        if plan.is_refused {
            self.errors.set(plan.errors);
            return;
        }
        let taken: Vec<FileWithPreview> = plan
            .taken
            .iter()
            .map(|position| with_preview(added[*position].clone()))
            .collect();
        let has_taken = !taken.is_empty();
        let has_errors = !plan.errors.is_empty();
        if has_taken {
            if let Some(on_files_added) = self.on_files_added {
                on_files_added.run(taken.clone());
            }
            let mut next_files = taken;
            if rules.multiple {
                let mut kept = self.files.get_untracked();
                kept.append(&mut next_files);
                next_files = kept;
            }
            self.tell_change(&next_files);
            self.files.set(next_files);
            self.errors.set(plan.errors);
        } else if has_errors {
            self.errors.set(plan.errors);
        }
        self.empty_input();
    }

    pub fn remove_file(self, id: &str) {
        let mut files = self.files.get_untracked();
        let removed = files.iter().find(|file| file.id == id);
        if let Some(removed) = removed {
            removed.revoke_preview();
        }
        files.retain(|file| file.id != id);
        self.tell_change(&files);
        self.files.set(files);
        self.errors.set(Vec::new());
    }

    pub fn clear_files(self) {
        self.files.with_untracked(|files| revoke_all(files));
        self.empty_input();
        self.tell_change(&[]);
        self.files.set(Vec::new());
        self.errors.set(Vec::new());
    }

    pub fn clear_errors(self) {
        self.errors.set(Vec::new());
    }

    pub fn handle_drag_enter(self, event: &DragEvent) {
        stop_drag(event);
        self.is_dragging.set(true);
    }

    pub fn handle_drag_leave(self, event: &DragEvent) {
        stop_drag(event);
        let zone = event.current_target();
        let zone_node = zone.and_then(|zone| zone.dyn_into::<Node>().ok());
        let entered = event.related_target();
        let entered_node = entered.and_then(|entered| entered.dyn_into::<Node>().ok());
        let Some(zone_node) = zone_node else {
            self.is_dragging.set(false);
            return;
        };
        let is_inside = zone_node.contains(entered_node.as_ref());
        if is_inside {
            return;
        }
        self.is_dragging.set(false);
    }

    pub fn handle_drag_over(self, event: &DragEvent) {
        stop_drag(event);
    }

    pub fn handle_drop(self, event: &DragEvent) {
        stop_drag(event);
        self.is_dragging.set(false);
        let input = self.input.get_untracked();
        let is_disabled = input.is_some_and(|input| input.disabled());
        if is_disabled {
            return;
        }
        let mut dropped = dropped_files(event);
        if dropped.is_empty() {
            return;
        }
        let is_multiple = self.rules.with_value(|rules| rules.multiple);
        if !is_multiple {
            dropped.truncate(1);
        }
        self.add_files(dropped);
    }

    pub fn handle_file_change(self, event: &Event) {
        let picked = take_picked_files(event);
        if picked.is_empty() {
            return;
        }
        self.add_files(picked);
    }

    pub fn open_file_dialog(self) {
        let Some(input) = self.input.get_untracked() else {
            return;
        };
        input.click();
    }

    pub fn input_ref(self) -> NodeRef<html::Input> {
        self.input
    }

    pub fn accept(self) -> String {
        self.rules.with_value(|rules| rules.accept.clone())
    }

    pub fn multiple(self) -> bool {
        self.rules.with_value(|rules| rules.multiple)
    }
}

pub fn use_file_upload(options: FileUploadOptions) -> (FileUploadState, FileUploadActions) {
    let rules = UploadRules {
        max_files: options.max_files,
        max_size: options.max_size,
        accept: options.accept,
        multiple: options.multiple,
    };
    let initial_files: Vec<FileWithPreview> =
        options.initial_files.into_iter().map(stored).collect();
    let files = RwSignal::new_local(initial_files);
    let is_dragging = RwSignal::new(false);
    let errors = RwSignal::new(Vec::new());
    let actions = FileUploadActions {
        files,
        is_dragging,
        errors,
        rules: StoredValue::new(rules),
        on_files_change: options.on_files_change,
        on_files_added: options.on_files_added,
        input: NodeRef::new(),
    };
    let state = FileUploadState {
        files: files.into(),
        is_dragging: is_dragging.into(),
        errors: errors.into(),
    };
    (state, actions)
}
