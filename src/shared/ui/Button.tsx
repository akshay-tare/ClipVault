import type { ButtonHTMLAttributes } from 'react';
import { cn } from '@/shared/lib/cn';

interface ButtonProps extends ButtonHTMLAttributes<HTMLButtonElement> {
  variant?: 'primary' | 'secondary' | 'ghost' | 'danger';
  size?: 'sm' | 'md';
}

export function Button({
  variant = 'secondary',
  size = 'md',
  className,
  type = 'button',
  ...props
}: ButtonProps) {
  return (
    <button
      type={type}
      className={cn(
        'cv-focus inline-flex items-center justify-center gap-2 rounded-[8px] font-medium transition-colors duration-150 disabled:cursor-not-allowed disabled:opacity-50',
        size === 'sm' ? 'h-8 px-3 text-[12px]' : 'h-9 px-3.5 text-[13px]',
        variant === 'primary' &&
          'bg-[var(--primary)] text-white hover:bg-[var(--primary-hover)]',
        variant === 'secondary' &&
          'border border-[var(--border)] bg-[var(--raised)] text-[var(--text)] hover:border-[var(--primary)]',
        variant === 'ghost' &&
          'text-[var(--muted)] hover:bg-[var(--raised)] hover:text-[var(--text)]',
        variant === 'danger' &&
          'border border-[var(--danger)]/40 bg-[var(--danger-soft)] text-[var(--danger)] hover:border-[var(--danger)]',
        className,
      )}
      {...props}
    />
  );
}
