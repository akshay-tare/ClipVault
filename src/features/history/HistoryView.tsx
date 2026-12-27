/**
 * @file Searchable, filterable, date-grouped clipboard history list view.
 * Shared across History, Pinned, Favorites, type-filtered views, and Trash.
 */
import { useRef, useEffect } from 'react';
import {
  Search,
  Pin,
  Star,
  Trash2,
  X,
  Regex as RegexIcon,
  RotateCcw,
  ClipboardList,
} from 'lucide-react';
import type { ClipboardItemSummary, FormatKind, SortBy } from '@/entities/types';
import { formatTimeOfDay, getDateGroupLabel } from '@/shared/lib/date';
import { cn } from '@/shared/lib/cn';
import { FormatIcon } from '@/shared/ui/FormatIcon';
import { formatKindLabel } from '@/entities/format';
import { Button } from '@/shared/ui/Button';
import { EmptyState } from '@/shared/ui/EmptyState';

/** Props for the `HistoryView` list component. */
interface HistoryViewProps {
  title: string;
  items: ClipboardItemSummary[];
  totalCount: number;
  selectedId: string | null;
  searchQuery: string;
  regexMode: boolean;
  regexError: string | null;
  caseSensitive: boolean;
  formatFilter: FormatKind | null;
  sortBy: SortBy;
  isTrash: boolean;
  compact: boolean;
  loading: boolean;
  onSelect: (id: string) => void;
  onSearchChange: (q: string) => void;
  onToggleRegex: () => void;
  onToggleCaseSensitive: () => void;
  onFormatFilterChange: (kind: FormatKind | null) => void;
  onSortChange: (sort: SortBy) => void;
  onResetFilters: () => void;
  onPin: (id: string, next: boolean) => void;
  onFavorite: (id: string, next: boolean) => void;
  onDelete: (id: string) => void;
  onEmptyTrash?: () => void;
  onClearUnpinned?: () => void;
  bulkIds?: string[];
  onToggleBulkId?: (id: string) => void;
}

/**
 * Displays clipboard entries grouped by day (or usage sort), with Ctrl/Cmd+F search focus,
 * literal/regex matching, case sensitivity, format filter chips, and hover quick actions.
 */
