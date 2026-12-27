/**
 * @file Centered placeholder component displayed when a list or pane has no items to show.
 */
import type { ReactNode } from 'react';

/** Props for the `EmptyState` placeholder view. */
interface EmptyStateProps {
  icon: ReactNode;
  title: string;
  description: string;
  action?: ReactNode;
}

/**
 * Displays an icon badge, heading, short description, and optional call-to-action button.
 */
export function EmptyState({ icon, title, description, action }: EmptyStateProps) {
  return (
    <div className="flex flex-col items-center justify-center gap-3 px-6 py-16 text-center">
      <div className="flex h-12 w-12 items-center justify-center rounded-[12px] border border-[var(--border)] bg-[var(--raised)] text-[var(--primary)]">
        {icon}
      </div>
      <div className="space-y-1">
        <h3 className="text-[15px] font-semibold text-[var(--text)]">{title}</h3>
        <p className="max-w-sm text-[13px] text-[var(--muted)]">{description}</p>
      </div>
      {action && <div className="pt-1">{action}</div>}
    </div>
  );
}
