/**
 * @file Local automation rules editor and list view for auto-skipping, pinning,
 * favoriting, tagging, or transforming new clipboard captures.
 */
import { useCallback, useEffect, useState } from 'react';
import { Pencil, Plus, ShieldCheck, Trash2, Wand2 } from 'lucide-react';
import type { AutomationRule, AutomationRuleInput, TransformKind } from '@/entities/types';
import { ipc } from '@/shared/ipc/client';
import { Toggle } from '@/shared/ui/Toggle';

/** Props for the `RulesView` management screen. */
interface RulesViewProps {
  onToast: (kind: 'info' | 'success' | 'error', text: string) => void;
}

const FORMAT_OPTIONS = [
  { value: '', label: 'Any type' },
  { value: 'text', label: 'Text' },
  { value: 'code', label: 'Code' },
  { value: 'url', label: 'Links (URL)' },
  { value: 'email', label: 'Email' },
  { value: 'image', label: 'Images' },
  { value: 'file_ref', label: 'Files' },
];

const TRANSFORM_OPTIONS: Array<{ value: '' | TransformKind; label: string }> = [
  { value: '', label: 'No transform' },
  { value: 'url_clean', label: 'Clean URL tracking params' },
  { value: 'trim', label: 'Trim whitespace' },
  { value: 'collapse_whitespace', label: 'Collapse whitespace' },
  { value: 'lowercase', label: 'Lowercase' },
  { value: 'uppercase', label: 'Uppercase' },
  { value: 'title_case', label: 'Title Case' },
  { value: 'json_pretty', label: 'Format JSON (pretty)' },
  { value: 'json_minify', label: 'Minify JSON' },
];

const EMPTY_FORM: AutomationRuleInput = {
  id: null,
  name: '',
  enabled: true,
  matchFormatKind: '',
  matchSourceApp: '',
  matchPattern: '',
  matchIsRegex: false,
  actionSkip: false,
  actionPin: false,
  actionFavorite: false,
  actionTag: '',
  actionTransform: null,
  priority: 100,
};

/**
 * Renders the Automation Rules manager with quick presets, priority-ordered rule cards,
 * enable/disable toggles, and an inline create/edit form.
 */
