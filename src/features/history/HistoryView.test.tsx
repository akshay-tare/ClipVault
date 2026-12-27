/**
 * @file Unit tests for `HistoryView` covering item rendering, regex toggling,
 * selection callbacks, and inline regex validation errors.
 */
import { render, screen, fireEvent } from '@testing-library/react';
import { describe, expect, it, vi } from 'vitest';
import { HistoryView } from './HistoryView';
import type { ClipboardItemSummary } from '@/entities/types';

const sampleItems: ClipboardItemSummary[] = [
  {
    id: 'item-1',
    formatKind: 'code',
    title: 'cargo test --all-targets',
    previewText: 'cargo test --all-targets',
    sizeBytes: 24,
    charCount: 24,
    capturedAt: Date.now(),
    lastCopiedAt: Date.now(),
    lastUsedAt: null,
    copyCount: 2,
    useCount: 1,
    sourceApp: 'Windows Terminal',
    isPinned: true,
    isFavorite: false,
    isSensitive: false,
    deletedAt: null,
  },
];

describe('HistoryView', () => {
  it('renders clipboard items and handles regex toggle and selection', () => {
    const onSelect = vi.fn();
    const onToggleRegex = vi.fn();

    render(
      <HistoryView
        title="History"
        items={sampleItems}
        totalCount={1}
        selectedId={null}
        searchQuery=""
        regexMode={false}
        regexError={null}
        caseSensitive={false}
        formatFilter={null}
        sortBy="newest"
        isTrash={false}
        compact={false}
        loading={false}
        onSelect={onSelect}
        onSearchChange={vi.fn()}
        onToggleRegex={onToggleRegex}
        onToggleCaseSensitive={vi.fn()}
        onFormatFilterChange={vi.fn()}
        onSortChange={vi.fn()}
        onResetFilters={vi.fn()}
        onPin={vi.fn()}
        onFavorite={vi.fn()}
        onDelete={vi.fn()}
      />,
    );

    expect(screen.getAllByText('cargo test --all-targets').length).toBeGreaterThan(0);
    fireEvent.click(screen.getByRole('button', { name: 'Toggle regular expression mode' }));
    expect(onToggleRegex).toHaveBeenCalledTimes(1);

    fireEvent.click(screen.getByText('Windows Terminal'));
    expect(onSelect).toHaveBeenCalledWith('item-1');
  });

  it('displays inline regex error without crashing', () => {
    render(
      <HistoryView
        title="History"
        items={sampleItems}
        totalCount={1}
        selectedId={null}
        searchQuery="(unclosed"
        regexMode={true}
        regexError="Invalid regex: unclosed group"
        caseSensitive={false}
        formatFilter={null}
        sortBy="newest"
        isTrash={false}
        compact={false}
        loading={false}
        onSelect={vi.fn()}
        onSearchChange={vi.fn()}
        onToggleRegex={vi.fn()}
        onToggleCaseSensitive={vi.fn()}
        onFormatFilterChange={vi.fn()}
        onSortChange={vi.fn()}
        onResetFilters={vi.fn()}
        onPin={vi.fn()}
        onFavorite={vi.fn()}
        onDelete={vi.fn()}
      />,
    );

    expect(screen.getByText('Invalid regex: unclosed group')).toBeInTheDocument();
  });
});
