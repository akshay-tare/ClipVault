/**
 * @file Floating Quick Paste popup window optimized for keyboard-first lookup and instant pasting.
 */
import { useCallback, useEffect, useRef, useState } from 'react';
import {
  Search,
  Pin,
  Star,
  Clock,
  CornerDownLeft,
  Regex as RegexIcon,
  X,
  Maximize2,
} from 'lucide-react';
import type {
  ClipboardItemDetail,
  ClipboardItemSummary,
  FormatKind,
  MonitoringStatus,
} from '@/entities/types';
import { ipc } from '@/shared/ipc/client';
import { formatRelativeTime } from '@/shared/lib/date';
import { cn } from '@/shared/lib/cn';
import { FormatIcon } from '@/shared/ui/FormatIcon';
import { formatKindLabel } from '@/entities/format';
import { Keycap } from '@/shared/ui/Keycap';

type QuickTab = 'recent' | 'pinned' | 'favorites';

/**
 * Renders the compact Quick Paste popup with debounced literal/regex search,
 * Recent/Pinned/Favorites tabs, live preview pane, and keyboard shortcuts
 * (`↑`/`↓`, `Enter`, `Alt+1`–`9`, `Esc`).
 */
export function QuickPasteView() {
  const [tab, setTab] = useState<QuickTab>('recent');
  const [format, setFormat] = useState<FormatKind | null>(null);
  const [query, setQuery] = useState('');
  const [regexMode, setRegexMode] = useState(false);
  const [regexError, setRegexError] = useState<string | null>(null);
  const [items, setItems] = useState<ClipboardItemSummary[]>([]);
  const [selectedIdx, setSelectedIdx] = useState(0);
  const [detail, setDetail] = useState<ClipboardItemDetail | null>(null);
  const [status, setStatus] = useState<MonitoringStatus | null>(null);
  const [notice, setNotice] = useState<string | null>(null);
  const searchRef = useRef<HTMLInputElement>(null);

  const load = useCallback(async () => {
    const filters = {
      pinnedOnly: tab === 'pinned' ? true : undefined,
      favoritesOnly: tab === 'favorites' ? true : undefined,
      formatKinds: format ? [format] : undefined,
      limit: 50,
    };
    if (query.trim()) {
      if (regexMode) {
        const validation = await ipc.validateRegex(query, false);
        if (!validation.valid) {
          setRegexError(validation.error ?? 'Invalid regex');
          return;
        }
        setRegexError(null);
      } else {
        setRegexError(null);
      }
      const res = await ipc.searchItems({
        query,
        mode: regexMode ? 'regex' : 'literal',
        caseSensitive: false,
        filters,
      });
      setItems(res.page.items);
      setSelectedIdx(0);
    } else {
      setRegexError(null);
      const page = await ipc.listHistory(filters);
      setItems(page.items);
      setSelectedIdx(0);
    }
  }, [tab, format, query, regexMode]);

  // Debounce search/filter reloads by 60 ms to avoid firing an IPC call on every keystroke.
  useEffect(() => {
    const timer = window.setTimeout(() => {
      void load();
    }, 60);
    return () => window.clearTimeout(timer);
  }, [load]);

  // Initial status fetch, auto-focus search input, and subscribe to live history updates.
  useEffect(() => {
    void ipc.getMonitoringStatus().then(setStatus);
    searchRef.current?.focus();
    const unsubPromise = ipc.subscribe('history:changed', () => {
      void load();
    });
    return () => {
      void unsubPromise.then((fn) => fn());
    };
  }, [load]);

  const selectedItem = items[selectedIdx] ?? null;

  useEffect(() => {
    if (!selectedItem) {
      setDetail(null);
      return;
    }
    let cancelled = false;
    void ipc.getItem(selectedItem.id).then((d) => {
      if (!cancelled) setDetail(d);
    });
    return () => {
      cancelled = true;
    };
  }, [selectedItem]);

  const triggerPaste = useCallback(async (item: ClipboardItemSummary | undefined) => {
    if (!item) return;
    const res = await ipc.pasteItem(item.id, 'normal');
    if (res.outcome === 'copied_fallback') {
      setNotice(res.message);
      window.setTimeout(() => setNotice(null), 2600);
    }
  }, []);

  // Keyboard navigation: Esc clears query then hides popup; arrows move selection; Enter and Alt+1..9 paste.
  useEffect(() => {
    const onKeyDown = (e: KeyboardEvent) => {
      if (e.key === 'Escape') {
        e.preventDefault();
        if (query) {
          setQuery('');
        } else {
          void ipc.hideQuickPaste();
        }
        return;
      }
      if (e.key === 'ArrowDown') {
        e.preventDefault();
        setSelectedIdx((i) => Math.min(Math.max(0, items.length - 1), i + 1));
        return;
      }
      if (e.key === 'ArrowUp') {
        e.preventDefault();
        setSelectedIdx((i) => Math.max(0, i - 1));
        return;
      }
      if (e.key === 'Enter' && selectedItem) {
        e.preventDefault();
        void triggerPaste(selectedItem);
        return;
      }
      if (e.altKey && e.key >= '1' && e.key <= '9') {
        const idx = Number(e.key) - 1;
        if (items[idx]) {
          e.preventDefault();
          void triggerPaste(items[idx]);
        }
      }
    };
    window.addEventListener('keydown', onKeyDown);
    return () => window.removeEventListener('keydown', onKeyDown);
  }, [items, selectedItem, query, triggerPaste]);

  return (
    <div className="flex h-full w-full flex-col overflow-hidden bg-[var(--surface)] text-[var(--text)]">
      {/* Header / Drag bar */}
      <div
        data-tauri-drag-region
        className="flex items-center justify-between border-b border-[var(--border)] bg-[var(--canvas)] px-4 py-2.5"
      >
        <div className="flex items-center gap-2">
          <img src="/brand/clipvault-icon.svg" alt="ClipVault" className="h-5 w-5" />
          <span className="text-[13px] font-semibold">ClipVault</span>
          <span className="text-[var(--border)]">|</span>
          <span className="text-[12px] text-[var(--muted)]">Quick Paste</span>
        </div>
        <div className="flex items-center gap-1">
          <button
            type="button"
            aria-label="Open full ClipVault window"
            title="Open full window"
            onClick={() => {
              void ipc.openMainWindow();
              void ipc.hideQuickPaste();
            }}
            className="cv-focus rounded-[6px] p-1 text-[var(--muted)] hover:bg-[var(--raised)] hover:text-[var(--text)]"
          >
            <Maximize2 className="h-3.5 w-3.5" />
          </button>
          <button
            type="button"
            aria-label="Close Quick Paste"
            onClick={() => void ipc.hideQuickPaste()}
            className="cv-focus rounded-[6px] p-1 text-[var(--muted)] hover:bg-[var(--raised)] hover:text-[var(--text)]"
          >
            <X className="h-4 w-4" />
          </button>
        </div>
      </div>

      {/* Search bar */}
      <div className="border-b border-[var(--border)] px-4 py-3">
        <div
          className={cn(
            'flex items-center gap-2 rounded-[10px] border bg-[var(--canvas)] px-3 py-2',
            regexError ? 'border-[var(--danger)]' : 'border-[var(--border)] focus-within:border-[var(--primary)]',
          )}
        >
          <Search className="h-4 w-4 shrink-0 text-[var(--muted)]" />
          <input
            ref={searchRef}
            type="text"
            value={query}
            onChange={(e) => setQuery(e.target.value)}
            placeholder={regexMode ? 'Filter with regular expression…' : 'Search clipboard…'}
            className="w-full bg-transparent text-[14px] text-[var(--text)] placeholder-[var(--muted)] outline-none"
          />
          <button
            type="button"
            aria-label="Toggle regular expression search"
            aria-pressed={regexMode}
            onClick={() => setRegexMode((v) => !v)}
            className={cn(
              'cv-focus inline-flex items-center gap-1 rounded-[6px] border px-2 py-1 font-mono text-[11px] font-semibold transition-colors',
              regexMode
                ? 'border-[var(--primary)] bg-[var(--primary-soft)] text-[var(--primary)]'
                : 'border-[var(--border)] text-[var(--muted)] hover:text-[var(--text)]',
            )}
          >
            <RegexIcon className="h-3.5 w-3.5" />
            .*
          </button>
        </div>
        {regexError && <p className="mt-1.5 text-[11.5px] text-[var(--danger)]">{regexError}</p>}

        {/* Tabs & format filters */}
        <div className="mt-2.5 flex flex-wrap items-center justify-between gap-2">
          <div className="flex items-center gap-1.5">
            {(
              [
                ['recent', 'Recent', Clock],
                ['pinned', 'Pinned', Pin],
                ['favorites', 'Favorites', Star],
              ] as const
            ).map(([id, label, Icon]) => (
              <button
                key={id}
                type="button"
                onClick={() => setTab(id)}
                className={cn(
                  'cv-focus inline-flex items-center gap-1.5 rounded-[7px] px-2.5 py-1 text-[12px] font-medium transition-colors',
                  tab === id
                    ? 'bg-[var(--primary-soft)] text-[var(--primary)]'
                    : 'text-[var(--muted)] hover:bg-[var(--raised)] hover:text-[var(--text)]',
                )}
              >
                <Icon className="h-3.5 w-3.5" />
                {label}
              </button>
            ))}
          </div>

          <div className="flex items-center gap-1">
            {([null, 'code', 'url', 'image'] as const).map((kind) => (
              <button
                key={kind ?? 'all'}
                type="button"
                onClick={() => setFormat(kind)}
                className={cn(
                  'cv-focus rounded-[6px] px-2 py-1 text-[11.5px] font-medium transition-colors',
                  format === kind
                    ? 'bg-[var(--primary)] text-white'
                    : 'bg-[var(--raised)] text-[var(--muted)] hover:text-[var(--text)]',
                )}
              >
                {kind === null ? 'All' : formatKindLabel(kind)}
              </button>
            ))}
          </div>
        </div>
      </div>

      {notice && (
        <div className="border-b border-[var(--warning)]/30 bg-[var(--warning-soft)] px-4 py-1.5 text-[12px] text-[var(--warning)]">
          {notice}
        </div>
      )}

      {/* Results + preview split */}
      <div className="grid min-h-0 flex-1 grid-cols-1 md:grid-cols-[1.15fr_1fr]">
        <div className="overflow-y-auto p-2">
          {items.length === 0 ? (
            <div className="py-12 text-center text-[13px] text-[var(--muted)]">
              No matching clipboard entries.
            </div>
          ) : (
            <div className="space-y-1">
              {items.map((item, idx) => {
                const selected = idx === selectedIdx;
                return (
                  <button
                    key={item.id}
                    type="button"
                    onClick={() => setSelectedIdx(idx)}
                    onDoubleClick={() => void triggerPaste(item)}
                    className={cn(
                      'cv-focus flex w-full items-center gap-2.5 rounded-[8px] border px-2.5 py-2 text-left transition-colors',
                      selected
                        ? 'border-[var(--primary)] bg-[var(--primary-soft)]'
                        : 'border-transparent hover:bg-[var(--raised)]',
                    )}
                  >
                    <span className="flex h-7 w-7 shrink-0 items-center justify-center rounded-[6px] bg-[var(--raised)] text-[var(--primary)]">
                      <FormatIcon kind={item.formatKind} className="h-3.5 w-3.5" />
                    </span>
                    <div className="min-w-0 flex-1">
                      <div className="truncate text-[13px] font-medium text-[var(--text)]">
                        {item.title}
                      </div>
                      <div className="flex items-center gap-1.5 text-[11px] text-[var(--muted)]">
                        <span className="truncate">{item.sourceApp ?? 'Unknown'}</span>
                        <span>·</span>
                        <span>{formatRelativeTime(item.lastCopiedAt)}</span>
                      </div>
                    </div>
                    {idx < 9 && <Keycap>{`Alt+${idx + 1}`}</Keycap>}
                  </button>
                );
              })}
            </div>
          )}
        </div>

        <div className="hidden min-h-0 flex-col border-l border-[var(--border)] bg-[var(--canvas)]/60 p-3 md:flex">
          {detail ? (
            <>
              <div className="mb-2 flex items-center justify-between text-[11.5px] text-[var(--muted)]">
                <span>{formatKindLabel(detail.summary.formatKind)}</span>
                <span>{detail.summary.charCount.toLocaleString()} chars</span>
              </div>
              <pre className="min-h-0 flex-1 overflow-auto whitespace-pre-wrap break-words rounded-[8px] border border-[var(--border)] bg-[var(--canvas)] p-2.5 font-mono text-[12px] text-[var(--text)]">
                {detail.textContent ?? detail.summary.previewText}
              </pre>
              <button
                type="button"
                onClick={() => void triggerPaste(detail.summary)}
                className="cv-focus mt-3 flex w-full items-center justify-center gap-2 rounded-[8px] bg-[var(--primary)] py-2 text-[13px] font-medium text-white hover:bg-[var(--primary-hover)]"
              >
                <CornerDownLeft className="h-4 w-4" />
                Paste this item
              </button>
            </>
          ) : (
            <div className="flex flex-1 items-center justify-center text-[12px] text-[var(--muted)]">
              Preview appears here
            </div>
          )}
        </div>
      </div>

      {/* Footer hints */}
      <div className="flex items-center justify-between border-t border-[var(--border)] bg-[var(--canvas)] px-4 py-2 text-[11.5px] text-[var(--muted)]">
        <div className="flex items-center gap-3">
          <span className="flex items-center gap-1">
            <Keycap>↑</Keycap>
            <Keycap>↓</Keycap> Navigate
          </span>
          <span className="flex items-center gap-1">
            <Keycap>Enter</Keycap> Paste
          </span>
          <span className="flex items-center gap-1">
            <Keycap>Esc</Keycap> Close
          </span>
        </div>
        <div className="flex items-center gap-1.5">
          <span
            className={cn(
              'h-2 w-2 rounded-full',
              status?.state === 'active' ? 'bg-[var(--success)]' : 'bg-[var(--warning)]',
            )}
          />
          <span>
            {status?.state === 'active'
              ? 'Monitoring'
              : status?.state === 'private'
                ? 'Private mode'
                : 'Paused'}
          </span>
        </div>
      </div>
    </div>
  );
}
