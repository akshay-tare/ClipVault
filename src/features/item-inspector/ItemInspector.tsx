/**
 * @file Right-hand detail inspector for previewing a selected clipboard item,
 * running paste/copy/transform actions, and managing its collections and tags.
 */
import { useEffect, useState } from 'react';
import {
  Copy,
  CornerDownLeft,
  Pin,
  Star,
  Trash2,
  RotateCcw,
  ShieldAlert,
  File as FileIcon,
  Plus,
  X,
} from 'lucide-react';
import type { ClipboardItemDetail, CollectionItem, TransformKind } from '@/entities/types';
import { ipc } from '@/shared/ipc/client';
import { formatBytes } from '@/shared/lib/formatBytes';
import { formatTimeOfDay } from '@/shared/lib/date';
import { Button } from '@/shared/ui/Button';
import { FormatIcon } from '@/shared/ui/FormatIcon';
import { formatKindLabel } from '@/entities/format';
import { EmptyState } from '@/shared/ui/EmptyState';
import { cn } from '@/shared/lib/cn';

/** Props for the `ItemInspector` preview pane. */
interface ItemInspectorProps {
  detail: ClipboardItemDetail | null;
  collections: CollectionItem[];
  loading: boolean;
  isTrash: boolean;
  onCopy: (id: string) => void;
  onPaste: (id: string, mode: 'normal' | 'plain_text') => void;
  onPin: (id: string, next: boolean) => void;
  onFavorite: (id: string, next: boolean) => void;
  onDelete: (id: string) => void;
  onRestore: (id: string) => void;
  onPurge: (id: string) => void;
  onCollectionsChanged: () => void;
}

/**
 * Renders full text, image, or file-reference previews alongside metadata,
 * non-destructive transforms, collection toggles, and tag editing controls.
 */
