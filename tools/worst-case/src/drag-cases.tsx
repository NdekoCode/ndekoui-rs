import { useRef } from 'react';
import type { PointerEvent as ReactPointerEvent } from 'react';
import { GripVerticalIcon } from '@/registry/ndeko/lib/icons';
import {
  animate,
  motion,
  useDragControls,
  useMotionValue,
  useTransform,
} from 'motion/react';
import type { PanInfo } from 'motion/react';
import { WorstCase, WorstCasePage } from './page';

// The values of ndekoui's blocks that drag: prompt-11's deck, answer-05's
// swipe and agent-04's next station.
const EXIT_PX = 320;
const TILT_DEGREES = 4;
const DISMISS_OFFSET = 96;
const DISMISS_SPEED = 500;
const SPRING = { type: 'spring', bounce: 0, duration: 0.3 } as const;
const HELD = { left: 0, right: 0 };

const CARD =
  'bg-card flex items-center rounded-xl border text-[13px] font-medium';

function signOf(value: number) {
  if (value < 0) {
    return -1;
  }
  return 1;
}

function sideOf(offset: number, speed: number) {
  if (offset !== 0) {
    return signOf(offset);
  }
  return signOf(speed);
}

function isGripTarget(target: EventTarget) {
  if (!(target instanceof Element)) {
    return false;
  }
  const grip = target.closest('[data-drag-grip]');
  return grip !== null;
}

function HeldInPlace() {
  return (
    <WorstCase label='Held in place, pulled past it by its elastic share'>
      <motion.div
        data-case='swipe'
        drag='x'
        dragConstraints={HELD}
        dragElastic={0.18}
        className={`${CARD} h-14 w-64 px-4`}
      >
        Swipe sideways
      </motion.div>
    </WorstCase>
  );
}

function ThrownCard() {
  const x = useMotionValue(0);
  const rotate = useTransform(
    x,
    [-EXIT_PX, 0, EXIT_PX],
    [-TILT_DEGREES, 0, TILT_DEGREES]
  );

  function endDrag(_event: unknown, info: PanInfo) {
    const isFarEnough = Math.abs(info.offset.x) > DISMISS_OFFSET;
    const isFastEnough = Math.abs(info.velocity.x) > DISMISS_SPEED;
    const shouldLeave = isFarEnough || isFastEnough;
    if (!shouldLeave) {
      return;
    }
    const side = sideOf(info.offset.x, info.velocity.x);
    const target = side * EXIT_PX;
    animate(x, target, SPRING);
  }

  return (
    <WorstCase label='Thrown past its threshold, it leaves with its speed'>
      <div className='relative h-28 w-72'>
        <motion.div
          data-case='dismiss'
          drag='x'
          dragConstraints={HELD}
          dragElastic={0.8}
          onDragEnd={endDrag}
          style={{ x, rotate }}
          className={`${CARD} absolute inset-0 origin-bottom p-3.5`}
        >
          Throw this card past the line
        </motion.div>
      </div>
    </WorstCase>
  );
}

function PickedByItsGrip() {
  const controls = useDragControls();

  function pickUp(event: ReactPointerEvent<HTMLDivElement>) {
    const isMouse = event.pointerType === 'mouse';
    const isOnGrip = isGripTarget(event.target);
    const picks = isMouse || isOnGrip;
    if (picks) {
      controls.start(event);
    }
  }

  return (
    <WorstCase label='Picked up by its grip, back to where it rests'>
      <motion.div
        data-case='handle'
        drag
        dragControls={controls}
        dragListener={false}
        onPointerDown={pickUp}
        dragSnapToOrigin
        dragElastic={0.18}
        dragMomentum={false}
        className='bg-card flex h-11 w-64 items-center gap-2 rounded-lg border ps-1 pe-2 text-[13px] font-medium'
      >
        <span
          data-drag-grip=''
          aria-hidden='true'
          className='text-muted-foreground flex size-7 shrink-0 touch-none items-center justify-center'
        >
          <GripVerticalIcon className='size-4' />
        </span>
        Next station
      </motion.div>
    </WorstCase>
  );
}

function KeptInsideItsBox() {
  const box = useRef<HTMLDivElement>(null);
  return (
    <WorstCase label='Kept inside its box, pulled past the bottom'>
      <div ref={box} className='h-48 w-64 rounded-xl border border-dashed'>
        <motion.div
          data-case='inside'
          drag='y'
          dragConstraints={box}
          className={`${CARD} h-12 w-full px-4`}
        >
          Drag down
        </motion.div>
      </div>
    </WorstCase>
  );
}

function ThrownFree() {
  return (
    <WorstCase label='Thrown with nothing to stop it'>
      <div className='relative h-40 w-full overflow-hidden rounded-xl border border-dashed'>
        <motion.div
          data-case='free'
          drag
          className={`${CARD} absolute top-4 left-4 size-16 justify-center`}
        >
          Fling
        </motion.div>
      </div>
    </WorstCase>
  );
}

function PressOnAField() {
  return (
    <WorstCase label='A press on its field types instead of dragging'>
      <motion.div
        data-case='typing'
        drag='x'
        className={`${CARD} h-14 w-64 gap-2 px-3`}
      >
        <input
          aria-label='Note'
          defaultValue='Press here'
          className='h-8 min-w-0 flex-1 rounded-md border px-2 text-[13px] font-normal'
        />
      </motion.div>
    </WorstCase>
  );
}

export function DragCases() {
  return (
    <WorstCasePage title='Drag'>
      <HeldInPlace />
      <ThrownCard />
      <PickedByItsGrip />
      <KeptInsideItsBox />
      <ThrownFree />
      <PressOnAField />
    </WorstCasePage>
  );
}
