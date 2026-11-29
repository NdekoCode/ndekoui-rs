//! The rules of ndekoui's `useFileUpload` hook: which picked or dropped
//! files it takes, the errors it shows for the others, and the sizes it
//! prints. The flavours keep the files and their previews; this module
//! only decides.
//!
//! ```
//! use ndekoui_core::file_upload::{FileFacts, UploadRules, plan_added};
//!
//! let rules = UploadRules {
//!     max_size: Some(1024),
//!     accept: "image/*".to_string(),
//!     ..UploadRules::default()
//! };
//! let picked = [FileFacts::new("notes.txt", 10, "text/plain")];
//! let plan = plan_added(&[], &picked, &rules);
//! assert!(plan.taken.is_empty());
//! assert_eq!(plan.errors, ["File \"notes.txt\" is not an accepted file type."]);
//! ```

use crate::js::js_number;

const BYTES_PER_UNIT: f64 = 1024.0;

/// The most decimals `toFixed` writes here; JavaScript allows 100, and a
/// size never needs that many.
const MAX_DECIMALS: usize = 20;

const SIZE_UNITS: [&str; 9] = ["Bytes", "KB", "MB", "GB", "TB", "PB", "EB", "ZB", "YB"];

/// Every type, as the hook's default `accept`.
pub const ANY_TYPE: &str = "*";

/// What the rules read of a file: its name, its size in bytes and its
/// media type.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FileFacts {
    pub name: String,
    pub size: u64,
    pub media_type: String,
}

impl FileFacts {
    pub fn new(name: impl Into<String>, size: u64, media_type: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            size,
            media_type: media_type.into(),
        }
    }
}

/// The options of the hook that decide which files it takes. `None`
/// stands for React's `Infinity`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UploadRules {
    pub max_files: Option<usize>,
    pub max_size: Option<u64>,
    /// A comma-separated list of extensions (`.png`), media types
    /// (`image/png`) and families (`image/*`), or `*` for any file.
    pub accept: String,
    pub multiple: bool,
}

impl Default for UploadRules {
    fn default() -> Self {
        Self {
            max_files: None,
            max_size: None,
            accept: ANY_TYPE.to_string(),
            multiple: false,
        }
    }
}

/// What an addition does, as the hook's `addFiles` decides it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AddPlan {
    /// Whether the files already taken go first, as a single-file upload
    /// empties itself before each addition.
    pub clears_first: bool,
    /// The positions, in the added files, of the ones taken.
    pub taken: Vec<usize>,
    /// The errors to show.
    pub errors: Vec<String>,
    /// Whether the whole addition is refused for passing `max_files`: the
    /// hook then keeps its files and its input as they were.
    pub is_refused: bool,
}

/// `x.toFixed(digits)` as JavaScript writes it: the nearest decimal, a
/// tie going to the larger one.
fn to_fixed(value: f64, digits: usize) -> String {
    // A double of at least one has at most 52 binary digits after its
    // point, so 60 decimal digits write it exactly.
    let exact = format!("{value:.60}");
    let Some((whole, fraction)) = exact.split_once('.') else {
        return exact;
    };
    let kept = &fraction[..digits];
    let next_digit = fraction.as_bytes()[digits];
    let rounds_up = next_digit >= b'5';
    let digits_text = format!("{whole}{kept}");
    let mut number: u128 = digits_text.parse().unwrap_or(0);
    if rounds_up {
        number += 1;
    }
    let text = number.to_string();
    if digits == 0 {
        return text;
    }
    let padded = format!("{text:0>width$}", width = digits + 1);
    let split_at = padded.len() - digits;
    let (integer, decimals) = padded.split_at(split_at);
    format!("{integer}.{decimals}")
}

/// `formatBytes`: the size in the largest unit that keeps it at one or
/// more, with at most `decimals` decimals and no space, such as `1.5KB`.
pub fn format_bytes(bytes: u64, decimals: i32) -> String {
    if bytes == 0 {
        return "0 Bytes".to_string();
    }
    let size = bytes as f64;
    let unit_index = (size.ln() / BYTES_PER_UNIT.ln()).floor();
    let asked_decimals = decimals.max(0) as usize;
    let kept_decimals = asked_decimals.min(MAX_DECIMALS);
    let unit_size = BYTES_PER_UNIT.powf(unit_index);
    let in_unit = size / unit_size;
    let fixed = to_fixed(in_unit, kept_decimals);
    let parsed: f64 = fixed.parse().unwrap_or(in_unit);
    let unit = SIZE_UNITS[unit_index as usize];
    let number = js_number(parsed);
    format!("{number}{unit}")
}

