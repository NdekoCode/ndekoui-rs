//! The examples under the help of each command.

pub const ALL: &str = "\
Examples:
  ndekoui init                  Set up this project, or make a new one
  ndekoui add button dialog-01  Add two items, with what they need
  ndekoui update                Take the latest version of your items
  ndekoui search date picker    Find an item

`ndekoui <command> --help` shows the options and examples of a command.
Guides and items: https://rs.ndekocode.dev/docs";

pub const INIT: &str = "\
Examples:
  ndekoui init                             Set up the project of this folder
  ndekoui init my-app                      Make a project, and ask for its framework
  ndekoui init my-app --template dioxus    Make a Dioxus project
  ndekoui init --dry-run                   Show what would be written";

pub const ADD: &str = "\
Examples:
  ndekoui add                     Look for an item, then pick it
  ndekoui add button dialog-01    Add two items, with what they need
  ndekoui add button --diff       Compare your button with the registry's
  ndekoui add @acme/card          Add an item of another registry";

pub const UPDATE: &str = "\
Examples:
  ndekoui update              Update each ndekoui item, and the crate in Cargo.toml
  ndekoui update button       Update one item
  ndekoui update --diff       Show what would change, and write nothing
  ndekoui update @acme/card   Update an item of another registry

A file you changed is replaced only when you say yes, or with --overwrite.";

pub const INFO: &str = "\
Examples:
  ndekoui info    Show the versions, the items and whether an update exists";

pub const SEARCH: &str = "\
Examples:
  ndekoui search date picker
  ndekoui search pricing --limit 5
  ndekoui search chart --flavour gpui    Outside a project";

pub const LIST: &str = "\
Examples:
  ndekoui list
  ndekoui list --flavour leptos      Outside a project
  ndekoui list --registry @acme      The items of another registry";

pub const VIEW: &str = "\
Examples:
  ndekoui view button
  ndekoui view @acme/card    Read an item of another registry before you add it";

pub const DOCS: &str = "\
Examples:
  ndekoui docs           The guides
  ndekoui docs button    The page of an item";

pub const MCP: &str = "\
Examples:
  ndekoui mcp init --client claude    Connect Claude Code to the registry
  ndekoui mcp init --client cursor    Connect Cursor";

pub const BUILD: &str = "\
Examples:
  ndekoui build                Build ./registry.json
  ndekoui build --dry-run      Check it, and write nothing";

pub const CHECK: &str = "\
Examples:
  ndekoui check --registry ./public/r
  ndekoui check --registry github:acme/ui";
