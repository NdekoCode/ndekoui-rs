import { useState } from 'react';
import { WordRoll } from '@/components/core/word-roll';
import { Button } from '@/registry/ndeko/ui/button';
import { WorstCase, WorstCasePage, nextStepOf } from './page';

const LABELS = [
  '',
  'Waiting at the international sorting centre in Rotterdam',
  'Delivered',
  'Tracking-reference-QX9384756102-without-a-single-space',
  '東京の配送センターに到着',
];

const ROUTES = ['Sent', 'Sent to the warehouse in Lubumbashi by the night courier'];

function LabelsFromEmpty() {
  const [step, setStep] = useState(0);
  const label = LABELS[step];

  function showNextLabel() {
    setStep((current) => nextStepOf(current, LABELS.length));
  }

  return (
    <WorstCase label='Empty, long, short, unbroken and non-Latin labels'>
      <Button variant='outline' size='sm' onClick={showNextLabel}>
        Next label
      </Button>
      <span aria-live='polite' className='text-[13px] font-medium'>
        <WordRoll text={label} value={step} />
      </span>
    </WorstCase>
  );
}

function WidestLabel() {
  const [step, setStep] = useState(0);
  const route = ROUTES[step];

  function showNextRoute() {
    setStep((current) => nextStepOf(current, ROUTES.length));
  }

  return (
    <WorstCase label='The widest label sets the width'>
      <Button variant='outline' size='sm' onClick={showNextRoute}>
        Next route
      </Button>
      <span aria-live='polite' className='bg-muted rounded-md px-2 py-1 text-[13px] font-medium'>
        <WordRoll text={route} labels={ROUTES} value={step} />
      </span>
    </WorstCase>
  );
}

export function WordRollCases() {
  return (
    <WorstCasePage title='Word Roll, worst cases'>
      <LabelsFromEmpty />
      <WidestLabel />
    </WorstCasePage>
  );
}