/// `formatBytes` with its default two decimals.
pub fn format_size(bytes: u64) -> String {
    format_bytes(bytes, 2)
}

/// The error for files over the size limit, as an addition reports it.
pub fn size_error_of(is_multiple: bool, max_size: u64) -> String {
    let readable_size = format_size(max_size);
    if is_multiple {
        return format!("Some files exceed the maximum size of {readable_size}.");
    }
    format!("File exceeds the maximum size of {readable_size}.")
}

/// The error for an addition past `max_files`.
pub fn count_error_of(max_files: usize) -> String {
    format!("You can only upload a maximum of {max_files} files.")
}

/// The extension the hook compares, with its dot: what follows the last
/// dot, or the whole name when it has none.
fn extension_of(name: &str) -> String {
    let last_part = name.rsplit('.').next().unwrap_or(name);
    format!(".{last_part}")
}

fn matches_accepted(accepted: &str, file: &FileFacts) -> bool {
    if accepted.starts_with('.') {
        let extension = extension_of(&file.name);
        return extension.to_lowercase() == accepted.to_lowercase();
    }
    if let Some(family) = accepted.strip_suffix("/*") {
        let base_type = family.split('/').next().unwrap_or(family);
        let prefix = format!("{base_type}/");
        return file.media_type.starts_with(&prefix);
    }
    file.media_type == accepted
}

/// Whether `accept` takes the file: `*` takes any.
pub fn is_accepted(accept: &str, file: &FileFacts) -> bool {
    if accept == ANY_TYPE {
        return true;
    }
    let mut accepted_types = accept.split(',').map(str::trim);
    accepted_types.any(|accepted| matches_accepted(accepted, file))
}

fn is_over_size(file: &FileFacts, max_size: Option<u64>) -> bool {
    let Some(limit) = max_size else {
        return false;
    };
    file.size > limit
}

/// `validateFile`: the error for one file, or `None` when it is taken.
pub fn file_error_of(file: &FileFacts, rules: &UploadRules) -> Option<String> {
    if let Some(limit) = rules.max_size {
        let is_too_large = file.size > limit;
        if is_too_large {
            let readable_size = format_size(limit);
            let name = &file.name;
            return Some(format!(
                "File \"{name}\" exceeds the maximum size of {readable_size}."
            ));
        }
    }
    let is_taken = is_accepted(&rules.accept, file);
    if !is_taken {
        let name = &file.name;
        return Some(format!("File \"{name}\" is not an accepted file type."));
    }
    None
}

fn is_same_file(first: &FileFacts, second: &FileFacts) -> bool {
    let has_same_name = first.name == second.name;
    let has_same_size = first.size == second.size;
    has_same_name && has_same_size
}

fn is_duplicate(file: &FileFacts, existing: &[FileFacts]) -> bool {
    existing.iter().any(|taken| is_same_file(taken, file))
}

fn passes_count(existing_count: usize, added_count: usize, rules: &UploadRules) -> bool {
    if !rules.multiple {
        return true;
    }
    let Some(limit) = rules.max_files else {
        return true;
    };
    let total = existing_count + added_count;
    total <= limit
}

/// `addFiles`: which of `added` join `existing`, and the errors to show.
/// A multiple upload skips a file it already has (same name and size) and
/// refuses the whole addition past `max_files`; a single upload empties
/// itself first. `existing` is what the hook held before the addition,
/// as React's closure reads it.
pub fn plan_added(existing: &[FileFacts], added: &[FileFacts], rules: &UploadRules) -> AddPlan {
    let clears_first = !rules.multiple;
    let mut plan = AddPlan {
        clears_first,
        ..AddPlan::default()
    };
    let fits = passes_count(existing.len(), added.len(), rules);
    if !fits {
        let limit = rules.max_files.unwrap_or_default();
        plan.errors.push(count_error_of(limit));
        plan.is_refused = true;
        return plan;
    }
    for (position, file) in added.iter().enumerate() {
        let skips_duplicate = rules.multiple && is_duplicate(file, existing);
        if skips_duplicate {
            continue;
        }
        let is_too_large = is_over_size(file, rules.max_size);
        if is_too_large {
            let limit = rules.max_size.unwrap_or_default();
            plan.errors.push(size_error_of(rules.multiple, limit));
            continue;
        }
        let error = file_error_of(file, rules);
        match error {
            Some(message) => plan.errors.push(message),
            None => plan.taken.push(position),
        }
    }
    plan
}

#[cfg(test)]
mod tests {
    use super::*;

    fn image(name: &str, size: u64) -> FileFacts {
        FileFacts::new(name, size, "image/png")
    }

