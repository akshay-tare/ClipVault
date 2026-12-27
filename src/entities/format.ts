/**
 * @file Display-label helpers for clipboard item format categories.
 */
import type { FormatKind } from '@/entities/types';

/**
 * Returns a short, human-readable UI label for a `FormatKind` value.
 */
export function formatKindLabel(kind: FormatKind): string {
  switch (kind) {
    case 'code':
      return 'Code';
    case 'url':
      return 'Link';
    case 'email':
      return 'Email';
    case 'image':
      return 'Image';
    case 'file_ref':
      return 'File ref';
    case 'unsupported':
      return 'Other';
    default:
      return 'Text';
  }
}
