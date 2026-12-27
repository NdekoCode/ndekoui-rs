pub const STORAGE_KEY: &str = "ndeko-ui:runner";

pub struct Runner {
    pub id: &'static str,
    prefix: &'static str,
}

pub const RUNNERS: &[Runner] = &[
    Runner {
        id: "ndekoui",
        prefix: "",
    },
    Runner {
        id: "npx",
        prefix: "npx ",
    },
    Runner {
        id: "pnpm",
        prefix: "pnpm dlx ",
    },
    Runner {
        id: "yarn",
        prefix: "yarn dlx ",
    },
    Runner {
        id: "bun",
        prefix: "bunx ",
    },
];

impl Runner {
    pub fn line(&self, command: &str) -> String {
        format!("{}{command}", self.prefix)
    }
}

pub fn runner_id_of(stored: Option<String>) -> String {
    let known = RUNNERS
        .iter()
        .find(|runner| stored.as_deref() == Some(runner.id));
    let runner = known.unwrap_or(&RUNNERS[0]);
    runner.id.to_string()
}