    #[test]
    fn formats_bytes_as_react_does() {
        assert_eq!(format_bytes(0, 2), "0 Bytes");
        assert_eq!(format_bytes(512, 2), "512Bytes");
        assert_eq!(format_bytes(1536, 2), "1.5KB");
        assert_eq!(format_bytes(2 * 1024 * 1024, 2), "2MB");
        assert_eq!(format_bytes(1_234_567, 2), "1.18MB");
        assert_eq!(format_bytes(1_234_567, 0), "1MB");
        assert_eq!(format_bytes(1_234_567, -3), "1MB");
    }

    #[test]
    fn rounds_a_tie_up_as_to_fixed_does() {
        // 1.125 is exact in binary: JavaScript gives 1.13, round-half-even 1.12.
        assert_eq!(to_fixed(1.125, 2), "1.13");
        // 1.005 is just under in binary, so it stays 1.00.
        assert_eq!(to_fixed(1.005, 2), "1.00");
        assert_eq!(to_fixed(1023.996, 2), "1024.00");
        assert_eq!(to_fixed(2.5, 0), "3");
        assert_eq!(format_bytes(1_152, 2), "1.13KB");
    }

    #[test]
    fn checks_accepted_types() {
        let png = image("Photo.PNG", 10);
        assert!(is_accepted("*", &png));
        assert!(is_accepted(".png", &png));
        assert!(is_accepted("image/*", &png));
        assert!(is_accepted("application/pdf, image/png", &png));
        assert!(!is_accepted("image/jpeg", &png));
        assert!(!is_accepted("video/*", &png));
        let bare = FileFacts::new("Makefile", 10, "");
        assert!(is_accepted(".Makefile", &bare));
        assert!(is_accepted("", &bare));
    }

    #[test]
    fn reports_one_file_error() {
        let rules = UploadRules {
            max_size: Some(1024),
            accept: "image/*".to_string(),
            ..UploadRules::default()
        };
        let large = image("large.png", 4096);
        let text = FileFacts::new("notes.txt", 10, "text/plain");
        let large_error = file_error_of(&large, &rules);
        assert_eq!(
            large_error.as_deref(),
            Some("File \"large.png\" exceeds the maximum size of 1KB.")
        );
        let text_error = file_error_of(&text, &rules);
        assert_eq!(
            text_error.as_deref(),
            Some("File \"notes.txt\" is not an accepted file type.")
        );
        assert_eq!(file_error_of(&image("small.png", 10), &rules), None);
    }

    #[test]
    fn single_upload_clears_first() {
        let rules = UploadRules::default();
        let existing = [image("old.png", 10)];
        let added = [image("old.png", 10), image("new.png", 20)];
        let plan = plan_added(&existing, &added, &rules);
        assert!(plan.clears_first);
        assert_eq!(plan.taken, [0, 1]);
        assert!(plan.errors.is_empty());
    }

    #[test]
    fn multiple_upload_skips_duplicates() {
        let rules = UploadRules {
            multiple: true,
            ..UploadRules::default()
        };
        let existing = [image("old.png", 10)];
        let added = [image("old.png", 10), image("old.png", 11)];
        let plan = plan_added(&existing, &added, &rules);
        assert!(!plan.clears_first);
        assert_eq!(plan.taken, [1]);
    }

    #[test]
    fn refuses_an_addition_past_max_files() {
        let rules = UploadRules {
            multiple: true,
            max_files: Some(2),
            ..UploadRules::default()
        };
        let existing = [image("a.png", 1)];
        let added = [image("b.png", 2), image("c.png", 3)];
        let plan = plan_added(&existing, &added, &rules);
        assert!(plan.taken.is_empty());
        assert!(plan.is_refused);
        assert_eq!(plan.errors, ["You can only upload a maximum of 2 files."]);
    }

    #[test]
    fn single_upload_ignores_max_files() {
        let rules = UploadRules {
            max_files: Some(0),
            ..UploadRules::default()
        };
        let plan = plan_added(&[], &[image("a.png", 1)], &rules);
        assert_eq!(plan.taken, [0]);
    }

    #[test]
    fn reports_oversized_files_with_the_addition_wording() {
        let single = UploadRules {
            max_size: Some(1024),
            ..UploadRules::default()
        };
        let plan = plan_added(&[], &[image("big.png", 2048)], &single);
        assert_eq!(plan.errors, ["File exceeds the maximum size of 1KB."]);
        let multiple = UploadRules {
            multiple: true,
            ..single
        };
        let added = [image("big.png", 2048), image("ok.png", 10)];
        let plan = plan_added(&[], &added, &multiple);
        assert_eq!(plan.taken, [1]);
        assert_eq!(plan.errors, ["Some files exceed the maximum size of 1KB."]);
    }
}
