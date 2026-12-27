/**
 * @file Accessible binary switch (`role="switch"`) used across settings and automation rules.
 */
import { cn } from '@/shared/lib/cn';

/** Props for the `Toggle` switch component. */
interface ToggleProps {
  checked: boolean;
  onChange: (next: boolean) => void;
  label: string;
  disabled?: boolean;
}

/**
 * Renders a controlled toggle switch with keyboard focus styling and ARIA switch semantics.
 */
export function Toggle({ checked, onChange, label, disabled }: ToggleProps) {
  return (
    <button
      type="button"
      role="switch"
      aria-checked={checked}
      aria-label={label}
      disabled={disabled}
      onClick={() => onChange(!checked)}
      className={cn(
        'cv-focus relative inline-flex h-[22px] w-[38px] shrink-0 cursor-pointer items-center rounded-full border border-transparent transition-colors duration-150 disabled:cursor-not-allowed disabled:opacity-50',
        checked ? 'bg-[var(--primary)]' : 'bg-[var(--border)]',
      )}
    >
      <span
        className={cn(
          'inline-block h-[16px] w-[16px] transform rounded-full bg-white transition-transform duration-150',
          checked ? 'translate-x-[19px]' : 'translate-x-[3px]',
        )}
      />
    </button>
  );
}
