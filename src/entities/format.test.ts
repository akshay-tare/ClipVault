/**
 * @file Unit tests for `formatKindLabel` display labels.
 */
import { describe, expect, it } from 'vitest';
import type { FormatKind } from '@/entities/types';
import { formatKindLabel } from './format';

describe('formatKindLabel', () => {
  it('returns the expected human-readable label for every FormatKind', () => {
    const cases: Array<[FormatKind, string]> = [
      ['text', 'Text'],
      ['code', 'Code'],
      ['url', 'Link'],
      ['email', 'Email'],
      ['image', 'Image'],
      ['file_ref', 'File ref'],
      ['unsupported', 'Other'],
    ];

    for (const [kind, label] of cases) {
      expect(formatKindLabel(kind)).toBe(label);
    }
  });

  it('defaults to Text for an unrecognized kind value', () => {
    expect(formatKindLabel('unknown' as FormatKind)).toBe('Text');
  });
});
