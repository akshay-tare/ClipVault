/**
 * @file Minimal class-name concatenation utility for conditional Tailwind classes.
 */

/**
 * Joins truthy CSS class strings with spaces, ignoring `false`, `null`, and `undefined`.
 */
export function cn(...classes: Array<string | false | null | undefined>): string {
  return classes.filter(Boolean).join(' ');
}
