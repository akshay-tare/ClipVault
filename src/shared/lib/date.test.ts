/**
 * @file Unit tests for relative time, clock time, and date-group formatting helpers.
 */
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { formatRelativeTime, formatTimeOfDay, getDateGroupLabel } from './date';

describe('date helpers', () => {
  const fixedNow = new Date(2026, 5, 15, 14, 30, 0).getTime();

  beforeEach(() => {
    vi.useFakeTimers();
    vi.setSystemTime(fixedNow);
  });

  afterEach(() => {
    vi.useRealTimers();
  });

  describe('formatRelativeTime', () => {
    it('formats timestamps under 60 seconds ago as seconds', () => {
      expect(formatRelativeTime(fixedNow)).toBe('0s ago');
      expect(formatRelativeTime(fixedNow - 12_000)).toBe('12s ago');
      expect(formatRelativeTime(fixedNow - 59_000)).toBe('59s ago');
    });

    it('clamps future timestamps to 0s ago', () => {
      expect(formatRelativeTime(fixedNow + 30_000)).toBe('0s ago');
    });

    it('formats timestamps under 60 minutes ago as minutes', () => {
      expect(formatRelativeTime(fixedNow - 60_000)).toBe('1m ago');
      expect(formatRelativeTime(fixedNow - 5 * 60_000)).toBe('5m ago');
      expect(formatRelativeTime(fixedNow - 59 * 60_000)).toBe('59m ago');
    });

    it('formats timestamps under 24 hours ago as hours', () => {
      expect(formatRelativeTime(fixedNow - 60 * 60_000)).toBe('1h ago');
      expect(formatRelativeTime(fixedNow - 23 * 60 * 60_000)).toBe('23h ago');
    });

    it('falls back to a short localized date once 24 hours or older', () => {
      const older = fixedNow - 24 * 60 * 60_000;
      const expected = new Date(older).toLocaleDateString(undefined, {
        month: 'short',
        day: 'numeric',
      });
      expect(formatRelativeTime(older)).toBe(expected);
    });
  });

  describe('formatTimeOfDay', () => {
    it('formats timestamps as a localized hour and minute string', () => {
      const ts = new Date(2026, 5, 15, 9, 5, 0).getTime();
      const expected = new Date(ts).toLocaleTimeString(undefined, {
        hour: 'numeric',
        minute: '2-digit',
      });
      expect(formatTimeOfDay(ts)).toBe(expected);
    });
  });

  describe('getDateGroupLabel', () => {
    it('returns Today for timestamps at or after local midnight today', () => {
      const startOfToday = new Date(2026, 5, 15, 0, 0, 0).getTime();
      expect(getDateGroupLabel(startOfToday)).toBe('Today');
      expect(getDateGroupLabel(fixedNow)).toBe('Today');
    });

    it('returns Yesterday for timestamps during the previous calendar day', () => {
      const startOfToday = new Date(2026, 5, 15, 0, 0, 0).getTime();
      const startOfYesterday = startOfToday - 86_400_000;
      expect(getDateGroupLabel(startOfYesterday)).toBe('Yesterday');
      expect(getDateGroupLabel(startOfToday - 1)).toBe('Yesterday');
    });

    it('omits the year for earlier dates in the same calendar year', () => {
      const earlierSameYear = new Date(2026, 2, 10, 12, 0, 0).getTime();
      const expected = new Date(earlierSameYear).toLocaleDateString(undefined, {
        month: 'short',
        day: 'numeric',
        year: undefined,
      });
      expect(getDateGroupLabel(earlierSameYear)).toBe(expected);
    });

    it('includes the year for dates in a previous calendar year', () => {
      const lastYear = new Date(2025, 11, 31, 18, 0, 0).getTime();
      const expected = new Date(lastYear).toLocaleDateString(undefined, {
        month: 'short',
        day: 'numeric',
        year: 'numeric',
      });
      expect(getDateGroupLabel(lastYear)).toBe(expected);
    });
  });
});
