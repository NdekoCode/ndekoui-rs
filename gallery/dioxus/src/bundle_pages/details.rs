use super::{BundleDetails, BundleGroup};

#[rustfmt::skip]
pub const BUNDLE_GROUPS: &[BundleGroup] = &[
    BundleGroup {
        kind: "blocks",
        slug: "agent-chat",
        name: "Agent chat",
    },
    BundleGroup {
        kind: "blocks",
        slug: "agent-ops",
        name: "Agent operations",
    },
    BundleGroup {
        kind: "blocks",
        slug: "agent-review",
        name: "Agent review",
    },
    BundleGroup {
        kind: "blocks",
        slug: "ai-data",
        name: "AI data",
    },
    BundleGroup {
        kind: "blocks",
        slug: "ai-product",
        name: "AI product",
    },
    BundleGroup {
        kind: "blocks",
        slug: "app-shells",
        name: "App shells",
    },
    BundleGroup {
        kind: "blocks",
        slug: "auth",
        name: "Auth",
    },
    BundleGroup {
        kind: "blocks",
        slug: "automations",
        name: "Automations",
    },
    BundleGroup {
        kind: "blocks",
        slug: "billing",
        name: "Billing",
    },
    BundleGroup {
        kind: "blocks",
        slug: "blog",
        name: "Blog",
    },
    BundleGroup {
        kind: "blocks",
        slug: "boards",
        name: "Boards",
    },
    BundleGroup {
        kind: "blocks",
        slug: "calendars",
        name: "Calendars",
    },
    BundleGroup {
        kind: "blocks",
        slug: "changelog",
        name: "Changelog",
    },
    BundleGroup {
        kind: "blocks",
        slug: "chat",
        name: "Chat",
    },
    BundleGroup {
        kind: "blocks",
        slug: "contact",
        name: "Contact",
    },
    BundleGroup {
        kind: "blocks",
        slug: "ctas",
        name: "Calls to action",
    },
    BundleGroup {
        kind: "blocks",
        slug: "dashboards",
        name: "Dashboards",
    },
    BundleGroup {
        kind: "blocks",
        slug: "docs",
        name: "Docs",
    },
    BundleGroup {
        kind: "blocks",
        slug: "empty-states",
        name: "Empty states",
    },
    BundleGroup {
        kind: "blocks",
        slug: "error-pages",
        name: "Error pages",
    },
    BundleGroup {
        kind: "blocks",
        slug: "faqs",
        name: "FAQ",
    },
    BundleGroup {
        kind: "blocks",
        slug: "features",
        name: "Features",
    },
    BundleGroup {
        kind: "blocks",
        slug: "filters",
        name: "Filters",
    },
    BundleGroup {
        kind: "blocks",
        slug: "footers",
        name: "Footers",
    },
    BundleGroup {
        kind: "blocks",
        slug: "headers",
        name: "Headers",
    },
    BundleGroup {
        kind: "blocks",
        slug: "help-center",
        name: "Help center",
    },
    BundleGroup {
        kind: "blocks",
        slug: "heroes",
        name: "Heroes",
    },
    BundleGroup {
        kind: "blocks",
        slug: "integrations",
        name: "Integrations",
    },
    BundleGroup {
        kind: "blocks",
        slug: "legal",
        name: "Legal",
    },
    BundleGroup {
        kind: "blocks",
        slug: "logo-clouds",
        name: "Logo clouds",
    },
    BundleGroup {
        kind: "blocks",
        slug: "maps",
        name: "Maps",
    },
    BundleGroup {
        kind: "blocks",
        slug: "notifications",
        name: "Notifications",
    },
    BundleGroup {
        kind: "blocks",
        slug: "onboarding",
        name: "Onboarding",
    },
    BundleGroup {
        kind: "blocks",
        slug: "page-headers",
        name: "Page headers",
    },
    BundleGroup {
        kind: "blocks",
        slug: "pricing",
        name: "Pricing",
    },
    BundleGroup {
        kind: "blocks",
        slug: "search",
        name: "Search",
    },
    BundleGroup {
        kind: "blocks",
        slug: "settings",
        name: "Settings",
    },
    BundleGroup {
        kind: "blocks",
        slug: "stats",
        name: "Stats",
    },
    BundleGroup {
        kind: "blocks",
        slug: "task-detail",
        name: "Task detail",
    },
    BundleGroup {
        kind: "blocks",
        slug: "task-lists",
        name: "Task lists",
    },
    BundleGroup {
        kind: "blocks",
        slug: "team",
        name: "Team",
    },
    BundleGroup {
        kind: "blocks",
        slug: "team-sections",
        name: "Team sections",
    },
    BundleGroup {
        kind: "blocks",
        slug: "testimonials",
        name: "Testimonials",
    },
    BundleGroup {
        kind: "blocks",
        slug: "workflows",
        name: "Workflows",
    },
    BundleGroup {
        kind: "blocks",
        slug: "ai-studio",
        name: "AI studio",
    },
    BundleGroup {
        kind: "blocks",
        slug: "crypto",
        name: "Crypto",
    },
    BundleGroup {
        kind: "blocks",
        slug: "trading",
        name: "Trading",
    },
    BundleGroup {
        kind: "templates",
        slug: "agent-operations",
        name: "Agent operations",
    },
    BundleGroup {
        kind: "templates",
        slug: "agent-workspaces",
        name: "Agent workspaces",
    },
    BundleGroup {
        kind: "templates",
        slug: "auth",
        name: "Auth",
    },
    BundleGroup {
        kind: "templates",
        slug: "changelog",
        name: "Changelog",
    },
    BundleGroup {
        kind: "templates",
        slug: "chat",
        name: "Chat",
    },
    BundleGroup {
        kind: "templates",
        slug: "contact",
        name: "Contact",
    },
    BundleGroup {
        kind: "templates",
        slug: "dashboards",
        name: "Dashboards",
    },
    BundleGroup {
        kind: "templates",
        slug: "docs",
        name: "Docs",
    },
    BundleGroup {
        kind: "templates",
        slug: "inbox",
        name: "Inbox",
    },
    BundleGroup {
        kind: "templates",
        slug: "landing-pages",
        name: "Landing pages",
    },
    BundleGroup {
        kind: "templates",
        slug: "pricing",
        name: "Pricing",
    },
    BundleGroup {
        kind: "templates",
        slug: "settings",
        name: "Settings",
    },
    BundleGroup {
        kind: "templates",
        slug: "team-workspace",
        name: "Team workspace",
    },
    BundleGroup {
        kind: "templates",
        slug: "workflow-builder",
        name: "Workflow builder",
    },
    BundleGroup {
        kind: "templates",
        slug: "apps",
        name: "Apps",
    },
    BundleGroup {
        kind: "templates",
        slug: "auth-flows",
        name: "Auth flows",
    },
];

