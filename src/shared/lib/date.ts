/**
 * @file Date and time formatting helpers for clipboard timestamps and list grouping.
 */

/**
 * Formats a Unix millisecond timestamp as a compact relative string (e.g. `12s ago`, `5m ago`, `3h ago`),
 * falling back to a short localized date once older than 24 hours.
 */
export function formatRelativeTime(timestampMs: number): string {
  const now = Date.now();
  const diffSec = Math.max(0, Math.floor((now - timestampMs) / 1000));
  if (diffSec < 60) return `${diffSec}s ago`;
  const diffMin = Math.floor(diffSec / 60);
  if (diffMin < 60) return `${diffMin}m ago`;
  const diffHr = Math.floor(diffMin / 60);
  if (diffHr < 24) return `${diffHr}h ago`;
  return new Date(timestampMs).toLocaleDateString(undefined, {
    month: 'short',
    day: 'numeric',
  });
}

/**
 * Formats a Unix millisecond timestamp as a localized clock time (e.g. `2:45 PM`).
 */
export function formatTimeOfDay(timestampMs: number): string {
  return new Date(timestampMs).toLocaleTimeString(undefined, {
    hour: 'numeric',
    minute: '2-digit',
  });
}

/**
 * Returns the section header label used to group history rows by day (`Today`, `Yesterday`, or date).
 */
export function getDateGroupLabel(timestampMs: number): string {
  const now = new Date();
  const item = new Date(timestampMs);
  // Compare against local midnight so boundaries match the user's calendar day.
  const startOfToday = new Date(now.getFullYear(), now.getMonth(), now.getDate()).getTime();
  const startOfYesterday = startOfToday - 86_400_000;
  if (timestampMs >= startOfToday) return 'Today';
  if (timestampMs >= startOfYesterday) return 'Yesterday';
  return item.toLocaleDateString(undefined, {
    month: 'short',
    day: 'numeric',
    year: item.getFullYear() === now.getFullYear() ? undefined : 'numeric',
  });
}
