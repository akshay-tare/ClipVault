/**
 * @file Styled keyboard shortcut badge (`<kbd>`) used in hints and shortcut lists.
 */
import { cn } from '@/shared/lib/cn';

/** Props for the `Keycap` component. */
interface KeycapProps {
  children: string;
  className?: string;
}

/**
 * Renders a monospace keycap chip representing a single key or shortcut chord.
 */
export function Keycap({ children, className }: KeycapProps) {
  return (
    <kbd
      className={cn(
        'inline-flex items-center rounded-[5px] border border-[var(--border)] bg-[var(--canvas)] px-1.5 py-0.5 font-mono text-[11px] font-medium text-[var(--muted)]',
        className,
      )}
    >
      {children}
    </kbd>
  );
}
