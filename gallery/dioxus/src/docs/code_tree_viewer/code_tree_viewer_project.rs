//! The small project of ndekoui's Code tree viewer page, as
//! `app/docs/code-tree-viewer/code-tree-viewer-project.tsx` draws it.

use dioxus::prelude::*;

use crate::components::core::code_tree_viewer::{CodeTreeFile, CodeTreeViewer};

const FILES: [(&str, &str); 5] = [
    (
        "src/app/page.tsx",
        r##"import { NoteCard } from '@/components/note-card';
import { formatDay } from '@/lib/format-day';

const NOTES = [
  { id: 'n1', title: 'Harbour walk', writtenOn: '2026-10-12' },
  { id: 'n2', title: 'Market list', writtenOn: '2026-10-14' },
];

export default function Page() {
  return (
    <main className="mx-auto max-w-xl p-6">
      {NOTES.map((note) => (
        <NoteCard
          key={note.id}
          title={note.title}
          day={formatDay(note.writtenOn)}
        />
      ))}
    </main>
  );
}"##,
    ),
    (
        "src/components/note-card.tsx",
        r##"type NoteCardProps = {
  title: string;
  day: string;
};

export function NoteCard({ title, day }: NoteCardProps) {
  return (
    <article className="rounded-xl p-4">
      <h2 className="text-sm font-medium">{title}</h2>
      <p className="text-xs text-muted-foreground">{day}</p>
    </article>
  );
}"##,
    ),
    (
        "src/lib/format-day.ts",
        r##"const FORMAT = new Intl.DateTimeFormat('en-GB', {
  weekday: 'short',
  day: 'numeric',
  month: 'short',
});

export function formatDay(isoDate: string) {
  const date = new Date(isoDate);
  return FORMAT.format(date);
}"##,
    ),
    (
        "package.json",
        r##"{
  "name": "harbour-notes",
  "private": true,
  "scripts": {
    "dev": "next dev",
    "build": "next build"
  }
}"##,
    ),
    (
        "README.md",
        r##"# Harbour Notes

A small notebook for walks and lists.

Run `pnpm dev` and open the local address it prints."##,
    ),
];

fn file_of((path, code): (&str, &str)) -> CodeTreeFile {
    CodeTreeFile {
        path: path.to_string(),
        code: code.to_string(),
        language: None,
    }
}

#[component]
pub fn CodeTreeViewerProject() -> Element {
    let files = FILES.map(file_of);

    rsx! {
        CodeTreeViewer {
            aria_label: "Harbour Notes files",
            files: files.to_vec(),
            default_path: "src/app/page.tsx",
            class: "w-full max-w-3xl",
        }
    }
}
