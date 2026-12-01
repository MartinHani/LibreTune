// HaniCore fork (owner 2026-11-30): a window's live values stay in view.
// DialogRenderer puts a footer under its scrolling area and provides it here;
// every readoutPanel inside the window renders into that footer (a portal),
// so the values sit on the window's bottom edge however far it is scrolled.
import { createContext, useContext, type ReactNode } from 'react';
import { createPortal } from 'react-dom';

export const LiveFooterContext = createContext<HTMLElement | null>(null);

export function InLiveFooter({ children }: { children: ReactNode }) {
  const footer = useContext(LiveFooterContext);
  if (!footer) return <>{children}</>;
  return createPortal(<div className="dialog-live-footer-item">{children}</div>, footer);
}