#[rustfmt::skip]
pub const BUNDLE_DETAILS: &[BundleDetails] = &[
    BundleDetails {
        name: "agent-chat-01",
        description: "A conversation that thinks, reads its sources and streams, with the plan checking itself off beside it: when the agent needs a yes, the field you were typing in becomes the request and turns back once you answer.",
        preview_height: Some(720),
    },
    BundleDetails {
        name: "agent-chat-02",
        description: "A chat beside the code an agent wrote, in panels you resize: the revision lands in place and only its new lines light up, with versions, a Changes view, Copy and Apply, and a sheet you drag down on phones.",
        preview_height: Some(720),
    },
    BundleDetails {
        name: "agent-chat-03",
        description: "Someone says what should happen, the assistant checks off its work in the chat and three cards type their own fields on a canvas, one after the other, until Run it becomes Live.",
        preview_height: Some(760),
    },
    BundleDetails {
        name: "agent-chat-04",
        description: "A voice call whose disc breathes with whoever speaks while the page beside it fills in: notes as they are said, to-dos with an owner and a date, and the ones the assistant does tick themselves, with Undo.",
        preview_height: Some(720),
    },
    BundleDetails {
        name: "agent-ops-01",
        description: "A day of agents at a glance: totals that roll between Today and 7 days, requests approved in place, a fleet whose rows unfold their sub-agents, and when the last request leaves a check draws itself where the list was.",
        preview_height: Some(900),
    },
    BundleDetails {
        name: "agent-ops-02",
        description: "A candidate prompt against the one in production: Run evals fills the grid cell by cell while the pass rate rolls, a regression opens both replies side by side with the failing part marked, and Ship waits until each one is decided.",
        preview_height: Some(920),
    },
    BundleDetails {
        name: "agent-ops-03",
        description: "A status page for an AI product: one uptime bar per service read day by day, p50 and p95 lines that glide to the service you pick, and an incident that writes its updates until the orb turns green again.",
        preview_height: Some(940),
    },
    BundleDetails {
        name: "agent-ops-04",
        description: "The servers an agent can reach, each unfolding its tools with Enabled and Ask first switches: Reconnect becomes a spinner then Connected, and the Add server dialog resizes from Testing to Failed with the reason, then to Connected with its tools.",
        preview_height: Some(820),
    },
    BundleDetails {
        name: "agent-ops-05",
        description: "Pick an editor and its exact config crossfades in, Remote or Local and the project switch light the lines they change, and after Copy the edge of the card takes the colour of that editor and waits for its first connection.",
        preview_height: Some(620),
    },
    BundleDetails {
        name: "agent-ops-06",
        description: "Endpoints beside the detail of the one you pick: a failed delivery opens its response, payload and headers, Retry turns into a spinner then Delivered while the delivery rate rolls back up, and a new endpoint shows its signing secret once.",
        preview_height: Some(900),
    },
    BundleDetails {
        name: "agent-ops-07",
        description: "One agent on a card, with its model, instructions, tools and knowledge files that upload, and a Test tab that answers: Publish opens what changed and three sample prompts that run, fails once, then Retry draws the check of the new live version.",
        preview_height: Some(860),
    },
    BundleDetails {
        name: "agent-ops-08",
        description: "A run as three lanes: when an agent hands in its work the card travels to Needs review, Approve sends it on to Done, Request changes sends it back with a note, and cards also move by drag or from their menu.",
        preview_height: Some(720),
    },
    BundleDetails {
        name: "agent-ops-09",
        description: "A pivot table over agent runs: a field chip flies from the list into Rows, Columns, Values or Filters and the shaded table regroups while it is still held, with subtotals, folding groups, Swap, a CSV export and a question box that fills the wells.",
        preview_height: Some(880),
    },
    BundleDetails {
        name: "agent-review-01",
        description: "A task laid out like an issue: the status chip rolls from Planned to Merged while the activity grows, one approval starts the work, a failed check is re-run and Merge becomes Merging, then Merged.",
        preview_height: Some(860),
    },
    BundleDetails {
        name: "agent-review-02",
        description: "A file diff where a comment on a line gets a reply with a suggested change: Apply suggestion becomes Applied in a commit, the new lines light up in the file and the thread folds once resolved.",
        preview_height: Some(860),
    },
    BundleDetails {
        name: "agent-review-03",
        description: "A purchase order beside the typed fields read from it: values stream in with a confidence, a thread draws from a value to its box on the page, doubtful values wait for a confirm or an edit and Accept all becomes Saved.",
        preview_height: Some(780),
    },
    BundleDetails {
        name: "agent-review-04",
        description: "An agent working in a browser drawn on the page: its named pointer glides from one control to the next, every action is a frame you can scrub back to, you can pause or take over, and the payment waits for your yes.",
        preview_height: Some(760),
    },
    BundleDetails {
        name: "agent-review-05",
        description: "Two agents edit a brief like teammates: a named pointer glides to a paragraph and its suggestion types itself in as a tracked change, a margin comment arrives after a typing mark, and a table lists every change.",
        preview_height: Some(760),
    },
    BundleDetails {
        name: "ai-data-01",
        description: "A customer table you ask in plain words: the question lands as chips you take off one by one while the count rolls, with saved views, sorting, pages, a bulk bar that picks an owner in place and a summary that unfolds under its row word by word.",
        preview_height: Some(900),
    },
    BundleDetails {
        name: "ai-data-02",
        description: "A week of three calendars that finds the time: ask for 45 minutes with two people, the busy time of everyone is shaded, three numbered dashed slots land in the gaps with their reason, and Book turns the one you pick solid while the others leave, with five seconds to undo.",
        preview_height: Some(720),
    },
    BundleDetails {
        name: "ai-data-03",
        description: "An inbox an agent has already been through: conversations sorted by topic with the reason for each, a drafted reply with its sources that you send, edit or rewrite, and on Send a check draws itself on the row, which dims where it stands and never moves.",
        preview_height: Some(880),
    },
    BundleDetails {
        name: "ai-product-01",
        description: "Where a workspace stands against its plan: switch the period and the stacked bar by model empties and refills to the limit mark while the daily bars grow from the baseline, with a meter for each other limit and an upgrade line that unfolds near the limit.",
        preview_height: Some(820),
    },
    BundleDetails {
        name: "ai-product-02",
        description: "The start page of a signed-in AI product: counts roll in once, a question box answers its suggestions, quick actions sit in tiles, and the agents that need you arrive row by row, each with one action that checks itself off, beside cards for spend and finished tasks.",
        preview_height: Some(1040),
    },
    BundleDetails {
        name: "ai-product-03",
        description: "A leads table with sorting, search, status and owner filters, selection and pages, while an agent works down it: a row lights, a cell shimmers as its value is fetched, then the value settles into place and the count of enriched leads rolls.",
        preview_height: Some(780),
    },
    BundleDetails {
        name: "ai-product-04",
        description: "Three perks of a launch offer under a live countdown: as people join, each claimed count rolls while its bar fills, and a claim turns its button into a drawn check.",
        preview_height: Some(700),
    },
    BundleDetails {
        name: "ai-product-05",
        description: "One bar that shows how a week splits between busywork and judgment: the caption lights word by word and the blocks flip one after another while two percentages tick across, on its own when it enters the screen or following a progress value.",
        preview_height: Some(620),
    },
    BundleDetails {
        name: "ai-product-06",
        description: "A row of app tiles that walks along itself: the tile in focus lifts a preview card out of itself with a Connect button while its neighbours dim, with arrows to move and Enter to connect.",
        preview_height: Some(640),
    },
    BundleDetails {
        name: "ai-product-07",
        description: "Four visual directions drawn as small compositions: the one you pick grows into an editable brief with its palette, type pair and three keywords, then Generate turns into its own progress and the options arrive in order.",
        preview_height: Some(1020),
    },
    BundleDetails {
        name: "app-shells-01",
        description: "A workspace sidebar on the window colour with search, quick create and an account menu, and every page in one rounded panel beside it.",
        preview_height: Some(720),
    },
    BundleDetails {
        name: "app-shells-02",
        description: "The same shell with the sidebar folded into an icon rail that explains itself with tooltips and morphs back to full width.",
        preview_height: Some(720),
    },
    BundleDetails {
        name: "app-shells-03",
        description: "The sidebar switches to a settings rail with a way back to the app, beside a settings page of rows that save as you change them.",
        preview_height: Some(760),
    },
    BundleDetails {
        name: "auth-01",
        description: "An email, then a six-digit code, then signed in: the card resizes between steps, the button turns into its working state and a wrong code says what to do next.",
        preview_height: Some(640),
    },
    BundleDetails {
        name: "auth-02",
        description: "Name, email and password with rules that tick as they are met, a reveal button that swaps its eye, and errors that fold away once you type again.",
        preview_height: Some(720),
    },
    BundleDetails {
        name: "auth-03",
        description: "Ask for a link, check your email with a resend countdown, choose a new password typed twice, then a confirmation, all in one card that resizes to each step.",
        preview_height: Some(680),
    },
    BundleDetails {
        name: "auth-04",
        description: "Google or GitHub in one press, or an email and a six-digit code, then the workspaces with their members and a dashed row that creates one; the card resizes from step to step, and the mark of the workspace picked travels to the middle as it turns into Opening Brightmoor, then lands on a check.",
        preview_height: Some(720),
    },
    BundleDetails {
        name: "automations-01",
        description: "An event, conditions and actions on one rail: rows open and close in place, the rule reads back as a sentence as you edit, mistakes fold in under their row and Save becomes Saving then Saved.",
        preview_height: Some(860),
    },
    BundleDetails {
        name: "billing-01",
        description: "Plan meters that turn amber near their limit, on-demand spending against a cap whose marker follows the slider, a card that grows into its editor, and a next invoice that rolls to its new total once the cap is saved.",
        preview_height: Some(900),
    },
    BundleDetails {
        name: "blog-01",
        description: "A blog index with the latest post on a washed card, topic chips with their counts, a search that can come up empty with the way back, and Load more: pick a topic and the thumb travels to it while the cards that stay glide to their new places and the others fade.",
        preview_height: Some(1100),
    },
    BundleDetails {
        name: "blog-02",
        description: "A post in its own scrolling frame with Copy link, a Share menu, a quote, previous and next and related posts, and a table of contents that folds into one bar on phones: as you read, a thin line fills along the top and the marker of the contents travels to the heading you reached.",
        preview_height: Some(760),
    },
    BundleDetails {
        name: "boards-01",
        description: "Tinted lanes that scroll on their own, cards with property chips, issue types and worked time, dragged between lanes with the keyboard or the pointer.",
        preview_height: Some(720),
    },
    BundleDetails {
        name: "boards-02",
        description: "The same board with folded lanes gathered at the end, still taking drops, and filters that float one pill with the hidden count and Clear filters.",
        preview_height: Some(720),
    },
    BundleDetails {
        name: "boards-03",
        description: "Columns that count against their limits, where a column past its limit tints its header and rolls its count to Over by 1; cards move with the pointer, touch or the keyboard, gather into one lane per person and glide back onto the board, and a quick add at the foot of a column takes Enter and leaves on Escape.",
        preview_height: Some(720),
    },
    BundleDetails {
        name: "calendars-01",
        description: "A sidebar with a month that moves the main calendar and colour toggles that filter it, beside a calendar with day, week, month, year and agenda views",
        preview_height: Some(760),
    },
    BundleDetails {
        name: "changelog-01",
        description: "Dated releases with their kind of change as chips, a summary and a short list, and a Load more that adds the next releases while it is still needed.",
        preview_height: Some(1100),
    },
    BundleDetails {
        name: "changelog-02",
        description: "Entries grouped under sticky month headers inside their own scroll frame, a month jump that follows the scroll, type filters with counts, details that open in place and a link to copy for every entry.",
        preview_height: Some(760),
    },
    BundleDetails {
        name: "changelog-03",
        description: "A What’s new button whose unread count rolls down as notes are read, opening a compact list with unread dots that clear, Mark all read and a link to each full note.",
        preview_height: Some(560),
    },
    BundleDetails {
        name: "chat-01",
        description: "A writing assistant beside a docs page: the reply streams in word by word, Send becomes Stop while it does, and the list follows new text until you scroll up.",
        preview_height: Some(640),
    },
    BundleDetails {
        name: "chat-02",
        description: "A composer that grows with the text, takes files from the picker or a drop, lets you pick a model and fills itself from suggested prompts.",
        preview_height: Some(560),
    },
    BundleDetails {
        name: "chat-03",
        description: "A reply that shows how long it thought, folds its reasoning, runs two tool calls from running to done and cites its sources.",
        preview_height: Some(720),
    },
    BundleDetails {
        name: "contact-01",
        description: "Contact details beside a form that checks each field on submit and as you fix it, shows a sending state and morphs into a confirmation.",
        preview_height: Some(820),
    },
    BundleDetails {
        name: "ctas-01",
        description: "One lifted band with a title, a short line and a single primary action, stacked on phones.",
        preview_height: Some(320),
    },
    BundleDetails {
        name: "ctas-02",
        description: "A card with a package manager switch, the matching install command and a copy button whose icon swaps to a check.",
        preview_height: Some(460),
    },
    BundleDetails {
        name: "ctas-03",
        description: "A closing band with an email field that checks, sends and confirms, beside a queue of conversations whose marks swap into drawn checks and whose rows dim into Done while the block is on screen.",
        preview_height: Some(560),
    },
    BundleDetails {
        name: "dashboards-01",
        description: "Four figures that pick what one line chart draws, a period switch whose figures roll to their new value, and a CSV export built in the browser.",
        preview_height: Some(720),
    },
    BundleDetails {
        name: "dashboards-02",
        description: "Hours by day as rounded bars that move to the new week, days ahead as empty slots, and the projects ranked by share with rows that travel to their new place.",
        preview_height: Some(720),
    },
    BundleDetails {
        name: "dashboards-03",
        description: "A sprint goal measured against where the team should be by today, and a short table of workstreams with their health and a filter for the ones that need attention.",
        preview_height: Some(760),
    },
    BundleDetails {
        name: "dashboards-04",
        description: "Weekly sign-up cohorts as a grid shaded by how many still subscribe, weeks to come as empty slots, a selection ring that travels with the arrow keys and a panel whose figure rolls to the picked week.",
        preview_height: Some(640),
    },
    BundleDetails {
        name: "docs-01",
        description: "A docs page in its own frame with a sidebar you can search, sections with their counts, a Copy page split button, installation by command or by hand, callouts, previous and next and an On this page rail that follows the reading; the sidebar becomes a sheet on phones. Pick a package manager and only the words that run the command roll to the new ones.",
        preview_height: Some(760),
    },
    BundleDetails {
        name: "empty-states-01",
        description: "A project list with nothing in it yet: one sentence on what is missing and the action that adds the first project, which then takes the place of the empty slot.",
        preview_height: Some(460),
    },
    BundleDetails {
        name: "empty-states-02",
        description: "A people list whose search and role filter match nobody, saying what is applied and how to get everyone back with Clear filters.",
        preview_height: Some(520),
    },
    BundleDetails {
        name: "empty-states-03",
        description: "A page of cards where one block failed (simulated) and shows a notice with Retry, while the other cards keep working.",
        preview_height: Some(640),
    },
    BundleDetails {
        name: "empty-states-04",
        description: "Four calm scenes for no runs, an empty inbox, no tools and no agents, drawn with dashed slots and key caps and looping on opacity and transform while on screen, each with a title, a line and one action that morphs from idle to done.",
        preview_height: Some(640),
    },
    BundleDetails {
        name: "error-pages-01",
        description: "A calm 404 with a search that suggests pages as you type, the typed words marked, popular pages and Go home: on the folded map above, the trail that stops at the fold draws itself on to a pin as soon as a page matches.",
        preview_height: Some(840),
    },
    BundleDetails {
        name: "error-pages-02",
        description: "A 500 with Try again, the status of the service and an error ID that copies with a check: Try again morphs into Retrying while the lights of the failing server run, falls back with a nudge the first time and turns them green on the second.",
        preview_height: Some(760),
    },
    BundleDetails {
        name: "error-pages-03",
        description: "A maintenance page with what is affected and a form that checks the address, saves it and folds into a confirmation with a drawn check: the time left counts down in large figures whose minutes roll down as each one passes, over a line that fills toward the end of the window.",
        preview_height: Some(980),
    },
    BundleDetails {
        name: "faqs-01",
        description: "The title, topic links and a support action on the left, questions grouped by topic on the right, each answer opening with the panel height transition.",
        preview_height: Some(860),
    },
    BundleDetails {
        name: "faqs-02",
        description: "A centred heading, the questions on one card and a line that names who answers the rest.",
        preview_height: Some(760),
    },
    BundleDetails {
        name: "faqs-03",
        description: "A search that ignores accents and marks its matches in place as you type, topic chips whose counts roll with the words, answers that open where they are with a link to copy, and a person to ask when nothing matches.",
        preview_height: Some(940),
    },
    BundleDetails {
        name: "features-01",
        description: "Three rows that swap sides on wide screens, each pairing a short text with an invoice, a reminder list or a payment list drawn from primitives.",
        preview_height: Some(1500),
    },
    BundleDetails {
        name: "features-02",
        description: "A split heading above six short items, each led by a key cap icon tile, two of them with their shortcut.",
        preview_height: Some(640),
    },
    BundleDetails {
        name: "features-03",
        description: "Four views in a list whose indicator travels to the picked one, beside a preview that resizes and crossfades to show it.",
        preview_height: Some(700),
    },
    BundleDetails {
        name: "features-04",
        description: "Five tiles of one agent run, each the working control: a prompt with a status tray, a plan that ticks, an approval that waits for you, a context ring that fills and a cost that rolls.",
        preview_height: Some(1040),
    },
    BundleDetails {
        name: "features-05",
        description: "A section where one planner reads the checklist of a month-end close and hands each part to an agent: three duties with the mark of each agent beside a pulse that runs from the planner to the agents and out to the tools each one was given.",
        preview_height: Some(640),
    },
    BundleDetails {
        name: "filters-01",
        description: "A popover that draws how the invoices spread by amount, lights the bars inside the range as the handles move, glides them to a common range and counts the matches before the list applies them.",
        preview_height: Some(760),
    },
    BundleDetails {
        name: "footers-01",
        description: "Four lists of links beside the brand and a newsletter field that checks the address, shows its submitting state and morphs into a confirmation.",
        preview_height: Some(540),
    },
    BundleDetails {
        name: "footers-02",
        description: "The mark and the copyright, one row of links and the social links, centred and stacked on phones.",
        preview_height: Some(260),
    },
    BundleDetails {
        name: "footers-03",
        description: "Three lists of links beside the brand and a contact address, a back to top button whose arrow travels on hover, and the product name set across the full width at the bottom.",
        preview_height: Some(600),
    },
    BundleDetails {
        name: "footers-04",
        description: "Five link columns that fold into an accordion on phones, a support address with a copy button that confirms with a check, and a language select.",
        preview_height: Some(480),
    },
    BundleDetails {
        name: "footers-05",
        description: "A last headline with a primary action whose arrow travels on hover, then the brand, one row of links and a link to the status page.",
        preview_height: Some(360),
    },
    BundleDetails {
        name: "headers-01",
        description: "A marketing navbar whose menu panel resizes and slides between Product, Solutions and Resources, with an expanding menu on phones.",
        preview_height: Some(480),
    },
    BundleDetails {
        name: "headers-02",
        description: "A rounded bar with four links under a highlight that follows the pointer, and a sheet that holds the links on phones.",
        preview_height: Some(420),
    },
    BundleDetails {
        name: "help-center-01",
        description: "A help center with a search hero, topics, popular articles and a person to write to: as you type, suggestions land under the field with your words marked, and the count on every topic rolls down to the articles that match while the topics with none step back.",
        preview_height: Some(1040),
    },
    BundleDetails {
        name: "help-center-02",
        description: "A help article with breadcrumbs, numbered steps, a note, related articles and a person to write to: answer Was this helpful and the question turns into a thank-you in the same place, after a short field for what was missing when the answer is No.",
        preview_height: Some(1180),
    },
    BundleDetails {
        name: "heroes-01",
        description: "The title on the left, a short paragraph and two actions on the right, under an announcement link.",
        preview_height: Some(520),
    },
    BundleDetails {
        name: "heroes-02",
        description: "A centred title above a planning board drawn from primitives, where one card keeps travelling across the lanes and a rule reacts when it lands in Done.",
        preview_height: Some(920),
    },
    BundleDetails {
        name: "heroes-03",
        description: "A waitlist field that checks the address, shows its submitting state and morphs into a confirmation.",
        preview_height: Some(600),
    },
    BundleDetails {
        name: "heroes-04",
        description: "An oversized statement above a row of the three facts it rests on: as the raised card travels from fact to fact, the part of the statement that fact backs takes the brand ink.",
        preview_height: Some(700),
    },
    BundleDetails {
        name: "heroes-05",
        description: "A centred hero over a framed view of the app, where requests arrive and ship on their own: the view starts tilted back in 3D and lays itself flat as the page scrolls.",
        preview_height: Some(660),
    },
    BundleDetails {
        name: "heroes-06",
        description: "A hero for an AI product whose last word turns over, with an install command to copy and an agent run beside it: the plan ticks while two tool calls land their results under the ink of a run in progress.",
        preview_height: Some(640),
    },
    BundleDetails {
        name: "heroes-07",
        description: "A hero for an AI product whose prompt box types its own questions into the empty field, one after another, while app tiles orbit it on two dashed circles and stay upright as they turn.",
        preview_height: Some(920),
    },
    BundleDetails {
        name: "heroes-08",
        description: "A centred hero on a square grid where app tiles fade into its cells and out again, never two neighbours at once, around a headline that keeps the page colour.",
        preview_height: Some(640),
    },
    BundleDetails {
        name: "heroes-09",
        description: "A centred hero whose headline ends in a pill that rolls to the next agent word while its colour sweeps in from the left, with the row of agent tiles above lighting the one the word belongs to.",
        preview_height: Some(620),
    },
    BundleDetails {
        name: "heroes-10",
        description: "A waitlist hero with an email field that checks the address and morphs into You are on the list, above a stack of avatars where each new member slides in while the oldest tucks under a rolling counter.",
        preview_height: Some(640),
    },
    BundleDetails {
        name: "heroes-11",
        description: "A hero that is mostly its headline, set large: the words land one after another, with small icon tiles standing between some of them, and the lead and two actions follow.",
        preview_height: Some(720),
    },
    BundleDetails {
        name: "heroes-12",
        description: "A hero for a creator's home page with a drawn agent whose eyes follow the pointer and blink, beside a headline whose last words type, hold, erase and give way to the next phrase.",
        preview_height: Some(600),
    },
    BundleDetails {
        name: "heroes-13",
        description: "A hero, a chat that plays a sample exchange with its tool lines and three abilities that each run on sample data, over one cloud of points that follows the scroll: a sphere behind the hero, a ring around the chat and a wave under the abilities.",
        preview_height: Some(820),
    },
    BundleDetails {
        name: "integrations-01",
        description: "Real tools with their marks, by category and with a search, where Connect becomes Connecting then Connected in the same pill, an approval error folds in under its card, and the grid closes ranks as cards leave a view.",
        preview_height: Some(1000),
    },
    BundleDetails {
        name: "integrations-02",
        description: "Three rows of tool marks drifting at their own pace, the middle one the other way, under the product mark, with a heading, a line and one action.",
        preview_height: Some(680),
    },
    BundleDetails {
        name: "integrations-03",
        description: "One card per area of tools with a short line, a tool count, a link and a cluster of round marks that float gently.",
        preview_height: Some(720),
    },
    BundleDetails {
        name: "integrations-04",
        description: "Rows of tool marks drift in grey under a clear capsule that shows each in its own colour; press one and the capsule grows into a panel to connect it, and connected tools keep their colour in the rows.",
        preview_height: Some(640),
    },
    BundleDetails {
        name: "legal-01",
        description: "Terms, privacy and cookies in one page: a rail of documents whose highlight travels, each document crossfading in place with its reading time and a short summary, and an index whose marker follows the section being read.",
        preview_height: Some(900),
    },
    BundleDetails {
        name: "legal-02",
        description: "A consent banner that never covers the page, where Reject all weighs as much as Accept all and Customize opens a dialog of switches with Necessary locked on and its reason; a saved choice calls back, and the banner fades out leaving a small Cookie settings link behind to reopen it.",
        preview_height: Some(640),
    },
    BundleDetails {
        name: "logo-clouds-01",
        description: "Neutral drawn marks with fictional names that scroll in a continuous loop, pause under the pointer and wrap into a still row when motion is reduced.",
        preview_height: Some(260),
    },
    BundleDetails {
        name: "logo-clouds-02",
        description: "A short line on the left and six drawn marks with fictional names in one row, two columns on phones.",
        preview_height: Some(300),
    },
    BundleDetails {
        name: "maps-01",
        description: "A dotted globe beside the live runs, tokens and spend of four regions: each hand-off turns the globe to show both regions and draws its arc between them while the counts roll in the list, and picking a region turns the globe back to it.",
        preview_height: Some(640),
    },
    BundleDetails {
        name: "maps-02",
        description: "A dotted world map of six regions joined by routes: each run handed off travels its route as a light in the colour of its agent and lands with a ring while the count rolls, and every region is a button whose bubble says how many runs it holds now.",
        preview_height: Some(600),
    },
    BundleDetails {
        name: "notifications-01",
        description: "A bell with a dot while something is unread, opening an inbox where each row leads with the task, then the event, with read and archive actions in the place of the age.",
        preview_height: Some(600),
    },
    BundleDetails {
        name: "notifications-02",
        description: "Four small forms that each raise a toast through the Toaster of sonner.tsx: a success out of view, a failure with its reason and Retry, a loading toast that becomes its result, and an archive with Undo.",
        preview_height: Some(560),
    },
    BundleDetails {
        name: "notifications-03",
        description: "Notices in the flow of a page, each with a status orb, one line, an action that resolves it in place and a quiet link to the source it is about.",
        preview_height: Some(640),
    },
    BundleDetails {
        name: "notifications-04",
        description: "Notifications grouped by day beside the one selected: read, archive with Undo, filter by unread or mentions, and reply in place.",
        preview_height: Some(680),
    },
    BundleDetails {
        name: "onboarding-01",
        description: "First-run steps on a card for a corner of the dashboard: pressing the action of the current step draws its check, the ring fills and the next step unlocks and opens, Snooze folds the card into a pill that keeps the count, and the last step turns it into a short message that fades on its own.",
        preview_height: Some(720),
    },
    BundleDetails {
        name: "onboarding-02",
        description: "Four steps on the stepper, each checked before it lets go: a refused entry says why and takes the focus, optional steps can be skipped, the card resizes from one step to the next, the review jumps back to any step with Edit, and Create workspace turns into Creating then into the workspace that now exists.",
        preview_height: Some(660),
    },
    BundleDetails {
        name: "onboarding-03",
        description: "A new workspace in four steps on one card: tools go from Connect to Connecting to Connected, addresses become chips, the agent gets a name, a model and a job, and each finished step folds into one line under a check that draws itself, until the first run ticks through its plan and two tool calls and its result lands.",
        preview_height: Some(840),
    },
    BundleDetails {
        name: "page-headers-01",
        description: "A project header with breadcrumbs, a status, people, progress and tabs whose indicator travels, where Watch, Share and Edit fold into More as the width shrinks: scroll the page under it and the header condenses into a slim bar that keeps the title, the status, Edit and the progress as its lower edge.",
        preview_height: Some(720),
    },
    BundleDetails {
        name: "pricing-01",
        description: "A monthly and yearly segmented switch whose thumb travels while the digits of both prices roll to their new value, over two plans with example prices.",
        preview_height: Some(760),
    },
    BundleDetails {
        name: "pricing-02",
        description: "A per-seat plan whose seat count and monthly total roll to their new value when changed, beside a grouped table of everything it includes.",
        preview_height: Some(860),
    },
    BundleDetails {
        name: "pricing-03",
        description: "Seats and recording hours set on sliders you can drag, key through or type into, with ticks where the plan changes: a lifted marker glides to the plan that fits while every figure of the month rolls, and a seat-cap notice offers its one-click fix.",
        preview_height: Some(900),
    },
    BundleDetails {
        name: "pricing-04",
        description: "A sentence whose number you type or drag sideways, over a log track notched wherever the cheapest plan changes: the cheapest of three plans lifts out of the row as the volume crosses a notch, while every price rolls with the hand.",
        preview_height: Some(860),
    },
    BundleDetails {
        name: "pricing-05",
        description: "One plan on a solid panel inside a tray of hairline zigzags that drift while it is on screen, with a billing switch whose price rolls its digits to the yearly figure.",
        preview_height: Some(960),
    },
    BundleDetails {
        name: "pricing-06",
        description: "Three plans compared under a header that sticks with each price and action, where Only differences folds away every row the plans share and the rest close ranks, with one accordion per plan on narrow screens.",
        preview_height: Some(900),
    },
    BundleDetails {
        name: "search-01",
        description: "Search over a local index with the count and the real time it took, type facets, pages of results with their breadcrumbs and matches marked, and a correction when nothing matches: each letter you type narrows the results while every facet count rolls, and the arrows walk a highlight through them for Enter to open.",
        preview_height: Some(860),
    },
    BundleDetails {
        name: "settings-01",
        description: "A profile in three sections with a travelling highlight, a photo picked in the browser, errors that fold in and out, and an unsaved-changes bar whose Save becomes Saving then Saved.",
        preview_height: Some(760),
    },
    BundleDetails {
        name: "settings-02",
        description: "Email, push and desktop as sections, each led by its channel switch that folds its events away, with a digest choice, quiet hours and the same unsaved-changes bar.",
        preview_height: Some(760),
    },
    BundleDetails {
        name: "settings-03",
        description: "Name and address, the default role for new members read against who holds each role, and a danger zone where archiving takes a two-second hold and deleting takes the typed name.",
        preview_height: Some(760),
    },
    BundleDetails {
        name: "settings-04",
        description: "Live and test keys whose spend this month rolls as calls come in, with idle keys flagged; Create key unfolds a form in place and shows the secret once with Copy, a row opens to its scopes, its creator and two weeks of requests, and Revoke fills across a two-second hold before the row folds away.",
        preview_height: Some(860),
    },
    BundleDetails {
        name: "settings-05",
        description: "Sign-in accounts that connect and disconnect, with a confirm in place before the last way in goes; signed-in devices with this one marked, where a device signed out folds away and the others go after one confirm; and a two-step switch that grows its setup panel while the six digits of the first code fill in.",
        preview_height: Some(1040),
    },
    BundleDetails {
        name: "settings-06",
        description: "A card per product whose key shows again group by group, Copy that turns into a check, seats in use on a meter, and Regenerate behind an in-place warning that the old key stops, after which the key rolls to its new groups while the seats empty and fill again as machines come back.",
        preview_height: Some(760),
    },
    BundleDetails {
        name: "settings-07",
        description: "The plan with its status, renewal and a chooser whose highlight travels, meters that turn amber near their limit as runs come in, invoices that download, a drawn card that Update card replaces, and Cancel subscription that confirms in place and turns the plan into Cancels on 30 Nov with Resume beside it.",
        preview_height: Some(1000),
    },
    BundleDetails {
        name: "stats-01",
        description: "Three illustrative figures with their labels, a detail line, a proof drawn under each and a source footnote: switch the period and every figure rolls to its new value while the trend line glides and the bars rise or fall, and hover or focus brings up what each figure is compared to.",
        preview_height: Some(740),
    },
    BundleDetails {
        name: "stats-02",
        description: "A dark section with a mission line, three results that count up once with what each is compared to, and a card set at an angle whose ring closes as its score rolls.",
        preview_height: Some(720),
    },
    BundleDetails {
        name: "task-detail-01",
        description: "A task opened in a sheet docked beside the page, with arrows that walk the list, properties to pick in place, child issues, a filtered feed and a comment field pinned at the foot.",
        preview_height: Some(720),
    },
    BundleDetails {
        name: "task-detail-02",
        description: "The same task as a page: a reading column beside a rail of folding sections for properties, time and details, which joins the column on narrow screens.",
        preview_height: Some(760),
    },
    BundleDetails {
        name: "task-detail-03",
        description: "A task page whose sub-tasks, comments and activity share one card behind a segmented switch, each count rolling as you check, add and comment",
        preview_height: Some(760),
    },
    BundleDetails {
        name: "task-detail-04",
        description: "The task beside a pinned conversation where comments and changes interleave, a teammate types an answer and the panes become a switch on phones",
        preview_height: Some(760),
    },
    BundleDetails {
        name: "task-lists-01",
        description: "Tasks grouped by status under sticky bands, on one grid shared with the column labels, with a scope switch, a search field on the slash key and a filter menu.",
        preview_height: Some(680),
    },
    BundleDetails {
        name: "task-lists-02",
        description: "The grouped task list with row selection, shift-click ranges and a floating bar that changes the status, priority or assignees of every selected task.",
        preview_height: Some(680),
    },
    BundleDetails {
        name: "team-01",
        description: "The column labels and every member card share one grid: presence, current task with its status, time today, estimate and a total that opens the day.",
        preview_height: Some(820),
    },
    BundleDetails {
        name: "team-02",
        description: "The same members and columns as one table surface, sortable by name and by time, with pending invitations at the end.",
        preview_height: Some(720),
    },
    BundleDetails {
        name: "team-03",
        description: "A sheet with Invite and Invited tabs that turns addresses into chips, beside the list of pending invitations it keeps up to date.",
        preview_height: Some(760),
    },
    BundleDetails {
        name: "team-04",
        description: "A team page with its figures for this week or last, the members with their current task and hours, and the activity of the person picked.",
        preview_height: Some(820),
    },
    BundleDetails {
        name: "team-sections-01",
        description: "The people behind a product as cards with their drawn picture, role, city, a bio clamped to three lines and labelled social links, beside a dashed seat for the open role: Read more opens a bio in place, the card growing to fit it while its label rolls to Show less.",
        preview_height: Some(1000),
    },
    BundleDetails {
        name: "team-sections-02",
        description: "The team as rows grouped by team, each with its drawn picture, role and city and a bio behind a toggle: the open row lifts onto a card while its bio and social links unfold under it and its chevron turns.",
        preview_height: Some(900),
    },
    BundleDetails {
        name: "team-sections-03",
        description: "The team as a spotlight over a picker of people: picking someone sends the raised spotlight gliding to them while their profile opens in place on the featured card, with what to ask them about, their links and a button that copies their email address.",
        preview_height: Some(800),
    },
    BundleDetails {
        name: "testimonials-01",
        description: "Sample customer quotes on a masonry wall with one phrase of each in the brand ink: pick a theme and a marker sweeps under the phrases that say it while the other quotes step back to muted text.",
        preview_height: Some(1000),
    },
    BundleDetails {
        name: "testimonials-02",
        description: "One sample quote at a time: the bar under the current quote fills while it waits and the next one slides in from the side it comes from, held under the pointer, by keyboard focus and off screen, with Pause, arrows and keyed dots.",
        preview_height: Some(760),
    },
    BundleDetails {
        name: "testimonials-03",
        description: "One sample quote set large on the featured card, with the person, their role and their company: the phrase it praises is a button whose chevron turns as the feature it speaks of unfolds under the quote.",
        preview_height: Some(760),
    },
    BundleDetails {
        name: "testimonials-04",
        description: "A large drawn portrait beside one big sample quote, switched with tabs, arrows and the progress row under the tabs: the row fills up to the person picked while their portrait and quote crossfade in, and an optional autoplay waits under the pointer and off screen.",
        preview_height: Some(880),
    },
    BundleDetails {
        name: "testimonials-05",
        description: "One customer at a time on the featured card over a wall of short sample quotes with their result chips: pick a quote, or let the block turn every few seconds, and the quote writes itself in word by word while the illustrative figure beside it rolls to that customer’s result.",
        preview_height: Some(980),
    },
    BundleDetails {
        name: "workflows-01",
        description: "A canvas where steps are connected by hand: a wire follows the pointer out of a port and lands on the steps that can take it, the warning marks clear as it lands, and Publish refuses with a count until the last problem is fixed in the inspector.",
        preview_height: Some(760),
    },
    BundleDetails {
        name: "workflows-02",
        description: "A pipeline of typed nodes with their settings inside: a wire between two ports of different types is refused with a shake of its end and the reason, Run lights the nodes in order as their ring closes, one fails with Retry, and the next run serves what did not change from cache.",
        preview_height: Some(720),
    },
    BundleDetails {
        name: "application-07",
        description: "A Sundermere operations page on one run: a header that condenses into a slim bar as the page scrolls, a live graph where an edge draws itself and a dot travels out and back for each call, a monitor with the command that waits for Allow or Deny, a budget bar that passes its 80% mark, a fleet that makes every panel follow the agent you pick, a trace waterfall and a board whose cards travel between lanes, in three columns that fold to one by container width. Plug your backend into onApprove and onDeny.",
        preview_height: Some(900),
    },
    BundleDetails {
        name: "application-06",
        description: "A Ferrowick agent workspace: sessions grouped by day with a search that go into a sheet on phones, a thread where thinking, tool calls that open to their input and result, result cards and a request waiting for Allow or Deny arrive as the agent works, and a composer that takes photos and files, tools and skills, queues what you write while the agent answers and sets how hard it thinks on a ramp of five dots you tap or drag. Plug your agent into onSend, onApprove and onDeny.",
        preview_height: Some(880),
    },
    BundleDetails {
        name: "application-10",
        description: "A Corvale research agent: a question starts a live timeline of thinking, searching and reading in the thread while the memo writes itself section by section in the panel beside it, a sheet on phones, then the answer cites numbered sources that light up and a request to share waits for Allow or Deny. Plug your agent into onSend, onApprove and onDeny.",
        preview_height: Some(860),
    },
    BundleDetails {
        name: "application-12",
        description: "A Kettlebrook coding agent: a task in the thread, the files it reads with their marks, a failing test whose output streams in the Tests tab, the fix written hunk by hunk in Diff, then the same output turning from failing to passing while the count rolls to 7 of 7, the checkout page before and after in Preview and a pull request that waits for Allow or Deny, over a footer with the branch, the tokens and the cost. Plug your agent into onSend, onApprove and onDeny.",
        preview_height: Some(860),
    },
    BundleDetails {
        name: "application-13",
        description: "A Wrenfield start screen for an agent app: recent sessions down the side, one prompt box with attachments, a model key and a mode key, suggested tasks that fill the prompt when picked and the latest runs with their state, where a run that waits is allowed or denied in place. Behind it a field of mono glyphs shows in a soft lens that follows the pointer, and a press on empty space sends a ripple through it. Plug your agent into onSend, onApprove and onDeny.",
        preview_height: Some(860),
    },
    BundleDetails {
        name: "application-04",
        description: "A focused Loomboard page: sign in with a one-time code, with links to create an account and to reset a password, all in one card that resizes from one flow to the next.",
        preview_height: Some(820),
    },
    BundleDetails {
        name: "marketing-04",
        description: "A Loomboard changelog: the navbar with Changelog marked, dated releases with their kind of change and a Load more that adds the next ones, and a footer with a newsletter field.",
        preview_height: Some(1700),
    },
    BundleDetails {
        name: "application-05",
        description: "A Quillstone assistant: conversations on the left that go into a sheet on phones, a reply that streams in while Send becomes Stop, a composer that takes files and a model, a reply that folds its reasoning and runs two tool calls, and a new chat that starts from suggested prompts.",
        preview_height: Some(860),
    },
    BundleDetails {
        name: "application-08",
        description: "A Quenby chat with run details: chats grouped by day with a search, a sidebar that collapses and goes into a sheet on phones, a thread where the assistant thinks, asks before it reads a shared file and cites numbered sources that light up, a model picker, Send that becomes Stop, and a details panel from the header whose plan, calls, tokens and cost move as the run goes. Plug your assistant into onSend, onApprove, onDeny and onStop.",
        preview_height: Some(860),
    },
    BundleDetails {
        name: "marketing-05",
        description: "A Driftdesk contact page: contact details beside a form that checks each field, shows a sending state and morphs into a confirmation, grouped questions and a compact footer.",
        preview_height: Some(1900),
    },
    BundleDetails {
        name: "application-09",
        description: "A Kivuline Roasters dashboard on the app shell: a sidebar with workspaces that goes into a sheet on phones, a top bar with search and a bell, a figures band, the agents that need you with Allow and Deny, recent activity and a usage ring. Allow a request and the whole page answers at once: the row folds away, the counts roll down, a line lands at the top of the activity and the ring grows. Plug your app into onApprove, onDeny and onWorkspaceChange.",
        preview_height: Some(860),
    },
    BundleDetails {
        name: "application-15",
        description: "A Pebblecrest CRM start page: three figures that count up once, accounts and contacts as one graph whose nodes glide between five layouts (cluster, rings, grid, orbit, radial), the agent's recent runs with a request that waits for Allow or Deny, a to-do list, a pipeline funnel that reshapes when the agent qualifies leads, the trend of new leads and the next 14 days, with sections that open from the sidebar, a sheet on phones. Plug your CRM into onTaskChange, onApprove and onDeny.",
        preview_height: Some(860),
    },
    BundleDetails {
        name: "application-16",
        description: "A Tarnbrook marketing dashboard whose sidebar and cards settle in once, then one period switch moves every chart together: leads split by origin, goals as tick meters, daily traffic against the period before dashed, clicks by channel and month, a conversion funnel, the week's campaigns on a strip and a table of campaigns grouped by channel that sorts by column. Plug your analytics into onPeriodChange, onSortChange and onCampaignSelect.",
        preview_height: Some(860),
    },
    BundleDetails {
        name: "application-02",
        description: "Tidewell Studio reports in the sidebar shell: an overview whose figures pick what the chart draws, a weekly report with day bars and ranked projects, and project health against the sprint goal, each with a CSV export.",
        preview_height: Some(860),
    },
    BundleDetails {
        name: "marketing-06",
        description: "A Wickerline docs site in one component: a home with one search across every page and three category cards, then pages with the sidebar, a page header, install steps whose package manager rolls the command, callouts, a table of events, an On this page rail and previous and next links. A small router keeps the state, and a search for install opens the page while bun rolls into the command.",
        preview_height: Some(760),
    },
    BundleDetails {
        name: "application-11",
        description: "An Oatfield support inbox: tickets with status, priority and unread marks beside the conversation and a copilot that reads the ticket, fills the customer card and searches the help center, then its draft arrives in the reply box with its sources to insert, edit or discard, a refund waits for Allow or Deny and the answered ticket travels to Solved. Plug your help desk into onSend, onApprove and onDeny.",
        preview_height: Some(860),
    },
    BundleDetails {
        name: "marketing-07",
        description: "A Tallypot launch page: group cards in a coverflow that follows the hand and keeps its momentum, a large figure that drops in with one burst of confetti, shapes that pop in as sections arrive, a live feed of who paid what in a split, perks whose meters fill with the group spend, a flap countdown to the launch and a share action.",
        preview_height: Some(2400),
    },
    BundleDetails {
        name: "marketing-03",
        description: "A Tallyfold pricing page: one plan whose seat count and monthly total roll to their new value when changed, a grouped table of what it includes, questions on one card and a compact footer.",
        preview_height: Some(1800),
    },
    BundleDetails {
        name: "application-03",
        description: "Lattice Studio settings: a settings rail with a way back to the app, a profile, notifications by channel and the workspace page, each saving through one unsaved-changes bar, with saved names showing in the sidebar at once.",
        preview_height: Some(880),
    },
    BundleDetails {
        name: "application-01",
        description: "A Mossline workspace: a sidebar that hides and goes into a sheet on phones, My tasks grouped by status whose rows open a task drawer, an inbox behind the bell and as a page, a board whose moves change the same tasks, and the team with time today.",
        preview_height: Some(880),
    },
    BundleDetails {
        name: "application-14",
        description: "An Alderbank workflow builder: an email triage flow on a canvas that pans and zooms, a palette that adds a step where you point, an inspector that sets up each kind of step, and undo and redo that walk every edit. A test run travels down the flow step by step: the branch it takes fills with the primary colour while the others dim, a carrier call fails once then passes on its second try, the reply streams in the inspector and a refund waits for Allow or Deny on its step. Plug your backend into onRun, onSave, onPublish, onApprove, onDeny and onChange.",
        preview_height: Some(860),
    },
    BundleDetails {
        name: "ai-studio-block-01",
        description: "Saved prompts, an editor, the settings and every run you can go back to.",
        preview_height: Some(900),
    },
    BundleDetails {
        name: "ai-studio-block-02",
        description: "Cases passed run after run, what each change fixed or broke, and the failures to read.",
        preview_height: Some(1080),
    },
    BundleDetails {
        name: "ai-studio-block-03",
        description: "Describe a picture, draw four, keep the good ones and vary the best.",
        preview_height: Some(980),
    },
    BundleDetails {
        name: "ai-studio-block-04",
        description: "Sources to add, read again and switch off, beside a question that tests them.",
        preview_height: Some(900),
    },
    BundleDetails {
        name: "app-shells-04",
        description: "An icon rail picks the area and a second panel lists its views, with questions that move from one view to the next.",
        preview_height: Some(860),
    },
    BundleDetails {
        name: "app-shells-05",
        description: "A page set inside the sidebar tone, with a breadcrumb, back and forward, pinned pages and a command search.",
        preview_height: Some(860),
    },
    BundleDetails {
        name: "app-shells-06",
        description: "Screens and layers on the left, a live preview in the middle and an inspector on the right that edits the selected layer.",
        preview_height: Some(860),
    },
    BundleDetails {
        name: "app-shells-07",
        description: "A sidebar floats over a city map that pans and zooms, with a filter, a selected place and a bike to hold.",
        preview_height: Some(860),
    },
    BundleDetails {
        name: "app-shells-08",
        description: "A top bar with a workspace switcher and page tabs that become a bottom bar on a phone.",
        preview_height: Some(860),
    },
    BundleDetails {
        name: "app-shells-09",
        description: "A guide with its pages in sections, a filter, reading progress, an outline of the page and links to its neighbors.",
        preview_height: Some(860),
    },
    BundleDetails {
        name: "app-01",
        description: "Playlists, albums, a queue you can reorder and lyrics that follow a simulated playback clock.",
        preview_height: Some(900),
    },
    BundleDetails {
        name: "app-02",
        description: "Folders, tags and a block editor, with search and a trash that gives notes back.",
        preview_height: Some(900),
    },
    BundleDetails {
        name: "app-03",
        description: "Record with a live level, read the transcript by speaker, then share the summary and tick off the actions.",
        preview_height: Some(900),
    },
    BundleDetails {
        name: "app-04",
        description: "Channels, direct messages, threads, reactions and voice messages, with search across every room.",
        preview_height: Some(900),
    },
    BundleDetails {
        name: "app-05",
        description: "Drag on a week or a day to plan an event, move it, resize it, and read the same days as an agenda on a phone.",
        preview_height: Some(900),
    },
    BundleDetails {
        name: "app-06",
        description: "Draw shapes on a page, line them up with guides, stack them as layers and undo any step.",
        preview_height: Some(900),
    },
    BundleDetails {
        name: "app-07",
        description: "Folders in a grid or a list, a preview, simulated uploads and a way to rename, move and restore files.",
        preview_height: Some(900),
    },
    BundleDetails {
        name: "app-08",
        description: "A watchlist, a candle chart, an order book, a ticket and positions that move together on simulated prices.",
        preview_height: Some(900),
    },
    BundleDetails {
        name: "app-09",
        description: "Send, receive and swap fictional tokens, with a review before each transfer and an activity list that keeps up.",
        preview_height: Some(860),
    },
    BundleDetails {
        name: "app-10",
        description: "Chats and files grouped by project, answers that stream in, and a page beside them that keeps every version.",
        preview_height: Some(860),
    },
    BundleDetails {
        name: "app-11",
        description: "Describe a picture, choose its style and shape, then open the results to vary, save or delete them.",
        preview_height: Some(900),
    },
    BundleDetails {
        name: "app-12",
        description: "Accounts, a monthly budget, sorted transactions, subscriptions and savings goals that add up.",
        preview_height: Some(900),
    },
    BundleDetails {
        name: "app-13",
        description: "Vehicles moving on a site map, with their battery, missions to hand out and alerts to clear.",
        preview_height: Some(860),
    },
    BundleDetails {
        name: "app-14",
        description: "Orders followed from picking to delivery, products with live stock and a page for each customer.",
        preview_height: Some(900),
    },
    BundleDetails {
        name: "app-15",
        description: "A floor plan that shows who is in which room, with a knock at the door, a call to join and a status of your own.",
        preview_height: Some(900),
    },
    BundleDetails {
        name: "app-16",
        description: "Pick each part of a drawn avatar, let it surprise you, undo any step, keep the good ones and download the file.",
        preview_height: Some(860),
    },
    BundleDetails {
        name: "app-17",
        description: "Balance, payouts and disputes in one place, with the history of each payment and refunds checked against the balance.",
        preview_height: Some(900),
    },
    BundleDetails {
        name: "app-18",
        description: "Lessons with a player, notes that keep their moment in the video and a short quiz that marks a lesson as done.",
        preview_height: Some(900),
    },
    BundleDetails {
        name: "app-19",
        description: "Several tasks that work step by step, stop to ask before they act for you and leave files and a result behind.",
        preview_height: Some(880),
    },
    BundleDetails {
        name: "app-20",
        description: "Daily check-ins with streaks, a short entry about the day, 14 day trends and goals you can adjust.",
        preview_height: Some(900),
    },
    BundleDetails {
        name: "auth-05",
        description: "A sign in form on one side and a tilted board from the product on the other, drawn in code.",
        preview_height: Some(820),
    },
    BundleDetails {
        name: "auth-06",
        description: "A sign up form whose side panel draws the workspace as its name, team and colour are typed.",
        preview_height: Some(860),
    },
    BundleDetails {
        name: "auth-07",
        description: "A centred card that asks for the email, then shows the right next step, with a footer that changes with it.",
        preview_height: Some(760),
    },
    BundleDetails {
        name: "auth-08",
        description: "Three role cards lead to a form made for the role that was picked.",
        preview_height: Some(820),
    },
    BundleDetails {
        name: "auth-09",
        description: "Account, profile, topics and a review, with progress and a profile card that fills in along the way.",
        preview_height: Some(880),
    },
    BundleDetails {
        name: "auth-10",
        description: "Ask for a link, open the drawn email, choose a new password and finish, with every step marked.",
        preview_height: Some(860),
    },
    BundleDetails {
        name: "auth-11",
        description: "Logo, name, web address, size and colour, with a check that says if the address is free.",
        preview_height: Some(940),
    },
    BundleDetails {
        name: "auth-12",
        description: "Join a waitlist, see your place in the line and invite friends to move up.",
        preview_height: Some(800),
    },
    BundleDetails {
        name: "auth-13",
        description: "A work email finds the company sign in page, or explains why it cannot.",
        preview_height: Some(760),
    },
    BundleDetails {
        name: "auth-14",
        description: "A security page with a dialog that shows a QR code, checks a code and hands over recovery codes.",
        preview_height: Some(860),
    },
    BundleDetails {
        name: "auth-15",
        description: "Welcome, account and code screens on three phones, which become one phone on a small screen.",
        preview_height: Some(900),
    },
    BundleDetails {
        name: "auth-16",
        description: "A television shows a code and a phone page approves it, with expiry and refusal.",
        preview_height: Some(860),
    },
    BundleDetails {
        name: "auth-flow-01",
        description: "Sign in, sign up, email check, two-factor code and password reset beside a scene that follows each step.",
        preview_height: Some(900),
    },
    BundleDetails {
        name: "auth-flow-02",
        description: "A compact card that starts with a passkey, keeps a password as the other way and ends on a list of passkeys.",
        preview_height: Some(860),
    },
    BundleDetails {
        name: "auth-flow-03",
        description: "Create or join an organisation, invite people, pick a plan and watch the workspace get ready.",
        preview_height: Some(900),
    },
    BundleDetails {
        name: "auth-flow-04",
        description: "Nine settings pages that share one state, from profile and sessions to single sign-on, API keys and an audit log.",
        preview_height: Some(960),
    },
    BundleDetails {
        name: "crypto-block-01",
        description: "A wallet page with its balance, its tokens, its recent activity and a dialog to receive.",
        preview_height: Some(1080),
    },
    BundleDetails {
        name: "crypto-block-02",
        description: "A swap form beside the pools it uses and the answers to the questions people ask first.",
        preview_height: Some(860),
    },
    BundleDetails {
        name: "crypto-block-03",
        description: "One transaction with its confirmations, both parties, its fee and its raw data.",
        preview_height: Some(1180),
    },
    BundleDetails {
        name: "settings-08",
        description: "A profile form with a drawn picture to compose and a card that shows what the team sees.",
        preview_height: Some(860),
    },
    BundleDetails {
        name: "settings-09",
        description: "Name and address, domains that join by themselves, a transfer of ownership and a deletion that asks for the name.",
        preview_height: Some(960),
    },
    BundleDetails {
        name: "settings-10",
        description: "Members with their roles, a search, invitations to send again or withdraw, and an owner who cannot be the last to leave.",
        preview_height: Some(900),
    },
    BundleDetails {
        name: "settings-11",
        description: "Every event crossed with every channel, with whole columns to switch, ready made choices and a pause.",
        preview_height: Some(960),
    },
    BundleDetails {
        name: "settings-12",
        description: "A plan and its seats with the amount due today worked out, a refused card to try again and the invoices.",
        preview_height: Some(960),
    },
    BundleDetails {
        name: "settings-13",
        description: "Connected accounts with their rights and an access to renew, and services to add after a consent step.",
        preview_height: Some(960),
    },
    BundleDetails {
        name: "trading-block-01",
        description: "A desk with a watchlist, a chart, an order area and positions, each one resizable, where orders fill as prices move.",
        preview_height: Some(980),
    },
    BundleDetails {
        name: "trading-block-02",
        description: "A portfolio with its performance, what moved it today, holdings by sector and a margin meter.",
        preview_height: Some(1120),
    },
    BundleDetails {
        name: "trading-block-03",
        description: "A page for one company with its chart, key figures, your position and a ticket to trade it.",
        preview_height: Some(1240),
    },
    BundleDetails {
        name: "trading-block-04",
        description: "An order placed on a phone in four screens, from the list to a button you hold.",
        preview_height: Some(760),
    },
];
