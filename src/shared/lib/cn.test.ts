/**
 * @file Unit tests for the `cn` class-name concatenation utility.
 */
import { describe, expect, it } from 'vitest';
import { cn } from './cn';

describe('cn', () => {
  it('joins truthy class strings with single spaces', () => {
    expect(cn('px-2', 'py-1', 'rounded')).toBe('px-2 py-1 rounded');
  });

  it('ignores false, null, undefined, and empty string values', () => {
    expect(cn('base', false, null, undefined, '', 'active')).toBe('base active');
  });

  it('returns an empty string when no truthy classes are passed', () => {
    expect(cn()).toBe('');
    expect(cn(false, null, undefined, '')).toBe('');
  });

  it('handles conditional class expressions', () => {
    const isActive = true;
    const isDisabled = false;
    expect(cn('btn', isActive && 'btn-active', isDisabled && 'btn-disabled')).toBe(
      'btn btn-active',
    );
  });
});
