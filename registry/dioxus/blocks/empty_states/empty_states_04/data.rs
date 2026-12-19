#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SceneId {
    Runs,
    Inbox,
    Tools,
    Agents,
}

pub struct SceneCopy {
    pub id: SceneId,
    pub tab: &'static str,
    pub title: &'static str,
    pub description: &'static str,
    pub idle: &'static str,
    pub busy: &'static str,
    pub done: &'static str,
}

pub const SCENES: &[SceneCopy] = &[
    SceneCopy {
        id: SceneId::Runs,
        tab: "No runs",
        title: "No runs yet",
        description: "Runs appear here as soon as an agent starts one. Start the first and follow it step by step.",
        idle: "Start a run",
        busy: "Starting",
        done: "Started",
    },
    SceneCopy {
        id: SceneId::Inbox,
        tab: "Empty inbox",
        title: "Inbox zero",
        description: "Every request has an answer. New ones land here the moment they arrive.",
        idle: "Open the archive",
        busy: "Opening",
        done: "Opened",
    },
    SceneCopy {
        id: SceneId::Tools,
        tab: "No tools",
        title: "No tools connected",
        description: "Connect the tools your agents work in, and they can read and act on them with your approval.",
        idle: "Connect a tool",
        busy: "Connecting",
        done: "Connected",
    },
    SceneCopy {
        id: SceneId::Agents,
        tab: "No agents",
        title: "No agents yet",
        description: "An agent takes a job and works through it while you do something else. Add one to begin.",
        idle: "Add an agent",
        busy: "Adding",
        done: "Added",
    },
];

pub const FIRST_SCENE: SceneId = SceneId::Runs;
