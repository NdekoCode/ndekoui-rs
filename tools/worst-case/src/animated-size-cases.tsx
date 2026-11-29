import { useState } from 'react';
import { AnimatedSize } from '@/registry/ndeko/ui/animated-size';
import { Button } from '@/registry/ndeko/ui/button';
import { WorstCase, WorstCasePage, nextStepOf } from './page';

const LINE_COUNTS = [0, 16, 3];

const NOTES = [
  'The release notes moved.',
  'The release notes moved to https://ndekoui.example/releases/2026/november/every-change-of-the-month-in-one-unbroken-address',
];

const ACTIONS = ['Save', 'Save the 1,284 changes to the shared workspace now'];

function linesOf(count: number) {
  const lines: string[] = [];
  for (let index = 1; index <= count; index += 1) {
    lines.push(`Line ${index} of the release notes`);
  }
  return lines;
}

function EmptyToManyLines() {
  const [step, setStep] = useState(0);
  const count = LINE_COUNTS[step];
  const lines = linesOf(count);

  function showNextCount() {
    setStep((current) => nextStepOf(current, LINE_COUNTS.length));
  }

  return (
    <WorstCase label='From no line to sixteen lines'>
      <Button variant='outline' size='sm' onClick={showNextCount}>
        Next count
      </Button>
      <AnimatedSize className='w-full max-w-xs'>
        <ul className='text-muted-foreground flex flex-col gap-1 text-[13px]'>
          {lines.map((line) => (
            <li key={line}>{line}</li>
          ))}
        </ul>
      </AnimatedSize>
    </WorstCase>
  );
}

function LongUnbrokenWord() {
  const [step, setStep] = useState(0);
  const note = NOTES[step];

  function showNextNote() {
    setStep((current) => nextStepOf(current, NOTES.length));
  }

  return (
    <WorstCase label='A word too long for its box'>
      <Button variant='outline' size='sm' onClick={showNextNote}>
        Next note
      </Button>
      <AnimatedSize className='w-full max-w-xs'>
        <p className='text-muted-foreground text-[13px] leading-relaxed'>{note}</p>
      </AnimatedSize>
    </WorstCase>
  );
}

function LongLabelWidth() {
  const [step, setStep] = useState(0);
  const action = ACTIONS[step];

  function showNextAction() {
    setStep((current) => nextStepOf(current, ACTIONS.length));
  }

  return (
    <WorstCase label='A label that grows its button'>
      <Button variant='outline' size='sm' onClick={showNextAction}>
        Next action
      </Button>
      <Button variant='outline'>
        <AnimatedSize axis='width' as='span'>
          {action}
        </AnimatedSize>
      </Button>
    </WorstCase>
  );
}

export function AnimatedSizeCases() {
  return (
    <WorstCasePage title='Animated Size, worst cases'>
      <EmptyToManyLines />
      <LongUnbrokenWord />
      <LongLabelWidth />
    </WorstCasePage>
  );
}
