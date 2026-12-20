//! The teams of the teams demos.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Team {
    pub id: &'static str,
    pub name: &'static str,
    /// The colour the team picked for its tile.
    pub color: &'static str,
    pub member_ids: &'static [&'static str],
    pub member_count: usize,
}

pub const TEAMS: [Team; 5] = [
    Team {
        id: "atlas",
        name: "Atlas Redesign",
        color: "var(--info)",
        member_ids: &["amara", "leo", "sana", "tomas", "mei", "jonas"],
        member_count: 6,
    },
    Team {
        id: "field",
        name: "Field App",
        color: "var(--success)",
        member_ids: &["leo", "sana", "jonas"],
        member_count: 5,
    },
    Team {
        id: "growth",
        name: "Growth",
        color: "var(--warning)",
        member_ids: &["mei", "amara"],
        member_count: 4,
    },
    Team {
        id: "platform",
        name: "Platform",
        color: "var(--primary)",
        member_ids: &["sana", "tomas", "jonas"],
        member_count: 7,
    },
    Team {
        id: "research",
        name: "Research",
        color: "var(--muted-foreground)",
        member_ids: &["mei"],
        member_count: 1,
    },
];

pub fn member_count_label_of(count: usize) -> String {
    if count == 1 {
        return "1 member".to_string();
    }
    format!("{count} members")
}
