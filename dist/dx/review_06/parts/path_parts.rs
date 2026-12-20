//! The folder and the name of a file path, as the review group's
//! `pathPartsOf`.

/// A path split after its last slash: `src/billing/` and `fee.ts`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PathParts<'a> {
    /// Everything up to the last slash, the slash included, or empty.
    pub folder: &'a str,
    pub name: &'a str,
}

pub fn path_parts_of(path: &str) -> PathParts<'_> {
    let Some(slash) = path.rfind('/') else {
        return PathParts {
            folder: "",
            name: path,
        };
    };
    let name_start = slash + 1;
    let (folder, name) = path.split_at(name_start);
    PathParts { folder, name }
}