export function ItemInspector({
  detail,
  collections,
  loading,
  isTrash,
  onCopy,
  onPaste,
  onPin,
  onFavorite,
  onDelete,
  onRestore,
  onPurge,
  onCollectionsChanged,
}: ItemInspectorProps) {
  const [assignedCols, setAssignedCols] = useState<string[]>([]);
  const [tags, setTags] = useState<string[]>([]);
  const [tagDraft, setTagDraft] = useState('');

  // Fetch assigned collections and tags whenever the selected item changes; ignore stale responses.
  const itemId = detail?.summary.id ?? null;
  useEffect(() => {
    if (!itemId || isTrash) {
      setAssignedCols([]);
      setTags([]);
      return;
    }
    let cancelled = false;
    void Promise.all([ipc.getItemCollections(itemId), ipc.getItemTags(itemId)]).then(
      ([cols, t]) => {
        if (!cancelled) {
          setAssignedCols(cols);
          setTags(t);
        }
      },
    );
    return () => {
      cancelled = true;
    };
  }, [itemId, isTrash]);
  if (loading) {
    return (
      <div className="flex h-full items-center justify-center border-l border-[var(--border)] bg-[var(--surface)] text-[13px] text-[var(--muted)]">
        Loading preview…
      </div>
    );
  }

  if (!detail) {
    return (
      <div className="flex h-full items-center justify-center border-l border-[var(--border)] bg-[var(--surface)]">
        <EmptyState
          icon={<Copy className="h-5 w-5" />}
          title="Select an item to preview"
          description="Choose a clipboard entry from the list to inspect its contents, metadata, and quick actions."
        />
      </div>
    );
  }

  const { summary } = detail;

  return (
    <aside className="flex h-full flex-col border-l border-[var(--border)] bg-[var(--surface)]">
      {/* Header */}
      <div className="flex items-center justify-between gap-2 border-b border-[var(--border)] px-4 py-3">
        <div className="flex min-w-0 items-center gap-2">
          <span className="flex h-7 w-7 shrink-0 items-center justify-center rounded-[7px] bg-[var(--primary-soft)] text-[var(--primary)]">
            <FormatIcon kind={summary.formatKind} className="h-4 w-4" />
          </span>
          <span className="truncate text-[14px] font-semibold text-[var(--text)]">
            {formatKindLabel(summary.formatKind)}
          </span>
        </div>

        <div className="flex items-center gap-1.5">
          {!isTrash && (
            <>
              <Button
                size="sm"
                variant="secondary"
                aria-label={summary.isPinned ? 'Unpin item' : 'Pin item'}
                onClick={() => onPin(summary.id, !summary.isPinned)}
                className={cn(summary.isPinned && 'border-[var(--primary)] text-[var(--primary)]')}
              >
                <Pin className="h-3.5 w-3.5" />
                {summary.isPinned ? 'Pinned' : 'Pin'}
              </Button>
              <Button
                size="sm"
                variant="secondary"
                aria-label={summary.isFavorite ? 'Remove favorite' : 'Add favorite'}
                onClick={() => onFavorite(summary.id, !summary.isFavorite)}
                className={cn(summary.isFavorite && 'border-[var(--warning)] text-[var(--warning)]')}
              >
                <Star className="h-3.5 w-3.5" />
              </Button>
              <Button
                size="sm"
                variant="danger"
                aria-label="Move to trash"
                onClick={() => onDelete(summary.id)}
              >
                <Trash2 className="h-3.5 w-3.5" />
              </Button>
            </>
          )}
          {isTrash && (
            <>
              <Button size="sm" variant="secondary" onClick={() => onRestore(summary.id)}>
                <RotateCcw className="h-3.5 w-3.5" />
                Restore
              </Button>
              <Button size="sm" variant="danger" onClick={() => onPurge(summary.id)}>
                <Trash2 className="h-3.5 w-3.5" />
                Delete forever
              </Button>
            </>
          )}
        </div>
      </div>

      {/* Preview body */}
      <div className="flex-1 overflow-y-auto p-4">
        {summary.isSensitive && (
          <div className="mb-3 flex items-center gap-2 rounded-[8px] border border-[var(--warning)]/40 bg-[var(--warning-soft)] px-3 py-2 text-[12px] text-[var(--warning)]">
            <ShieldAlert className="h-4 w-4 shrink-0" />
            <span>Flagged as potentially sensitive content.</span>
          </div>
        )}

        {summary.formatKind === 'image' && detail.imageDataUrl ? (
          <div className="overflow-hidden rounded-[10px] border border-[var(--border)] bg-[var(--canvas)] p-2">
            <img
              src={detail.imageDataUrl}
              alt={summary.title}
              className="mx-auto max-h-[340px] rounded-[6px] object-contain"
            />
          </div>
        ) : summary.formatKind === 'file_ref' && detail.filePaths.length > 0 ? (
          <div className="space-y-2.5">
            {detail.imageDataUrl && (
              <div className="overflow-hidden rounded-[10px] border border-[var(--border)] bg-[var(--canvas)] p-2">
                <img
                  src={detail.imageDataUrl}
                  alt={summary.title}
                  className="mx-auto max-h-[300px] rounded-[6px] object-contain"
                />
              </div>
            )}

            {!detail.imageDataUrl &&
              detail.filePaths.some((p) => /\.(png|jpe?g|webp|gif|bmp)$/i.test(p)) && (
                <div className="flex items-center gap-2 rounded-[8px] border border-[var(--warning)]/40 bg-[var(--warning-soft)] px-3 py-2 text-[12px] text-[var(--warning)]">
                  <ShieldAlert className="h-4 w-4 shrink-0" />
                  <span>
                    Original image file could not be found (it may have been moved or deleted) or
                    exceeds the 15 MB preview limit.
                  </span>
                </div>
              )}

            <div className="space-y-1.5 rounded-[10px] border border-[var(--border)] bg-[var(--canvas)] p-3">
              <div className="mb-1.5 text-[11px] font-medium text-[var(--muted)]">
                Path reference only — file bytes are not copied into ClipVault. If the original file
                is moved or deleted, its preview will be unavailable.
              </div>
              {detail.filePaths.map((p, i) => (
                <div
                  key={`${p}-${i}`}
                  className="flex items-center gap-2 rounded-[6px] bg-[var(--raised)] px-2.5 py-1.5 font-mono text-[12px] text-[var(--text)]"
                >
                  <FileIcon className="h-3.5 w-3.5 shrink-0 text-[var(--primary)]" />
                  <span className="truncate">{p}</span>
                </div>
              ))}
            </div>
          </div>
        ) : (
          <pre
            className={cn(
              'max-h-[420px] overflow-auto whitespace-pre-wrap break-words rounded-[10px] border border-[var(--border)] bg-[var(--canvas)] p-3.5 text-[13px] leading-relaxed text-[var(--text)]',
              (summary.formatKind === 'code' || summary.formatKind === 'url') &&
                'font-mono text-[12.5px]',
            )}
          >
            {detail.textContent ?? summary.previewText}
          </pre>
        )}

        {/* Primary Actions */}
        {!isTrash && (
          <div className="mt-4 space-y-2">
            <div className="grid grid-cols-2 gap-2.5">
              <Button variant="primary" onClick={() => onPaste(summary.id, 'normal')}>
                <CornerDownLeft className="h-4 w-4" />
                Paste
              </Button>
              <Button variant="secondary" onClick={() => onCopy(summary.id)}>
                <Copy className="h-4 w-4" />
                Copy
              </Button>
            </div>
            {summary.formatKind !== 'image' && summary.formatKind !== 'file_ref' && (
              <Button
                size="sm"
                variant="ghost"
                className="w-full border border-[var(--border)]/60"
                onClick={() => onPaste(summary.id, 'plain_text')}
              >
                Paste as plain text
              </Button>
            )}
          </div>
        )}

        {/* Non-destructive transforms (P1) */}
        {!isTrash &&
          !summary.isSensitive &&
          detail.textContent &&
          summary.formatKind !== 'image' &&
          summary.formatKind !== 'file_ref' && (
            <div className="mt-3 flex flex-wrap gap-1.5">
              {(
                [
                  ['trim', 'Trim'],
                  ['uppercase', 'UPPER'],
                  ['lowercase', 'lower'],
                  ['json_pretty', 'Format JSON'],
                  ['url_clean', 'Clean URL'],
                ] as Array<[TransformKind, string]>
              ).map(([kind, label]) => (
                <button
                  key={kind}
                  type="button"
                  onClick={() => {
                    void ipc
                      .transformText(detail.textContent!, kind)
                      .then((out) => navigator.clipboard?.writeText(out))
                      .catch(() => {});
                  }}
                  className="cv-focus rounded-[6px] border border-[var(--border)] bg-[var(--raised)] px-2 py-1 text-[11px] font-medium text-[var(--muted)] hover:border-[var(--primary)] hover:text-[var(--text)]"
                  title={`Copy transformed text (${label}) without modifying the original`}
                >
                  {label}
                </button>
              ))}
            </div>
          )}

        {/* Metadata */}
        <dl className="mt-5 space-y-2.5 border-t border-[var(--border)] pt-4 text-[12px]">
          <div className="flex justify-between gap-4">
            <dt className="text-[var(--muted)]">Source app</dt>
            <dd className="truncate font-medium text-[var(--text)]">
              {summary.sourceApp ?? 'Unknown'}
            </dd>
          </div>
          <div className="flex justify-between gap-4">
            <dt className="text-[var(--muted)]">Last copied</dt>
            <dd className="font-medium text-[var(--text)]">
              {new Date(summary.lastCopiedAt).toLocaleDateString()} ·{' '}
              {formatTimeOfDay(summary.lastCopiedAt)}
            </dd>
          </div>
          <div className="flex justify-between gap-4">
            <dt className="text-[var(--muted)]">Characters</dt>
            <dd className="font-medium text-[var(--text)]">{summary.charCount.toLocaleString()}</dd>
          </div>
          <div className="flex justify-between gap-4">
            <dt className="text-[var(--muted)]">Size</dt>
            <dd className="font-medium text-[var(--text)]">{formatBytes(summary.sizeBytes)}</dd>
          </div>
          <div className="flex justify-between gap-4">
            <dt className="text-[var(--muted)]">Copies / Uses</dt>
            <dd className="font-medium text-[var(--text)]">
              {summary.copyCount} / {summary.useCount}
            </dd>
          </div>
          {detail.imageWidth && detail.imageHeight && (
            <div className="flex justify-between gap-4">
              <dt className="text-[var(--muted)]">Dimensions</dt>
              <dd className="font-medium text-[var(--text)]">
                {detail.imageWidth} × {detail.imageHeight}
              </dd>
            </div>
          )}
          <div className="flex justify-between gap-4">
            <dt className="text-[var(--muted)]">Type</dt>
            <dd className="font-medium text-[var(--text)]">
              {formatKindLabel(summary.formatKind)} ({detail.mimeType})
            </dd>
          </div>
        </dl>

        {/* Collections & Tags (P1) */}
        {!isTrash && (
          <div className="mt-4 space-y-3 border-t border-[var(--border)] pt-4">
            {collections.length > 0 && (
              <div>
                <div className="mb-1.5 text-[11.5px] font-medium text-[var(--muted)]">
                  Collections
                </div>
                <div className="flex flex-wrap gap-1.5">
                  {collections.map((col) => {
                    const active = assignedCols.includes(col.id);
                    return (
                      <button
                        key={col.id}
                        type="button"
                        onClick={() => {
                          const next = !active;
                          void ipc.setItemCollection(summary.id, col.id, next).then(() => {
                            setAssignedCols((prev) =>
                              next ? [...prev, col.id] : prev.filter((id) => id !== col.id),
                            );
                            onCollectionsChanged();
                          });
                        }}
                        className={cn(
                          'cv-focus rounded-full border px-2.5 py-0.5 text-[11.5px] font-medium transition-colors',
                          active
                            ? 'border-[var(--primary)] bg-[var(--primary-soft)] text-[var(--primary)]'
                            : 'border-[var(--border)] bg-[var(--canvas)] text-[var(--muted)] hover:text-[var(--text)]',
                        )}
                      >
                        {col.name}
                      </button>
                    );
                  })}
                </div>
              </div>
            )}

            <div>
              <div className="mb-1.5 text-[11.5px] font-medium text-[var(--muted)]">Tags</div>
              <div className="flex flex-wrap items-center gap-1.5">
                {tags.map((tag) => (
                  <span
                    key={tag}
                    className="inline-flex items-center gap-1 rounded-full border border-[var(--border)] bg-[var(--raised)] px-2 py-0.5 text-[11.5px] text-[var(--text)]"
                  >
                    {tag}
                    <button
                      type="button"
                      aria-label={`Remove tag ${tag}`}
                      onClick={() => {
                        void ipc.removeItemTag(summary.id, tag).then(() => {
                          setTags((prev) => prev.filter((t) => t !== tag));
                        });
                      }}
                      className="text-[var(--muted)] hover:text-[var(--danger)]"
                    >
                      <X className="h-3 w-3" />
                    </button>
                  </span>
                ))}
                <form
                  className="inline-flex items-center gap-1"
                  onSubmit={(e) => {
                    e.preventDefault();
                    const clean = tagDraft.trim().toLowerCase();
                    if (!clean) return;
                    void ipc.addItemTag(summary.id, clean).then(() => {
                      setTags((prev) => (prev.includes(clean) ? prev : [...prev, clean].sort()));
                      setTagDraft('');
                    });
                  }}
                >
                  <input
                    type="text"
                    value={tagDraft}
                    onChange={(e) => setTagDraft(e.target.value)}
                    placeholder="+ tag"
                    aria-label="Add tag"
                    className="cv-focus w-20 rounded-full border border-dashed border-[var(--border)] bg-transparent px-2 py-0.5 text-[11.5px] text-[var(--text)] placeholder-[var(--muted)]"
                  />
                  {tagDraft.trim() && (
                    <button
                      type="submit"
                      aria-label="Save tag"
                      className="cv-focus rounded-full p-0.5 text-[var(--primary)] hover:bg-[var(--primary-soft)]"
                    >
                      <Plus className="h-3.5 w-3.5" />
                    </button>
                  )}
                </form>
              </div>
            </div>
          </div>
        )}
      </div>
    </aside>
  );
}
