import type { ReactNode } from 'react';

export function WorstCasePage({ title, children }: { title: string; children: ReactNode }) {
  return (
    <main className='mx-auto flex w-full max-w-xl flex-col gap-10 px-4 py-10'>
      <h1 className='text-lg font-semibold'>{title}</h1>
      {children}
    </main>
  );
}

export function WorstCase({ label, children }: { label: string; children: ReactNode }) {
  return (
    <section className='flex flex-col items-start gap-3'>
      <h2 className='text-muted-foreground text-xs'>{label}</h2>
      {children}
    </section>
  );
}

// The step after `step` in a list of `count` steps, back to the first after
// the last.
export function nextStepOf(step: number, count: number) {
  const next = step + 1;
  return next % count;
}
