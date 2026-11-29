import type { ComponentType } from 'react';
import { createRoot } from 'react-dom/client';
import { MotionProvider } from '@/components/website/motion-provider';
import { AnimatedSizeCases } from './animated-size-cases';
import { DragCases } from './drag-cases';
import { GENERATED_PAGES } from './generated/pages';
import { MotionNumberCases } from './motion-number-cases';
import { WordRollCases } from './word-roll-cases';

// The frame of every page, as ndekoui's `BareShell` draws it.
const BARE_SHELL =
  "font-[system-ui,-apple-system,'Segoe_UI',Roboto,'Helvetica_Neue',Arial,sans-serif] bg-background text-foreground min-h-screen antialiased";

const PAGES: Record<string, ComponentType> = {
  '/view/worst-case/animated-size': AnimatedSizeCases,
  '/view/worst-case/motion-word-roll': WordRollCases,
  '/view/worst-case/motion-number': MotionNumberCases,
  '/view/worst-case/drag': DragCases,
  ...GENERATED_PAGES,
};

function App() {
  const path = window.location.pathname;
  const Page = PAGES[path];
  if (!Page) {
    return <p>No worst-case page at this address.</p>;
  }
  return (
    <MotionProvider>
      <div className='isolate min-h-screen'>
        <div className={BARE_SHELL}>
          <Page />
        </div>
      </div>
    </MotionProvider>
  );
}

const container = document.getElementById('root');
if (container) {
  const root = createRoot(container);
  root.render(<App />);
}
