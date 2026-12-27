/**
 * @file Reusable text snippet library and editor supporting `{{variable}}` template placeholders.
 */
import { useEffect, useState } from 'react';
import { Code2, Plus, Pin, Trash2, Copy, Save, Sparkles } from 'lucide-react';
import type { SnippetItem } from '@/entities/types';
import { ipc } from '@/shared/ipc/client';
import { cn } from '@/shared/lib/cn';
import { Button } from '@/shared/ui/Button';
import { EmptyState } from '@/shared/ui/EmptyState';

/** Props for the `SnippetsView` component. */
interface SnippetsViewProps {
  onToast: (kind: 'info' | 'success' | 'error', text: string) => void;
}

/**
 * Renders a split list/editor view for managing reusable snippets, detecting `{{variable}}`
 * placeholders live, previewing variable inputs, and copying the rendered text to the clipboard.
 */
export function SnippetsView({ onToast }: SnippetsViewProps) {
  const [snippets, setSnippets] = useState<SnippetItem[]>([]);
  const [selectedId, setSelectedId] = useState<string | null>(null);
  const [title, setTitle] = useState('');
  const [body, setBody] = useState('');
  const [tagsInput, setTagsInput] = useState('');
  const [isPinned, setIsPinned] = useState(false);
  const [varValues, setVarValues] = useState<Record<string, string>>({});

  const load = async () => {
    const list = await ipc.listSnippets();
    setSnippets(list);
  };

  useEffect(() => {
    void load();
  }, []);

  const selectSnippet = (s: SnippetItem) => {
    setSelectedId(s.id);
    setTitle(s.title);
    setBody(s.body);
    setTagsInput(s.tags.join(', '));
    setIsPinned(s.isPinned);
    setVarValues({});
  };

  const startNew = () => {
    setSelectedId(null);
    setTitle('');
    setBody('');
    setTagsInput('');
    setIsPinned(false);
    setVarValues({});
  };

  const detectedVars = Array.from(
    new Set(Array.from(body.matchAll(/\{\{\s*([a-zA-Z0-9_.-]+)\s*\}\}/g)).map((m) => m[1])),
  );

  const handleSave = async () => {
    if (!title.trim()) {
      onToast('error', 'Snippet title is required.');
      return;
    }
    const tags = tagsInput
      .split(',')
      .map((t) => t.trim())
      .filter(Boolean);
    const saved = await ipc.upsertSnippet({
      id: selectedId,
      title,
      body,
      tags,
      isPinned,
    });
    await load();
    setSelectedId(saved.id);
    onToast('success', 'Snippet saved locally.');
  };

  const handleDelete = async (id: string) => {
    await ipc.deleteSnippet(id);
    if (selectedId === id) startNew();
    await load();
    onToast('info', 'Snippet deleted.');
  };

  const handleCopyRendered = async () => {
    const rendered = await ipc.renderSnippet(body, varValues);
    if (navigator.clipboard) {
      await navigator.clipboard.writeText(rendered).catch(() => {});
    }
    onToast('success', 'Rendered snippet copied to clipboard.');
  };

  return (
    <div className="flex h-full min-w-0 flex-1 overflow-hidden bg-[var(--canvas)]">
      {/* Snippet list */}
      <div className="flex w-[340px] shrink-0 flex-col border-r border-[var(--border)] bg-[var(--canvas)]">
        <div className="flex items-center justify-between border-b border-[var(--border)] bg-[var(--surface)]/60 px-4 py-3.5">
          <div>
            <h1 className="text-[18px] font-semibold text-[var(--text)]">Snippets</h1>
            <p className="text-[11.5px] text-[var(--muted)]">
              Reusable templates with {'{{variable}}'} placeholders
            </p>
          </div>
          <Button size="sm" variant="primary" onClick={startNew}>
            <Plus className="h-3.5 w-3.5" />
            New
          </Button>
        </div>

        <div className="flex-1 overflow-y-auto p-3">
          {snippets.length === 0 ? (
            <EmptyState
              icon={<Code2 className="h-5 w-5" />}
              title="No snippets yet"
              description="Create reusable templates for emails, commands, or notes without changing captured history."
            />
          ) : (
            <div className="space-y-1.5">
              {snippets.map((s) => (
                <button
                  key={s.id}
                  type="button"
                  onClick={() => selectSnippet(s)}
                  className={cn(
                    'cv-focus flex w-full flex-col rounded-[9px] border px-3 py-2.5 text-left transition-colors',
                    selectedId === s.id
                      ? 'border-[var(--primary)] bg-[var(--primary-soft)]'
                      : 'border-[var(--border)]/70 bg-[var(--surface)] hover:bg-[var(--raised)]/60',
                  )}
                >
                  <div className="flex items-center justify-between gap-2">
                    <span className="truncate text-[13.5px] font-medium text-[var(--text)]">
                      {s.title}
                    </span>
                    {s.isPinned && <Pin className="h-3.5 w-3.5 shrink-0 text-[var(--primary)]" />}
                  </div>
                  <div className="mt-1 truncate text-[12px] text-[var(--muted)]">{s.body}</div>
                  {s.tags.length > 0 && (
                    <div className="mt-1.5 flex flex-wrap gap-1">
                      {s.tags.map((tag) => (
                        <span
                          key={tag}
                          className="rounded bg-[var(--raised)] px-1.5 py-0.5 text-[10.5px] text-[var(--muted)]"
                        >
                          {tag}
                        </span>
                      ))}
                    </div>
                  )}
                </button>
              ))}
            </div>
          )}
        </div>
      </div>

      {/* Editor */}
      <div className="flex min-w-0 flex-1 flex-col bg-[var(--surface)] p-6 overflow-y-auto">
        <div className="mx-auto flex w-full max-w-2xl flex-col gap-4">
          <div className="flex items-center justify-between">
            <h2 className="text-[17px] font-semibold text-[var(--text)]">
              {selectedId ? 'Edit snippet' : 'New snippet'}
            </h2>
            <div className="flex items-center gap-2">
              <Button
                size="sm"
                variant="secondary"
                onClick={() => setIsPinned((v) => !v)}
                className={cn(isPinned && 'border-[var(--primary)] text-[var(--primary)]')}
              >
                <Pin className="h-3.5 w-3.5" />
                {isPinned ? 'Pinned' : 'Pin'}
              </Button>
              {selectedId && (
                <Button size="sm" variant="danger" onClick={() => void handleDelete(selectedId)}>
                  <Trash2 className="h-3.5 w-3.5" />
                </Button>
              )}
              <Button size="sm" variant="primary" onClick={() => void handleSave()}>
                <Save className="h-3.5 w-3.5" />
                Save
              </Button>
            </div>
          </div>

          <label className="block">
            <span className="mb-1 block text-[12px] text-[var(--muted)]">Title</span>
            <input
              type="text"
              value={title}
              onChange={(e) => setTitle(e.target.value)}
              placeholder="e.g. Project kickoff email"
              className="cv-focus w-full rounded-[8px] border border-[var(--border)] bg-[var(--canvas)] px-3 py-2 text-[13.5px] text-[var(--text)] placeholder-[var(--muted)]"
            />
          </label>

          <label className="block">
            <span className="mb-1 block text-[12px] text-[var(--muted)]">Tags (comma-separated)</span>
            <input
              type="text"
              value={tagsInput}
              onChange={(e) => setTagsInput(e.target.value)}
              placeholder="email, template, work"
              className="cv-focus w-full rounded-[8px] border border-[var(--border)] bg-[var(--canvas)] px-3 py-1.5 text-[13px] text-[var(--text)] placeholder-[var(--muted)]"
            />
          </label>

          <label className="block">
            <span className="mb-1 block text-[12px] text-[var(--muted)]">Template body</span>
            <textarea
              value={body}
              onChange={(e) => setBody(e.target.value)}
              rows={9}
              placeholder="Hi {{name}},&#10;&#10;Here is the update for {{project}}."
              className="cv-focus w-full rounded-[9px] border border-[var(--border)] bg-[var(--canvas)] p-3 font-mono text-[12.5px] leading-relaxed text-[var(--text)] placeholder-[var(--muted)]"
            />
          </label>

          {detectedVars.length > 0 && (
            <div className="rounded-[10px] border border-[var(--primary)]/30 bg-[var(--primary-soft)] p-3.5">
              <div className="mb-2 flex items-center gap-1.5 text-[12px] font-semibold text-[var(--primary)]">
                <Sparkles className="h-3.5 w-3.5" />
                Template variables
              </div>
              <div className="grid gap-2.5 sm:grid-cols-2">
                {detectedVars.map((name) => (
                  <label key={name} className="block">
                    <span className="mb-1 block font-mono text-[11px] text-[var(--muted)]">
                      {`{{${name}}}`}
                    </span>
                    <input
                      type="text"
                      value={varValues[name] ?? ''}
                      onChange={(e) =>
                        setVarValues((prev) => ({ ...prev, [name]: e.target.value }))
                      }
                      placeholder={`Value for ${name}`}
                      className="cv-focus w-full rounded-[7px] border border-[var(--border)] bg-[var(--canvas)] px-2.5 py-1.5 text-[12.5px] text-[var(--text)]"
                    />
                  </label>
                ))}
              </div>
            </div>
          )}

          <div className="flex justify-end">
            <Button variant="secondary" disabled={!body.trim()} onClick={() => void handleCopyRendered()}>
              <Copy className="h-4 w-4" />
              Copy rendered snippet
            </Button>
          </div>
        </div>
      </div>
    </div>
  );
}