export function HistoryView({
  title,
  items,
  totalCount,
  selectedId,
  searchQuery,
  regexMode,
  regexError,
  caseSensitive,
  formatFilter,
  sortBy,
  isTrash,
  compact,
  loading,
  onSelect,
  onSearchChange,
  onToggleRegex,
  onToggleCaseSensitive,
  onFormatFilterChange,
  onSortChange,
  onResetFilters,
  onPin,
  onFavorite,
  onDelete,
  onEmptyTrash,
  onClearUnpinned,
  bulkIds = [],
  onToggleBulkId,
}: HistoryViewProps) {
  const searchInputRef = useRef<HTMLInputElement>(null);

  // Bind Ctrl+F / Cmd+F globally to jump focus directly into the history search input.
  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 'f') {
        e.preventDefault();
        searchInputRef.current?.focus();
      }
    };
    window.addEventListener('keydown', onKey);
    return () => window.removeEventListener('keydown', onKey);
  }, []);

  // Group items by date when sorted newest/oldest
  const groups: Array<{ label: string; entries: ClipboardItemSummary[] }> = [];
  if (sortBy === 'newest' || sortBy === 'oldest') {
    for (const item of items) {
      const ts = isTrash && item.deletedAt ? item.deletedAt : item.lastCopiedAt;
      const label = getDateGroupLabel(ts);
      const last = groups[groups.length - 1];
      if (!last || last.label !== label) {
        groups.push({ label, entries: [item] });
      } else {
        last.entries.push(item);
      }
    }
  } else if (items.length > 0) {
    groups.push({ label: sortBy === 'most_used' ? 'Most used' : 'Recently used', entries: items });
  }

  const hasActiveFilters = Boolean(searchQuery.trim() || formatFilter || regexMode || caseSensitive);

  return (
    <section className="flex h-full min-w-0 flex-1 flex-col bg-[var(--canvas)]">
      {/* Header & Search */}
      <div className="border-b border-[var(--border)] bg-[var(--surface)]/60 px-5 py-4">
        <div className="mb-3 flex items-center justify-between gap-3">
          <div className="flex items-baseline gap-2.5">
            <h1 className="text-[20px] font-semibold tracking-tight text-[var(--text)]">{title}</h1>
            <span className="text-[12px] text-[var(--muted)]">
              {totalCount.toLocaleString()} {totalCount === 1 ? 'item' : 'items'}
            </span>
          </div>

          <div className="flex items-center gap-2">
            {isTrash && items.length > 0 && onEmptyTrash && (
              <Button size="sm" variant="danger" onClick={onEmptyTrash}>
                <Trash2 className="h-3.5 w-3.5" />
                Empty trash
              </Button>
            )}
            {!isTrash && title === 'History' && items.length > 0 && onClearUnpinned && (
              <Button size="sm" variant="ghost" onClick={onClearUnpinned}>
                Clear unpinned
              </Button>
            )}
          </div>
        </div>

        {/* Search input */}
        {!isTrash && (
          <>
            <div
              className={cn(
                'flex items-center gap-2 rounded-[9px] border bg-[var(--canvas)] px-3 py-2',
                regexError
                  ? 'border-[var(--danger)]'
                  : 'border-[var(--border)] focus-within:border-[var(--primary)]',
              )}
            >
              <Search className="h-4 w-4 shrink-0 text-[var(--muted)]" />
              <input
                ref={searchInputRef}
                type="text"
                value={searchQuery}
                onChange={(e) => onSearchChange(e.target.value)}
                placeholder={
                  regexMode
                    ? 'Regex pattern (e.g. ^https:// or invoice-[0-9]+)'
                    : 'Search clipboard history…'
                }
                aria-label="Search clipboard history"
                className="w-full bg-transparent text-[13.5px] text-[var(--text)] placeholder-[var(--muted)] outline-none"
              />
              {searchQuery && (
                <button
                  type="button"
                  aria-label="Clear search"
                  onClick={() => onSearchChange('')}
                  className="cv-focus rounded p-0.5 text-[var(--muted)] hover:text-[var(--text)]"
                >
                  <X className="h-3.5 w-3.5" />
                </button>
              )}
              <button
                type="button"
                aria-label="Match case"
                aria-pressed={caseSensitive}
                onClick={onToggleCaseSensitive}
                className={cn(
                  'cv-focus rounded-[6px] border px-2 py-0.5 font-mono text-[11px] font-semibold',
                  caseSensitive
                    ? 'border-[var(--primary)] bg-[var(--primary-soft)] text-[var(--primary)]'
                    : 'border-[var(--border)] text-[var(--muted)] hover:text-[var(--text)]',
                )}
              >
                Aa
              </button>
              <button
                type="button"
                aria-label="Toggle regular expression mode"
                aria-pressed={regexMode}
                onClick={onToggleRegex}
                className={cn(
                  'cv-focus inline-flex items-center gap-1 rounded-[6px] border px-2 py-0.5 font-mono text-[11px] font-semibold',
                  regexMode
                    ? 'border-[var(--primary)] bg-[var(--primary-soft)] text-[var(--primary)]'
                    : 'border-[var(--border)] text-[var(--muted)] hover:text-[var(--text)]',
                )}
              >
                <RegexIcon className="h-3 w-3" />
                .*
              </button>
            </div>
            {regexError && <p className="mt-1.5 text-[12px] text-[var(--danger)]">{regexError}</p>}

            {/* Filters */}
            <div className="mt-3 flex flex-wrap items-center justify-between gap-2">
              <div className="flex flex-wrap items-center gap-1.5">
                {([null, 'text', 'code', 'url', 'image', 'file_ref'] as const).map((kind) => (
                  <button
                    key={kind ?? 'all'}
                    type="button"
                    onClick={() => onFormatFilterChange(kind)}
                    className={cn(
                      'cv-focus rounded-full border px-2.5 py-0.5 text-[12px] font-medium transition-colors',
                      formatFilter === kind
                        ? 'border-[var(--primary)] bg-[var(--primary-soft)] text-[var(--primary)]'
                        : 'border-[var(--border)] bg-[var(--surface)] text-[var(--muted)] hover:text-[var(--text)]',
                    )}
                  >
                    {kind === null ? 'All types' : formatKindLabel(kind)}
                  </button>
                ))}
                {hasActiveFilters && (
                  <button
                    type="button"
                    onClick={onResetFilters}
                    className="cv-focus inline-flex items-center gap-1 rounded-full px-2 py-0.5 text-[12px] text-[var(--muted)] hover:text-[var(--text)]"
                  >
                    <RotateCcw className="h-3 w-3" />
                    Reset
                  </button>
                )}
              </div>

              <select
                aria-label="Sort items"
                value={sortBy}
                onChange={(e) => onSortChange(e.target.value as SortBy)}
                className="cv-focus rounded-[7px] border border-[var(--border)] bg-[var(--surface)] px-2.5 py-1 text-[12px] text-[var(--text)]"
              >
                <option value="newest">Newest first</option>
                <option value="oldest">Oldest first</option>
                <option value="last_used">Recently used</option>
                <option value="most_used">Most used</option>
              </select>
            </div>
          </>
        )}
      </div>

      {/* List body */}
      <div className="flex-1 overflow-y-auto px-4 py-3">
        {loading && items.length === 0 ? (
          <div className="py-16 text-center text-[13px] text-[var(--muted)]">
            Loading clipboard items…
          </div>
        ) : items.length === 0 ? (
          <EmptyState
            icon={<ClipboardList className="h-5 w-5" />}
            title={
              isTrash
                ? 'Trash is empty'
                : hasActiveFilters
                  ? 'No matching clipboard items'
                  : 'No clipboard history yet'
            }
            description={
              isTrash
                ? 'Deleted items remain here until purged or expired.'
                : hasActiveFilters
                  ? 'Try adjusting your search query or clearing active filters.'
                  : 'Copy text, links, code, or images from any app and they will appear here locally.'
            }
            action={
              hasActiveFilters ? (
                <Button size="sm" onClick={onResetFilters}>
                  Clear filters
                </Button>
              ) : undefined
            }
          />
        ) : (
          <div className="space-y-4">
            {groups.map((group) => (
              <div key={group.label}>
                <div className="mb-2 flex items-center justify-between px-1">
                  <span className="text-[12px] font-semibold text-[var(--muted)]">
                    {group.label}
                  </span>
                  <span className="rounded-full bg-[var(--raised)] px-2 py-0.5 text-[11px] font-medium text-[var(--muted)]">
                    {group.entries.length}
                  </span>
                </div>
                <div className="space-y-1.5">
                  {group.entries.map((item) => {
                    const selected = item.id === selectedId;
                    return (
                      <div
                        key={item.id}
                        role="button"
                        tabIndex={0}
                        onClick={(e) => {
                          // Ctrl+Click / Cmd+Click toggles multi-select for bulk pin/delete actions.
                          if ((e.ctrlKey || e.metaKey) && onToggleBulkId) {
                            onToggleBulkId(item.id);
                          } else {
                            onSelect(item.id);
                          }
                        }}
                        onKeyDown={(e) => {
                          if (e.key === 'Enter' || e.key === ' ') {
                            e.preventDefault();
                            onSelect(item.id);
                          }
                        }}
                        className={cn(
                          'cv-focus group flex cursor-pointer items-center gap-3 rounded-[10px] border transition-colors duration-100',
                          compact ? 'px-2.5 py-2' : 'px-3.5 py-3',
                          selected || bulkIds.includes(item.id)
                            ? 'border-[var(--primary)] bg-[var(--primary-soft)] shadow-[inset_0_0_0_1px_var(--primary)]'
                            : 'border-[var(--border)]/70 bg-[var(--surface)] hover:border-[var(--border)] hover:bg-[var(--raised)]/60',
                        )}
                      >
                        <div className="flex h-9 w-9 shrink-0 items-center justify-center rounded-[8px] border border-[var(--border)] bg-[var(--raised)] text-[var(--primary)]">
                          <FormatIcon kind={item.formatKind} />
                        </div>

                        <div className="min-w-0 flex-1">
                          <div className="flex items-center gap-2">
                            <span className="truncate text-[13.5px] font-medium text-[var(--text)]">
                              {item.title}
                            </span>
                            {item.isSensitive && (
                              <span className="shrink-0 rounded bg-[var(--warning-soft)] px-1.5 py-0.5 text-[10px] font-semibold text-[var(--warning)]">
                                Sensitive
                              </span>
                            )}
                          </div>
                          <div className="mt-0.5 truncate text-[12px] text-[var(--muted)]">
                            {item.isSensitive ? 'Content masked for privacy' : item.previewText}
                          </div>
                          <div className="mt-1 flex items-center gap-2 text-[11px] text-[var(--muted)]">
                            <span>{item.sourceApp ?? 'Unknown'}</span>
                            <span>·</span>
                            <span>{formatKindLabel(item.formatKind)}</span>
                            {item.copyCount > 1 && (
                              <>
                                <span>·</span>
                                <span>Copied {item.copyCount}×</span>
                              </>
                            )}
                          </div>
                        </div>

                        <div className="flex shrink-0 flex-col items-end gap-1.5">
                          <div className="flex items-center gap-1">
                            {!isTrash && (
                              <>
                                <button
                                  type="button"
                                  aria-label={item.isPinned ? 'Unpin' : 'Pin'}
                                  onClick={(e) => {
                                    e.stopPropagation();
                                    onPin(item.id, !item.isPinned);
                                  }}
                                  className={cn(
                                    'cv-focus rounded p-1 transition-colors',
                                    item.isPinned
                                      ? 'text-[var(--primary)]'
                                      : 'text-[var(--muted)] opacity-0 hover:text-[var(--text)] group-hover:opacity-100',
                                  )}
                                >
                                  <Pin className="h-3.5 w-3.5" />
                                </button>
                                <button
                                  type="button"
                                  aria-label={item.isFavorite ? 'Unfavorite' : 'Favorite'}
                                  onClick={(e) => {
                                    e.stopPropagation();
                                    onFavorite(item.id, !item.isFavorite);
                                  }}
                                  className={cn(
                                    'cv-focus rounded p-1 transition-colors',
                                    item.isFavorite
                                      ? 'text-[var(--warning)]'
                                      : 'text-[var(--muted)] opacity-0 hover:text-[var(--text)] group-hover:opacity-100',
                                  )}
                                >
                                  <Star className="h-3.5 w-3.5" />
                                </button>
                                <button
                                  type="button"
                                  aria-label="Move to trash"
                                  onClick={(e) => {
                                    e.stopPropagation();
                                    onDelete(item.id);
                                  }}
                                  className="cv-focus rounded p-1 text-[var(--muted)] opacity-0 transition-colors hover:text-[var(--danger)] group-hover:opacity-100"
                                >
                                  <Trash2 className="h-3.5 w-3.5" />
                                </button>
                              </>
                            )}
                          </div>
                          <span className="text-[11px] text-[var(--muted)]">
                            {formatTimeOfDay(
                              isTrash && item.deletedAt ? item.deletedAt : item.lastCopiedAt,
                            )}
                          </span>
                        </div>
                      </div>
                    );
                  })}
                </div>
              </div>
            ))}
          </div>
        )}
      </div>
    </section>
  );
}
