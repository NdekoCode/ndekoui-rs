import { useState } from 'react';
import { MotionNumber } from '@/components/core/motion-number';
import { Button } from '@/registry/ndeko/ui/button';
import { WorstCase, WorstCasePage, nextStepOf } from './page';

const COUNTS = [0, 1234567890123, -987654321, 9];

const AMOUNTS = [0, 1234567.89, 0.5];

const TOTALS = [999, 1500000000, 1200000];

const BALANCES = [0, 1000000, 42];

const EURO_FORMAT: Intl.NumberFormatOptions = { style: 'currency', currency: 'EUR' };

const COMPACT_FORMAT: Intl.NumberFormatOptions = { notation: 'compact' };

function ManyDigits() {
  const [step, setStep] = useState(0);
  const count = COUNTS[step];

  function showNextCount() {
    setStep((current) => nextStepOf(current, COUNTS.length));
  }

  return (
    <WorstCase label='From zero to thirteen digits, then below zero'>
      <Button variant='outline' size='sm' onClick={showNextCount}>
        Next count
      </Button>
      <output aria-live='polite' className='text-foreground flex text-4xl font-semibold'>
        <MotionNumber value={count} />
      </output>
    </WorstCase>
  );
}

function EuroAmounts() {
  const [step, setStep] = useState(0);
  const amount = AMOUNTS[step];

  function showNextAmount() {
    setStep((current) => nextStepOf(current, AMOUNTS.length));
  }

  return (
    <WorstCase label='Euros, from nothing to millions with cents'>
      <Button variant='outline' size='sm' onClick={showNextAmount}>
        Next amount
      </Button>
      <output aria-live='polite' className='text-foreground flex text-2xl font-semibold'>
        <MotionNumber value={amount} locale='en-IE' format={EURO_FORMAT} />
      </output>
    </WorstCase>
  );
}

function CompactTotals() {
  const [step, setStep] = useState(0);
  const total = TOTALS[step];

  function showNextTotal() {
    setStep((current) => nextStepOf(current, TOTALS.length));
  }

  return (
    <WorstCase label='Compact notation, from hundreds to billions'>
      <Button variant='outline' size='sm' onClick={showNextTotal}>
        Next total
      </Button>
      <output aria-live='polite' className='text-foreground flex text-2xl font-semibold'>
        <MotionNumber value={total} format={COMPACT_FORMAT} />
      </output>
    </WorstCase>
  );
}

function LongPrefixAndSuffix() {
  const [step, setStep] = useState(0);
  const balance = BALANCES[step];

  function showNextBalance() {
    setStep((current) => nextStepOf(current, BALANCES.length));
  }

  return (
    <WorstCase label='A long prefix and suffix'>
      <Button variant='outline' size='sm' onClick={showNextBalance}>
        Next balance
      </Button>
      <output aria-live='polite' className='text-foreground flex text-[13px] font-medium'>
        <MotionNumber value={balance} prefix='Balance: ' suffix=' credits left this month' />
      </output>
    </WorstCase>
  );
}

export function MotionNumberCases() {
  return (
    <WorstCasePage title='Motion Number, worst cases'>
      <ManyDigits />
      <EuroAmounts />
      <CompactTotals />
      <LongPrefixAndSuffix />
    </WorstCasePage>
  );
}
