#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PathParts<'a> {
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