export function RulesView({ onToast }: RulesViewProps) {
  const [rules, setRules] = useState<AutomationRule[]>([]);
  const [loading, setLoading] = useState(true);
  const [editing, setEditing] = useState<AutomationRuleInput | null>(null);
  const [saving, setSaving] = useState(false);

  const load = useCallback(async () => {
    setLoading(true);
    try {
      const next = await ipc.listRules();
      setRules(next);
    } catch (e) {
      onToast('error', e instanceof Error ? e.message : 'Failed to load automation rules.');
    } finally {
      setLoading(false);
    }
  }, [onToast]);

  useEffect(() => {
    void load();
  }, [load]);

  const handleSave = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!editing || !editing.name.trim()) {
      onToast('error', 'Please enter a rule name.');
      return;
    }
    setSaving(true);
    try {
      await ipc.upsertRule({
        ...editing,
        name: editing.name.trim(),
        matchFormatKind: editing.matchFormatKind || null,
        matchSourceApp: editing.matchSourceApp?.trim() || null,
        matchPattern: editing.matchPattern?.trim() || null,
        actionTag: editing.actionTag?.trim() || null,
        actionTransform: editing.actionTransform || null,
      });
      setEditing(null);
      await load();
      onToast('success', 'Automation rule saved.');
    } catch (err) {
      onToast('error', err instanceof Error ? err.message : 'Could not save rule.');
    } finally {
      setSaving(false);
    }
  };

  const applyPreset = (preset: AutomationRuleInput) => {
    setEditing({ ...preset });
  };

  return (
    <main className="flex min-w-0 flex-1 flex-col overflow-y-auto bg-[var(--canvas)] px-6 py-6">
      <div className="mx-auto w-full max-w-4xl space-y-6">
        <header className="flex flex-wrap items-center justify-between gap-3">
          <div>
            <div className="flex items-center gap-2">
              <Wand2 className="h-5 w-5 text-[var(--primary)]" />
              <h1 className="text-[20px] font-semibold tracking-tight text-[var(--text)]">
                Automation Rules
              </h1>
            </div>
            <p className="mt-1 flex items-center gap-1.5 text-[12.5px] text-[var(--muted)]">
              <ShieldCheck className="h-3.5 w-3.5 text-[var(--success)]" />
              Runs 100% locally on new clipboard captures in priority order.
            </p>
          </div>
          <button
            type="button"
            onClick={() => setEditing({ ...EMPTY_FORM })}
            className="cv-focus inline-flex items-center gap-1.5 rounded-[8px] bg-[var(--primary)] px-3 py-1.5 text-[12.5px] font-medium text-white transition-colors hover:bg-[var(--primary-hover)]"
          >
            <Plus className="h-4 w-4" />
            New rule
          </button>
        </header>

        {/* Quick presets */}
        {!editing && (
          <div className="flex flex-wrap items-center gap-2 text-[11.5px]">
            <span className="font-medium text-[var(--muted)]">Quick presets:</span>
            <button
              type="button"
              onClick={() =>
                applyPreset({
                  ...EMPTY_FORM,
                  name: 'Clean UTM links',
                  matchFormatKind: 'url',
                  matchPattern: 'utm_',
                  actionTag: 'clean-link',
                  actionTransform: 'url_clean',
                  priority: 10,
                })
              }
              className="cv-focus rounded-full border border-[var(--border)] bg-[var(--surface)] px-2.5 py-1 text-[var(--text)] hover:border-[var(--primary)] hover:text-[var(--primary)]"
            >
              + Clean UTM links
            </button>
            <button
              type="button"
              onClick={() =>
                applyPreset({
                  ...EMPTY_FORM,
                  name: 'Auto-pin terminal commands',
                  matchFormatKind: 'code',
                  matchSourceApp: 'Terminal',
                  actionPin: true,
                  actionTag: 'cli',
                  priority: 20,
                })
              }
              className="cv-focus rounded-full border border-[var(--border)] bg-[var(--surface)] px-2.5 py-1 text-[var(--text)] hover:border-[var(--primary)] hover:text-[var(--primary)]"
            >
              + Auto-pin terminal commands
            </button>
            <button
              type="button"
              onClick={() =>
                applyPreset({
                  ...EMPTY_FORM,
                  name: 'Pretty-print JSON copies',
                  matchFormatKind: 'code',
                  matchPattern: '^\\s*[\\{\\[]',
                  matchIsRegex: true,
                  actionTag: 'json',
                  actionTransform: 'json_pretty',
                  priority: 30,
                })
              }
              className="cv-focus rounded-full border border-[var(--border)] bg-[var(--surface)] px-2.5 py-1 text-[var(--text)] hover:border-[var(--primary)] hover:text-[var(--primary)]"
            >
              + Format JSON automatically
            </button>
          </div>
        )}

        {/* Rule editor */}
        {editing && (
          <form
            onSubmit={(e) => void handleSave(e)}
            className="space-y-4 rounded-[12px] border border-[var(--primary)]/40 bg-[var(--surface)] p-5"
          >
            <h2 className="text-[14px] font-semibold text-[var(--text)]">
              {editing.id ? 'Edit rule' : 'Create automation rule'}
            </h2>

            <div className="grid gap-3 md:grid-cols-4">
              <label className="md:col-span-3 block space-y-1 text-[12px]">
                <span className="font-medium text-[var(--muted)]">Rule name</span>
                <input
                  type="text"
                  required
                  value={editing.name}
                  onChange={(e) => setEditing({ ...editing, name: e.target.value })}
                  placeholder="e.g. Clean tracking params from URLs"
                  className="cv-focus w-full rounded-[8px] border border-[var(--border)] bg-[var(--canvas)] px-3 py-1.5 text-[13px] text-[var(--text)]"
                />
              </label>
              <label className="block space-y-1 text-[12px]">
                <span className="font-medium text-[var(--muted)]">Priority (lower runs first)</span>
                <input
                  type="number"
                  value={editing.priority}
                  onChange={(e) =>
                    setEditing({ ...editing, priority: Number(e.target.value) || 100 })
                  }
                  className="cv-focus w-full rounded-[8px] border border-[var(--border)] bg-[var(--canvas)] px-3 py-1.5 text-[13px] text-[var(--text)]"
                />
              </label>
            </div>

            <div className="grid gap-3 md:grid-cols-3">
              <label className="block space-y-1 text-[12px]">
                <span className="font-medium text-[var(--muted)]">Match content type</span>
                <select
                  value={editing.matchFormatKind ?? ''}
                  onChange={(e) =>
                    setEditing({ ...editing, matchFormatKind: e.target.value || '' })
                  }
                  className="cv-focus w-full rounded-[8px] border border-[var(--border)] bg-[var(--canvas)] px-3 py-1.5 text-[13px] text-[var(--text)]"
                >
                  {FORMAT_OPTIONS.map((o) => (
                    <option key={o.value} value={o.value}>
                      {o.label}
                    </option>
                  ))}
                </select>
              </label>

              <label className="block space-y-1 text-[12px]">
                <span className="font-medium text-[var(--muted)]">Match source app (contains)</span>
                <input
                  type="text"
                  value={editing.matchSourceApp ?? ''}
                  onChange={(e) => setEditing({ ...editing, matchSourceApp: e.target.value })}
                  placeholder="e.g. VS Code, Chrome"
                  className="cv-focus w-full rounded-[8px] border border-[var(--border)] bg-[var(--canvas)] px-3 py-1.5 text-[13px] text-[var(--text)]"
                />
              </label>

              <label className="block space-y-1 text-[12px]">
                <span className="font-medium text-[var(--muted)]">Match text / pattern</span>
                <input
                  type="text"
                  value={editing.matchPattern ?? ''}
                  onChange={(e) => setEditing({ ...editing, matchPattern: e.target.value })}
                  placeholder={editing.matchIsRegex ? '^https://.*' : 'e.g. utm_'}
                  className="cv-focus w-full rounded-[8px] border border-[var(--border)] bg-[var(--canvas)] px-3 py-1.5 text-[13px] text-[var(--text)]"
                />
              </label>
            </div>

            <div className="flex flex-wrap items-center gap-5 text-[12.5px] text-[var(--text)]">
              <label className="inline-flex items-center gap-2">
                <input
                  type="checkbox"
                  checked={editing.matchIsRegex}
                  onChange={(e) => setEditing({ ...editing, matchIsRegex: e.target.checked })}
                />
                Use regex for pattern
              </label>
              <label className="inline-flex items-center gap-2">
                <input
                  type="checkbox"
                  checked={editing.actionSkip}
                  onChange={(e) => setEditing({ ...editing, actionSkip: e.target.checked })}
                />
                <span className="text-[var(--danger)]">Skip saving match</span>
              </label>
              <label className="inline-flex items-center gap-2">
                <input
                  type="checkbox"
                  checked={editing.actionPin}
                  disabled={editing.actionSkip}
                  onChange={(e) => setEditing({ ...editing, actionPin: e.target.checked })}
                />
                Auto-pin
              </label>
              <label className="inline-flex items-center gap-2">
                <input
                  type="checkbox"
                  checked={editing.actionFavorite}
                  disabled={editing.actionSkip}
                  onChange={(e) => setEditing({ ...editing, actionFavorite: e.target.checked })}
                />
                Auto-favorite
              </label>
            </div>

            {!editing.actionSkip && (
              <div className="grid gap-3 md:grid-cols-2">
                <label className="block space-y-1 text-[12px]">
                  <span className="font-medium text-[var(--muted)]">Auto-add tag</span>
                  <input
                    type="text"
                    value={editing.actionTag ?? ''}
                    onChange={(e) => setEditing({ ...editing, actionTag: e.target.value })}
                    placeholder="e.g. work, cli, clean-link"
                    className="cv-focus w-full rounded-[8px] border border-[var(--border)] bg-[var(--canvas)] px-3 py-1.5 text-[13px] text-[var(--text)]"
                  />
                </label>
                <label className="block space-y-1 text-[12px]">
                  <span className="font-medium text-[var(--muted)]">Transform captured text</span>
                  <select
                    value={editing.actionTransform ?? ''}
                    onChange={(e) =>
                      setEditing({
                        ...editing,
                        actionTransform: (e.target.value || null) as TransformKind | null,
                      })
                    }
                    className="cv-focus w-full rounded-[8px] border border-[var(--border)] bg-[var(--canvas)] px-3 py-1.5 text-[13px] text-[var(--text)]"
                  >
                    {TRANSFORM_OPTIONS.map((o) => (
                      <option key={o.value} value={o.value}>
                        {o.label}
                      </option>
                    ))}
                  </select>
                </label>
              </div>
            )}

            <div className="flex items-center justify-end gap-2 pt-1">
              <button
                type="button"
                onClick={() => setEditing(null)}
                className="cv-focus rounded-[8px] border border-[var(--border)] px-3 py-1.5 text-[12.5px] font-medium text-[var(--muted)] hover:text-[var(--text)]"
              >
                Cancel
              </button>
              <button
                type="submit"
                disabled={saving}
                className="cv-focus rounded-[8px] bg-[var(--primary)] px-3.5 py-1.5 text-[12.5px] font-medium text-white hover:bg-[var(--primary-hover)] disabled:opacity-60"
              >
                {saving ? 'Saving…' : 'Save rule'}
              </button>
            </div>
          </form>
        )}

        {/* Rules list */}
        <section className="space-y-3">
          {loading ? (
            <div className="rounded-[12px] border border-[var(--border)] bg-[var(--surface)] p-8 text-center text-[13px] text-[var(--muted)]">
              Loading rules…
            </div>
          ) : rules.length === 0 ? (
            <div className="rounded-[12px] border border-[var(--border)] bg-[var(--surface)] p-8 text-center text-[13px] text-[var(--muted)]">
              No automation rules yet. Click <strong>New rule</strong> or choose a quick preset above.
            </div>
          ) : (
            rules.map((rule) => (
              <div
                key={rule.id}
                className="flex flex-wrap items-center justify-between gap-4 rounded-[12px] border border-[var(--border)] bg-[var(--surface)] p-4"
              >
                <div className="min-w-0 flex-1 space-y-1.5">
                  <div className="flex items-center gap-2">
                    <span className="text-[14px] font-semibold text-[var(--text)]">{rule.name}</span>
                    <span className="rounded-full bg-[var(--raised)] px-2 py-0.5 text-[10.5px] font-medium text-[var(--muted)]">
                      #{rule.priority}
                    </span>
                  </div>
                  <div className="flex flex-wrap gap-1.5 text-[11px]">
                    {rule.matchFormatKind && (
                      <Badge text={`type: ${rule.matchFormatKind}`} />
                    )}
                    {rule.matchSourceApp && (
                      <Badge text={`app contains: ${rule.matchSourceApp}`} />
                    )}
                    {rule.matchPattern && (
                      <Badge
                        text={`${rule.matchIsRegex ? 'regex' : 'contains'}: ${rule.matchPattern}`}
                      />
                    )}
                    {rule.actionSkip && <Badge text="skip" danger />}
                    {rule.actionPin && <Badge text="pin" accent />}
                    {rule.actionFavorite && <Badge text="favorite" accent />}
                    {rule.actionTag && <Badge text={`tag: #${rule.actionTag}`} accent />}
                    {rule.actionTransform && <Badge text={`transform: ${rule.actionTransform}`} accent />}
                  </div>
                </div>

                <div className="flex items-center gap-3">
                  <Toggle
                    checked={rule.enabled}
                    label={`Toggle rule ${rule.name}`}
                    onChange={(next) => {
                      void ipc.toggleRule(rule.id, next).then(() => load());
                    }}
                  />
                  <button
                    type="button"
                    aria-label={`Edit rule ${rule.name}`}
                    onClick={() =>
                      setEditing({
                        id: rule.id,
                        name: rule.name,
                        enabled: rule.enabled,
                        matchFormatKind: rule.matchFormatKind ?? '',
                        matchSourceApp: rule.matchSourceApp ?? '',
                        matchPattern: rule.matchPattern ?? '',
                        matchIsRegex: rule.matchIsRegex,
                        actionSkip: rule.actionSkip,
                        actionPin: rule.actionPin,
                        actionFavorite: rule.actionFavorite,
                        actionTag: rule.actionTag ?? '',
                        actionTransform: rule.actionTransform,
                        priority: rule.priority,
                      })
                    }
                    className="cv-focus rounded-[6px] p-1.5 text-[var(--muted)] hover:bg-[var(--raised)] hover:text-[var(--text)]"
                  >
                    <Pencil className="h-4 w-4" />
                  </button>
                  <button
                    type="button"
                    aria-label={`Delete rule ${rule.name}`}
                    onClick={() => {
                      void ipc.deleteRule(rule.id).then(() => {
                        onToast('info', 'Automation rule deleted.');
                        void load();
                      });
                    }}
                    className="cv-focus rounded-[6px] p-1.5 text-[var(--muted)] hover:bg-[var(--danger-soft)] hover:text-[var(--danger)]"
                  >
                    <Trash2 className="h-4 w-4" />
                  </button>
                </div>
              </div>
            ))
          )}
        </section>
      </div>
    </main>
  );
}

/** Small pill label displaying a rule condition or action summary. */
function Badge({
  text,
  accent = false,
  danger = false,
}: {
  text: string;
  accent?: boolean;
  danger?: boolean;
}) {
  const cls = danger
    ? 'bg-[var(--danger-soft)] text-[var(--danger)]'
    : accent
      ? 'bg-[var(--primary-soft)] text-[var(--primary)]'
      : 'bg-[var(--raised)] text-[var(--muted)]';
  return <span className={`rounded-full px-2 py-0.5 font-medium ${cls}`}>{text}</span>;
}
