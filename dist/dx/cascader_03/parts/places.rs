#![allow(dead_code, reason = "an item uses only some of the helpers")]

pub struct Place {
    pub name: &'static str,
    pub inside: &'static [Place],
}

const fn leaf(name: &'static str) -> Place {
    Place { name, inside: &[] }
}

pub static PLACES: [Place; 4] = [
    Place {
        name: "Coast",
        inside: &[
            Place {
                name: "Harbor Row",
                inside: &[leaf("Cold store"), leaf("Front shop"), leaf("Loading dock")],
            },
            Place {
                name: "Saltmarsh",
                inside: &[leaf("Market stall"), leaf("Smokehouse")],
            },
            leaf("Lighthouse kiosk"),
        ],
    },
    Place {
        name: "Hills",
        inside: &[
            Place {
                name: "Pinecrest",
                inside: &[leaf("School kitchen"), leaf("Orchard"), leaf("Jam room")],
            },
            Place {
                name: "Windmill Yard",
                inside: &[leaf("Grain loft"), leaf("Mill floor")],
            },
        ],
    },
    Place {
        name: "River",
        inside: &[
            Place {
                name: "Mill Bridge",
                inside: &[leaf("Bakehouse"), leaf("Boat landing"), leaf("Tea room")],
            },
            leaf("Lock house"),
        ],
    },
    Place {
        name: "Town",
        inside: &[leaf("Station kiosk"), leaf("Town hall cafe")],
    },
];

pub type Path = Vec<usize>;

pub fn places_at(path: &[usize]) -> &'static [Place] {
    let mut places: &'static [Place] = &PLACES;
    for index in path {
        let Some(place) = places.get(*index) else {
            return &[];
        };
        places = place.inside;
    }
    places
}

pub fn place_at(path: &[usize]) -> Option<&'static Place> {
    let (last, parents) = path.split_last()?;
    places_at(parents).get(*last)
}

pub fn is_leaf(path: &[usize]) -> bool {
    place_at(path).is_some_and(|place| place.inside.is_empty())
}

pub fn names_of(path: &[usize]) -> Vec<&'static str> {
    let ends = 1..=path.len();
    let places = ends.filter_map(|end| place_at(&path[..end]));
    places.map(|place| place.name).collect()
}

pub fn text_of(path: &[usize]) -> String {
    names_of(path).join(" / ")
}

pub fn child_of(path: &[usize], index: usize) -> Path {
    let mut child = path.to_vec();
    child.push(index);
    child
}

pub fn leaves_under(path: &[usize]) -> Vec<Path> {
    if is_leaf(path) {
        return vec![path.to_vec()];
    }
    let mut leaves = Vec::new();
    for index in 0..places_at(path).len() {
        leaves.extend(leaves_under(&child_of(path, index)));
    }
    leaves
}

pub fn key_of(path: &[usize]) -> String {
    let steps: Vec<String> = path.iter().map(usize::to_string).collect();
    steps.join("-")
}

pub fn columns_of(path: &[usize]) -> Vec<Path> {
    let ends = 0..=path.len();
    let parents = ends.map(|end| path[..end].to_vec());
    parents
        .filter(|parent| !places_at(parent).is_empty())
        .collect()
}

pub fn moved_path(path: &[usize], key: &str) -> Option<Path> {
    let Some((last, parents)) = path.split_last() else {
        return matches!(key, "ArrowDown" | "ArrowRight").then(|| vec![0]);
    };
    let count = places_at(parents).len();
    match key {
        "ArrowDown" => Some(child_of(parents, (last + 1) % count)),
        "ArrowUp" => Some(child_of(parents, (last + count - 1) % count)),
        "ArrowRight" if !is_leaf(path) => Some(child_of(path, 0)),
        "ArrowLeft" if !parents.is_empty() => Some(parents.to_vec()),
        "Home" => Some(child_of(parents, 0)),
        "End" => Some(child_of(parents, count - 1)),
        _ => None,
    }
}
