/**
 * @file Multi-tab application Settings view covering General, Appearance, Clipboard,
 * Keyboard Shortcuts, Privacy & Security, Storage & Retention, Backup & Restore, and About.
 */
import { useState, useEffect, type ReactNode } from 'react';
import {
  Settings,
  Palette,
  Clipboard,
  Keyboard,
  ShieldCheck,
  HardDrive,
  Archive,
  Info,
  Plus,
  X,
  Coffee,
} from 'lucide-react';
import type {
  AppSettings,
  MonitoringStatus,
  PlatformCapabilities,
  PrivacyExclusion,
  ShortcutStatus,
  StorageUsage,
  VaultStatus,
} from '@/entities/types';
import type { SettingsTab } from '@/app/store/uiSlice';
import { ipc, isTauriRuntime } from '@/shared/ipc/client';
import { formatBytes } from '@/shared/lib/formatBytes';
import { cn } from '@/shared/lib/cn';
import { Button } from '@/shared/ui/Button';
import { Toggle } from '@/shared/ui/Toggle';
import { Keycap } from '@/shared/ui/Keycap';

/** Props for the `SettingsView` container component. */
interface SettingsViewProps {
  tab: SettingsTab;
  settings: AppSettings;
  status: MonitoringStatus;
  onTabChange: (tab: SettingsTab) => void;
  onUpdateSettings: (next: AppSettings) => void;
  onSetPaused: (paused: boolean) => void;
  onSetPrivateMode: (privateMode: boolean) => void;
  onFullReset: () => void;
  onToast: (kind: 'info' | 'success' | 'error', text: string) => void;
}

const TABS: Array<{ id: SettingsTab; label: string; icon: typeof Settings }> = [
  { id: 'general', label: 'General', icon: Settings },
  { id: 'appearance', label: 'Appearance', icon: Palette },
  { id: 'clipboard', label: 'Clipboard', icon: Clipboard },
  { id: 'shortcuts', label: 'Keyboard shortcuts', icon: Keyboard },
  { id: 'privacy', label: 'Privacy & Security', icon: ShieldCheck },
  { id: 'storage', label: 'Storage & Retention', icon: HardDrive },
  { id: 'backup', label: 'Backup & Restore', icon: Archive },
  { id: 'about', label: 'About', icon: Info },
];

/**
 * Renders the Settings sub-navigation sidebar and the active configuration panel,
 * including app exclusions, vault protection mode switching, shortcut recording, and encrypted backups.
 */
export function SettingsView({
  tab,
  settings,
  status,
  onTabChange,
  onUpdateSettings,
  onSetPaused,
  onSetPrivateMode,
  onFullReset,
  onToast,
}: SettingsViewProps) {
  const [exclusions, setExclusions] = useState<PrivacyExclusion[]>([]);
  const [newAppName, setNewAppName] = useState('');
  const [usage, setUsage] = useState<StorageUsage | null>(null);
  const [capabilities, setCapabilities] = useState<PlatformCapabilities | null>(null);
  const [shortcuts, setShortcuts] = useState<ShortcutStatus[]>([]);
  const [confirmReset, setConfirmReset] = useState(false);
  const [backupPassphrase, setBackupPassphrase] = useState('');
  const [confirmCsvExport, setConfirmCsvExport] = useState(false);
  const [editingShortcut, setEditingShortcut] = useState<string | null>(null);
  const [shortcutDraft, setShortcutDraft] = useState('');
  const [vaultStatus, setVaultStatus] = useState<VaultStatus | null>(null);
  const [currentPw, setCurrentPw] = useState('');
  const [newPw, setNewPw] = useState('');
  const [switchingMode, setSwitchingMode] = useState(false);

  // Refresh dynamic backend metadata whenever the active tab or settings revision changes.
  useEffect(() => {
    void ipc.listExclusions().then(setExclusions);
    void ipc.getStorageUsage().then(setUsage);
    void ipc.getPlatformCapabilities().then(setCapabilities);
    void ipc.getShortcutStatuses().then(setShortcuts);
    void ipc.getVaultStatus().then(setVaultStatus);
  }, [tab, settings.revision]);

  const patch = (partial: Partial<AppSettings>) => {
    onUpdateSettings({ ...settings, ...partial });
  };

  const handleAddExclusion = async () => {
    const trimmed = newAppName.trim();
    if (!trimmed) return;
    const key = trimmed.toLowerCase().replace(/\s+/g, '');
    await ipc.addExclusion(key, trimmed);
    setNewAppName('');
    setExclusions(await ipc.listExclusions());
    onToast('success', `Excluded "${trimmed}" from capture.`);
  };

  const handleRemoveExclusion = async (id: number) => {
    await ipc.removeExclusion(id);
    setExclusions(await ipc.listExclusions());
  };

  const handleExportBackup = async () => {
    // Native save dialog and age encryption are only available in the Tauri desktop shell.
    if (!isTauriRuntime()) {
      onToast('info', 'Encrypted backup export is available in the desktop app.');
      return;
    }
    if (backupPassphrase.length < 8) {
      onToast('error', 'Enter a backup passphrase (at least 8 characters).');
      return;
    }
    try {
      const { save } = await import('@tauri-apps/plugin-dialog');
      const destination = await save({
        defaultPath: 'clipvault-backup.cvbak.age',
        filters: [{ name: 'ClipVault Encrypted Backup', extensions: ['age'] }],
      });
      if (!destination) return;
      const pw = backupPassphrase;
      setBackupPassphrase('');
      const summary = await ipc.exportBackup(destination, pw);
      onToast('success', `Exported ${summary.itemCount} items to encrypted age backup.`);
    } catch (e) {
      setBackupPassphrase('');
      onToast('error', e instanceof Error ? e.message : 'Export failed.');
    }
  };

  const handleExportCsv = async () => {
    // Native save dialog and file export require the Tauri desktop runtime.
    if (!isTauriRuntime()) {
      onToast('info', 'CSV export is available in the desktop app.');
      return;
    }
    try {
      const { save } = await import('@tauri-apps/plugin-dialog');
      const destination = await save({
        defaultPath: 'clipvault-export.csv',
        filters: [{ name: 'CSV Spreadsheet', extensions: ['csv'] }],
      });
      if (!destination) return;
      const count = await ipc.exportCsv(destination, false);
      setConfirmCsvExport(false);
      onToast('success', `Exported ${count} items to CSV (sensitive items omitted).`);
    } catch (e) {
      onToast('error', e instanceof Error ? e.message : 'CSV export failed.');
    }
  };

  const handleRestoreBackup = async () => {
    // Native open dialog and age decryption require the Tauri desktop runtime.
    if (!isTauriRuntime()) {
      onToast('info', 'Encrypted backup restore is available in the desktop app.');
      return;
    }
    if (!backupPassphrase) {
      onToast('error', 'Enter the backup passphrase to restore.');
      return;
    }
    try {
      const { open } = await import('@tauri-apps/plugin-dialog');
      const source = await open({
        multiple: false,
        filters: [{ name: 'ClipVault Encrypted Backup', extensions: ['age'] }],
      });
      if (!source || typeof source !== 'string') return;
      const pw = backupPassphrase;
      setBackupPassphrase('');
      const res = await ipc.restoreBackup(source, pw);
      onToast(
        'success',
        `Restored ${res.restoredItems} items (${res.skippedDuplicates} duplicates skipped).`,
      );
    } catch (e) {
      setBackupPassphrase('');
      onToast('error', e instanceof Error ? e.message : 'Restore failed.');
    }
  };

  return (
    <div className="flex h-full min-w-0 flex-1 bg-[var(--canvas)]">
      {/* Sub-navigation */}
      <nav className="w-[220px] shrink-0 border-r border-[var(--border)] bg-[var(--surface)]/70 p-3">
        <div className="mb-3 px-2 text-[12px] font-semibold text-[var(--muted)]">Settings</div>
        <div className="space-y-0.5">
          {TABS.map((t) => {
            const Icon = t.icon;
            const active = tab === t.id;
            return (
              <button
                key={t.id}
                type="button"
                onClick={() => onTabChange(t.id)}
                className={cn(
                  'cv-focus flex w-full items-center gap-2.5 rounded-[8px] px-2.5 py-2 text-left text-[13px] font-medium transition-colors',
                  active
                    ? 'bg-[var(--primary-soft)] text-[var(--primary)]'
                    : 'text-[var(--muted)] hover:bg-[var(--raised)] hover:text-[var(--text)]',
                )}
              >
                <Icon className="h-4 w-4 shrink-0" />
                <span className="truncate">{t.label}</span>
              </button>
            );
          })}
        </div>
      </nav>

      {/* Content */}
      <div className="flex-1 overflow-y-auto px-8 py-6">
        <div className="mx-auto max-w-2xl space-y-6">
          {tab === 'privacy' && (
            <>
              <div className="flex items-start justify-between gap-4">
                <div>
                  <h1 className="text-[22px] font-semibold text-[var(--text)]">Privacy & Security</h1>
                  <p className="mt-0.5 text-[13px] text-[var(--muted)]">
                    Control what gets captured, exclude sensitive apps, and manage local data.
                  </p>
                </div>
                <span className="inline-flex items-center gap-1.5 rounded-full border border-[var(--success)]/30 bg-[var(--success-soft)] px-2.5 py-1 text-[11.5px] font-medium text-[var(--success)]">
                  <ShieldCheck className="h-3.5 w-3.5" />
                  Local only
                </span>
              </div>

              <div className="grid gap-3 sm:grid-cols-2">
                <Card>
                  <div className="flex items-start justify-between gap-3">
                    <div>
                      <div className="font-semibold text-[var(--text)]">Private mode</div>
                      <p className="mt-1 text-[12px] text-[var(--muted)]">
                        Temporarily stop saving new clipboard items without changing settings.
                      </p>
                    </div>
                    <Toggle
                      label="Private mode"
                      checked={status.privateMode}
                      onChange={onSetPrivateMode}
                    />
                  </div>
                </Card>

                <Card>
                  <div className="flex items-start justify-between gap-3">
                    <div>
                      <div className="font-semibold text-[var(--text)]">Clipboard monitoring</div>
                      <p className="mt-1 text-[12px] text-[var(--muted)]">
                        Capture allowed clipboard items into your local SQLite history.
                      </p>
                    </div>
                    <Toggle
                      label="Clipboard monitoring"
                      checked={settings.consentGranted && !status.paused}
                      onChange={(next) => {
                        if (!settings.consentGranted && next) {
                          patch({ consentGranted: true });
                        }
                        onSetPaused(!next);
                      }}
                    />
                  </div>
                </Card>
              </div>

              <Card title="Excluded applications" description="Clipboard data from these apps will not be saved.">
                <div className="space-y-2">
                  {exclusions.length === 0 ? (
                    <div className="rounded-[8px] border border-dashed border-[var(--border)] px-3 py-4 text-center text-[12px] text-[var(--muted)]">
                      No excluded applications yet.
                    </div>
                  ) : (
                    exclusions.map((ex) => (
                      <div
                        key={ex.id}
                        className="flex items-center justify-between rounded-[8px] border border-[var(--border)] bg-[var(--canvas)] px-3 py-2"
                      >
                        <span className="text-[13px] text-[var(--text)]">{ex.displayName}</span>
                        <button
                          type="button"
                          aria-label={`Remove ${ex.displayName}`}
                          onClick={() => void handleRemoveExclusion(ex.id)}
                          className="cv-focus rounded p-1 text-[var(--muted)] hover:text-[var(--danger)]"
                        >
                          <X className="h-4 w-4" />
                        </button>
                      </div>
                    ))
                  )}
                  <div className="flex gap-2 pt-2">
                    <input
                      type="text"
                      value={newAppName}
                      onChange={(e) => setNewAppName(e.target.value)}
                      onKeyDown={(e) => {
                        if (e.key === 'Enter') void handleAddExclusion();
                      }}
                      placeholder="App name or executable (e.g. keepassxc.exe)"
                      className="cv-focus flex-1 rounded-[8px] border border-[var(--border)] bg-[var(--canvas)] px-3 py-1.5 text-[13px] text-[var(--text)] placeholder-[var(--muted)]"
                    />
                    <Button size="sm" onClick={() => void handleAddExclusion()}>
                      <Plus className="h-3.5 w-3.5" />
                      Add
                    </Button>
                  </div>
                </div>
              </Card>

              <Card title="Sensitive content">
                <div className="divide-y divide-[var(--border)]">
                  <ToggleRow
                    title="Ignore confidential clipboard flags"
                    description="Skip items marked as confidential by the OS or password managers when available."
                    checked={settings.ignoreConfidentialClipboard}
                    onChange={(v) => patch({ ignoreConfidentialClipboard: v })}
                  />
                  <ToggleRow
                    title="Skip likely credentials"
                    description="Best-effort filtering for private keys, API tokens, and bearer headers."
                    checked={settings.skipLikelyCredentials}
                    onChange={(v) => patch({ skipLikelyCredentials: v })}
                  />
                  <ToggleRow
                    title="Strict exclusion mode"
                    description="When exclusions are configured, skip captures if the source app cannot be identified."
                    checked={settings.strictExclusion}
                    onChange={(v) => patch({ strictExclusion: v })}
                  />
                </div>
              </Card>

              <Card title="Data protection status">
                <div className="space-y-4">
                  <div className="flex items-start gap-3 text-[12.5px] text-[var(--muted)]">
                    <ShieldCheck className="mt-0.5 h-4 w-4 shrink-0 text-[var(--success)]" />
                    <p className="m-0">
                      Local history, FTS5 search index, and metadata are encrypted at rest with
                      SQLCipher. Attachments use per-object AES-256-GCM envelopes (CVE1), root keys
                      are protected with{' '}
                      <strong className="text-[var(--text)]">
                        {vaultStatus?.mode === 'passphrase'
                          ? 'Master Passphrase (Argon2id)'
                          : 'Windows user-scoped DPAPI'}
                      </strong>
                      , and backups require age passphrase encryption.
                    </p>
                  </div>

                  {vaultStatus && (
                    <div className="rounded-[9px] border border-[var(--border)] bg-[var(--canvas)] p-3.5">
                      <div className="mb-2 flex items-center justify-between gap-2">
                        <div className="text-[12.5px] font-semibold text-[var(--text)]">
                          Unlock protection mode
                        </div>
                        <span className="rounded-full bg-[var(--primary-soft)] px-2 py-0.5 text-[11px] font-medium text-[var(--primary)]">
                          {vaultStatus.mode === 'passphrase' ? 'Passphrase' : 'OS-protected'}
                        </span>
                      </div>

                      {vaultStatus.mode === 'passphrase' ? (
                        <div className="flex flex-wrap items-end gap-2">
                          <input
                            type="password"
                            value={currentPw}
                            onChange={(e) => setCurrentPw(e.target.value)}
                            autoComplete="off"
                            placeholder="Current passphrase"
                            className="cv-focus min-w-[180px] flex-1 rounded-[7px] border border-[var(--border)] bg-[var(--surface)] px-2.5 py-1.5 text-[12.5px] text-[var(--text)]"
                          />
                          <Button
                            size="sm"
                            disabled={switchingMode || !currentPw}
                            onClick={() => {
                              const cp = currentPw;
                              setCurrentPw('');
                              setSwitchingMode(true);
                              void ipc
                                .changeVaultProtection('os_protected', cp)
                                .then((next) => {
                                  setVaultStatus(next);
                                  onToast('success', 'Switched to OS-protected (DPAPI) unlock.');
                                })
                                .catch((e) =>
                                  onToast('error', e instanceof Error ? e.message : 'Mode switch failed.'),
                                )
                                .finally(() => setSwitchingMode(false));
                            }}
                          >
                            Switch to OS-protected
                          </Button>
                        </div>
                      ) : (
                        <div className="flex flex-wrap items-end gap-2">
                          <input
                            type="password"
                            value={newPw}
                            onChange={(e) => setNewPw(e.target.value)}
                            autoComplete="off"
                            placeholder="New passphrase (min 8 chars)"
                            className="cv-focus min-w-[180px] flex-1 rounded-[7px] border border-[var(--border)] bg-[var(--surface)] px-2.5 py-1.5 text-[12.5px] text-[var(--text)]"
                          />
                          <Button
                            size="sm"
                            variant="primary"
                            disabled={switchingMode || newPw.length < 8}
                            onClick={() => {
                              const np = newPw;
                              setNewPw('');
                              setSwitchingMode(true);
                              void ipc
                                .changeVaultProtection('passphrase', undefined, np)
                                .then((next) => {
                                  setVaultStatus(next);
                                  onToast(
                                    'success',
                                    'Switched to Passphrase mode. You will need this passphrase to unlock.',
                                  );
                                })
                                .catch((e) =>
                                  onToast('error', e instanceof Error ? e.message : 'Mode switch failed.'),
                                )
                                .finally(() => setSwitchingMode(false));
                            }}
                          >
                            Enable passphrase mode
                          </Button>
                        </div>
                      )}
                    </div>
                  )}
                </div>
              </Card>
            </>
          )}

          {tab === 'general' && (
            <>
              <Header title="General" subtitle="Startup and window behavior." />
              <Card>
                <div className="divide-y divide-[var(--border)]">
                  <ToggleRow
                    title="Close to system tray"
                    description="Hide the window when closed so background capture continues."
                    checked={settings.closeToTray}
                    onChange={(v) => patch({ closeToTray: v })}
                  />
                  <ToggleRow
                    title="Start minimized"
                    description="Launch quietly in the system tray."
                    checked={settings.startMinimized}
                    onChange={(v) => patch({ startMinimized: v })}
                  />
                  <ToggleRow
                    title="Launch at login"
                    description="Automatically start ClipVault when you sign in (configure via OS startup)."
                    checked={settings.launchAtLogin}
                    onChange={(v) => patch({ launchAtLogin: v })}
                  />
                </div>
              </Card>
            </>
          )}

          {tab === 'appearance' && (
            <>
              <Header title="Appearance" subtitle="Customize theme, density, and motion." />
              <Card title="Theme">
                <div className="grid grid-cols-3 gap-2.5">
                  {(['dark', 'light', 'system'] as const).map((mode) => (
                    <button
                      key={mode}
                      type="button"
                      onClick={() => patch({ theme: mode })}
                      className={cn(
                        'cv-focus rounded-[8px] border px-3 py-2.5 text-[13px] font-medium capitalize transition-colors',
                        settings.theme === mode
                          ? 'border-[var(--primary)] bg-[var(--primary-soft)] text-[var(--primary)]'
                          : 'border-[var(--border)] bg-[var(--canvas)] text-[var(--text)] hover:border-[var(--primary)]/50',
                      )}
                    >
                      {mode}
                    </button>
                  ))}
                </div>
              </Card>
              <Card title="List density & motion">
                <div className="divide-y divide-[var(--border)]">
                  <div className="flex items-center justify-between py-3">
                    <div>
                      <div className="font-medium text-[var(--text)]">Row density</div>
                      <div className="text-[12px] text-[var(--muted)]">
                        Choose spacing between clipboard history items.
                      </div>
                    </div>
                    <select
                      value={settings.density}
                      onChange={(e) => patch({ density: e.target.value as 'compact' | 'comfortable' })}
                      className="cv-focus rounded-[7px] border border-[var(--border)] bg-[var(--canvas)] px-2.5 py-1 text-[12px] text-[var(--text)]"
                    >
                      <option value="comfortable">Comfortable</option>
                      <option value="compact">Compact</option>
                    </select>
                  </div>
                  <ToggleRow
                    title="Reduced motion"
                    description="Minimize UI transitions and animations."
                    checked={settings.reducedMotion}
                    onChange={(v) => patch({ reducedMotion: v })}
                  />
                </div>
              </Card>
            </>
          )}

          {tab === 'clipboard' && (
            <>
              <Header title="Clipboard" subtitle="Choose which formats are captured and how duplicates behave." />
              <Card>
                <div className="divide-y divide-[var(--border)]">
                  <ToggleRow
                    title="Capture text, code, links & email"
                    description="Save Unicode plain text and classify subtypes without changing original bytes."
                    checked={settings.captureText}
                    onChange={(v) => patch({ captureText: v })}
                  />
                  <ToggleRow
                    title="Capture images"
                    description="Save image attachments locally with opaque filenames."
                    checked={settings.captureImages}
                    onChange={(v) => patch({ captureImages: v })}
                  />
                  <ToggleRow
                    title="Capture file references"
                    description="Store referenced file paths only (never copies file bytes)."
                    checked={settings.captureFiles}
                    onChange={(v) => patch({ captureFiles: v })}
                  />
                  <ToggleRow
                    title="Keep duplicate entries"
                    description="When off, exact repeated copies update recency and copy count instead."
                    checked={settings.keepDuplicates}
                    onChange={(v) => patch({ keepDuplicates: v })}
                  />
                </div>
              </Card>
            </>
          )}

          {tab === 'shortcuts' && (
            <>
              <Header
                title="Keyboard shortcuts"
                subtitle="Click Edit to record a new global hotkey. Changes re-register immediately."
              />
              <Card>
                <div className="divide-y divide-[var(--border)]">
                  {shortcuts.map((s) => {
                    const isEditing = editingShortcut === s.action;
                    const settingKey =
                      s.action === 'quick_paste'
                        ? 'shortcutQuickPaste'
                        : s.action === 'history'
                          ? 'shortcutHistory'
                          : s.action === 'toggle_monitoring'
                            ? 'shortcutToggleMonitoring'
                            : null;
                    return (
                      <div key={s.action} className="flex items-center justify-between gap-3 py-3">
                        <div>
                          <div className="font-medium capitalize text-[var(--text)]">
                            {s.action.replace(/_/g, ' ')}
                          </div>
                          {s.error ? (
                            <div className="text-[11.5px] text-[var(--danger)]">{s.error}</div>
                          ) : (
                            <div className="text-[11.5px] text-[var(--muted)]">
                              {s.registered ? 'Registered' : 'Not registered'}
                            </div>
                          )}
                        </div>
                        <div className="flex items-center gap-2">
                          {isEditing ? (
                            <>
                              <input
                                type="text"
                                readOnly
                                autoFocus
                                value={shortcutDraft}
                                placeholder="Press keys…"
                                onKeyDown={(e) => {
                                  e.preventDefault();
                                  if (e.key === 'Escape') {
                                    setEditingShortcut(null);
                                    return;
                                  }
                                  if (['Control', 'Shift', 'Alt', 'Meta'].includes(e.key)) return;
                                  const parts: string[] = [];
                                  if (e.ctrlKey || e.metaKey) parts.push('Ctrl');
                                  if (e.shiftKey) parts.push('Shift');
                                  if (e.altKey) parts.push('Alt');
                                  const key = e.key === ' ' ? 'Space' : e.key.length === 1 ? e.key.toUpperCase() : e.key;
                                  parts.push(key);
                                  setShortcutDraft(parts.join('+'));
                                }}
                                className="cv-focus w-40 rounded-[6px] border border-[var(--primary)] bg-[var(--canvas)] px-2.5 py-1 font-mono text-[12px] text-[var(--text)]"
                              />
                              <Button
                                size="sm"
                                variant="primary"
                                disabled={!shortcutDraft || !settingKey}
                                onClick={() => {
                                  if (settingKey && shortcutDraft) {
                                    patch({ [settingKey]: shortcutDraft });
                                    onToast('success', `Shortcut updated to ${shortcutDraft}.`);
                                  }
                                  setEditingShortcut(null);
                                }}
                              >
                                Save
                              </Button>
                              <Button
                                size="sm"
                                variant="ghost"
                                onClick={() => setEditingShortcut(null)}
                              >
                                Cancel
                              </Button>
                            </>
                          ) : (
                            <>
                              <Keycap>{s.binding}</Keycap>
                              {settingKey && (
                                <Button
                                  size="sm"
                                  variant="ghost"
                                  onClick={() => {
                                    setEditingShortcut(s.action);
                                    setShortcutDraft(s.binding);
                                  }}
                                >
                                  Edit
                                </Button>
                              )}
                            </>
                          )}
                        </div>
                      </div>
                    );
                  })}
                </div>
              </Card>
            </>
          )}

          {tab === 'storage' && (
            <>
              <Header title="Storage & Retention" subtitle="Automatic cleanup protects pinned items." />
              {usage && (
                <Card title="Current local usage">
                  <div className="grid grid-cols-2 gap-3 sm:grid-cols-4">
                    <Stat label="Used" value={formatBytes(usage.totalBytes)} />
                    <Stat label="Active items" value={usage.activeItems.toLocaleString()} />
                    <Stat label="Pinned" value={usage.pinnedItems.toLocaleString()} />
                    <Stat label="Trash" value={usage.trashedItems.toLocaleString()} />
                  </div>
                </Card>
              )}
              <Card title="Retention policy">
                <div className="grid gap-4 sm:grid-cols-3">
                  <NumberField
                    label="Retention (days)"
                    value={settings.retentionDays}
                    min={1}
                    max={3650}
                    onChange={(v) => patch({ retentionDays: v })}
                  />
                  <NumberField
                    label="Max unpinned items"
                    value={settings.maxItems}
                    min={10}
                    max={500000}
                    onChange={(v) => patch({ maxItems: v })}
                  />
                  <NumberField
                    label="Trash expiry (days)"
                    value={settings.trashExpiryDays}
                    min={1}
                    max={365}
                    onChange={(v) => patch({ trashExpiryDays: v })}
                  />
                </div>
              </Card>
            </>
          )}

          {tab === 'backup' && (
            <>
              <Header title="Backup & Restore" subtitle="Export or import your local clipboard database." />
              <Card
                title="Encrypted age backup (.cvbak.age)"
                description="All backups are encrypted with standard age passphrase encryption (scrypt KDF). Plaintext backups are disabled."
              >
                <div className="space-y-3">
                  <label className="block">
                    <span className="mb-1 block text-[12px] text-[var(--muted)]">
                      Backup passphrase (min 8 characters; cleared after use)
                    </span>
                    <input
                      type="password"
                      value={backupPassphrase}
                      onChange={(e) => setBackupPassphrase(e.target.value)}
                      autoComplete="off"
                      placeholder="Enter strong backup passphrase"
                      className="cv-focus w-full max-w-sm rounded-[8px] border border-[var(--border)] bg-[var(--canvas)] px-3 py-1.5 text-[13px] text-[var(--text)] placeholder-[var(--muted)]"
                    />
                  </label>
                  <div className="flex flex-wrap gap-2.5">
                    <Button variant="primary" onClick={() => void handleExportBackup()}>
                      Export encrypted backup…
                    </Button>
                    <Button variant="secondary" onClick={() => void handleRestoreBackup()}>
                      Restore encrypted backup…
                    </Button>
                  </div>
                </div>
              </Card>

              <Card
                title="Export to CSV (for Excel / Sheets)"
                description="Exports a readable, unencrypted UTF-8 spreadsheet for viewing outside ClipVault. Flagged sensitive items are omitted automatically."
              >
                {!confirmCsvExport ? (
                  <Button variant="secondary" onClick={() => setConfirmCsvExport(true)}>
                    Export to CSV…
                  </Button>
                ) : (
                  <div className="flex flex-wrap items-center gap-2.5">
                    <span className="w-full text-[12px] text-[var(--warning)]">
                      This file is unencrypted plaintext. Save it only in a trusted location.
                    </span>
                    <Button variant="primary" onClick={() => void handleExportCsv()}>
                      Confirm &amp; choose location
                    </Button>
                    <Button variant="ghost" onClick={() => setConfirmCsvExport(false)}>
                      Cancel
                    </Button>
                  </div>
                )}
              </Card>

              <Card title="Danger zone" description="Permanently delete all local history, trash, exclusions, and reset settings.">
                {!confirmReset ? (
                  <Button variant="danger" onClick={() => setConfirmReset(true)}>
                    Reset all local data…
                  </Button>
                ) : (
                  <div className="flex items-center gap-2.5">
                    <Button
                      variant="danger"
                      onClick={() => {
                        setConfirmReset(false);
                        onFullReset();
                      }}
                    >
                      Confirm full reset
                    </Button>
                    <Button variant="ghost" onClick={() => setConfirmReset(false)}>
                      Cancel
                    </Button>
                  </div>
                )}
              </Card>
            </>
          )}

          {tab === 'about' && (
            <>
              <Header title="About ClipVault" subtitle="Version 0.1.0 — 100% local desktop clipboard manager." />
              <Card
                title="Support ClipVault"
                description="ClipVault is free, local, and ad-free. If it saves you time, you can support ongoing development."
              >
                <a
                  href="https://buymeacoffee.com/akshaytare"
                  target="_blank"
                  rel="noopener noreferrer"
                  className="cv-focus inline-flex items-center gap-2 rounded-[8px] border border-[var(--border)] bg-[var(--raised)] px-3.5 py-2 text-[13px] font-medium text-[var(--text)] hover:border-[var(--primary)]"
                >
                  <Coffee className="h-4 w-4 text-[var(--warning)]" />
                  Buy Me a Coffee
                </a>
              </Card>
              {capabilities && (
                <Card title={`Platform capabilities (${capabilities.os} / ${capabilities.session})`}>
                  <div className="divide-y divide-[var(--border)] text-[12.5px]">
                    {(
                      [
                        ['Clipboard capture', capabilities.capture],
                        ['Source app detection', capabilities.sourceApp],
                        ['Global shortcuts', capabilities.globalShortcuts],
                        ['Focus recovery', capabilities.focusRecovery],
                        ['Auto paste', capabilities.autoPaste],
                      ] as const
                    ).map(([label, cap]) => (
                      <div key={label} className="flex items-start justify-between gap-4 py-2.5">
                        <div>
                          <div className="font-medium text-[var(--text)]">{label}</div>
                          <div className="text-[12px] text-[var(--muted)]">{cap.note}</div>
                        </div>
                        <span
                          className={cn(
                            'shrink-0 rounded-full px-2 py-0.5 text-[11px] font-medium capitalize',
                            cap.status === 'supported'
                              ? 'bg-[var(--success-soft)] text-[var(--success)]'
                              : cap.status === 'degraded'
                                ? 'bg-[var(--warning-soft)] text-[var(--warning)]'
                                : 'bg-[var(--raised)] text-[var(--muted)]',
                          )}
                        >
                          {cap.status.replace('_', ' ')}
                        </span>
                      </div>
                    ))}
                  </div>
                </Card>
              )}
            </>
          )}
        </div>
      </div>
    </div>
  );
}

/** Section header displaying a Settings panel title and subtitle. */
function Header({ title, subtitle }: { title: string; subtitle: string }) {
  return (
    <div>
      <h1 className="text-[22px] font-semibold text-[var(--text)]">{title}</h1>
      <p className="mt-0.5 text-[13px] text-[var(--muted)]">{subtitle}</p>
    </div>
  );
}

/** Surface container grouping related Settings controls with optional heading text. */
function Card({
  title,
  description,
  children,
}: {
  title?: string;
  description?: string;
  children: ReactNode;
}) {
  return (
    <div className="rounded-[12px] border border-[var(--border)] bg-[var(--surface)] p-4">
      {title && (
        <div className="mb-3">
          <div className="text-[14px] font-semibold text-[var(--text)]">{title}</div>
          {description && <div className="mt-0.5 text-[12px] text-[var(--muted)]">{description}</div>}
        </div>
      )}
      {children}
    </div>
  );
}

/** Label, description, and aligned `Toggle` switch row used inside Settings cards. */
function ToggleRow({
  title,
  description,
  checked,
  onChange,
}: {
  title: string;
  description: string;
  checked: boolean;
  onChange: (v: boolean) => void;
}) {
  return (
    <div className="flex items-center justify-between gap-4 py-3 first:pt-0 last:pb-0">
      <div>
        <div className="font-medium text-[var(--text)]">{title}</div>
        <div className="text-[12px] text-[var(--muted)]">{description}</div>
      </div>
      <Toggle label={title} checked={checked} onChange={onChange} />
    </div>
  );
}

/** Compact metric tile displaying a storage or item count figure. */
function Stat({ label, value }: { label: string; value: string }) {
  return (
    <div className="rounded-[8px] border border-[var(--border)] bg-[var(--canvas)] p-3">
      <div className="text-[11px] text-[var(--muted)]">{label}</div>
      <div className="mt-0.5 text-[16px] font-semibold text-[var(--text)]">{value}</div>
    </div>
  );
}

/** Bounded numeric input that only commits finite values within `[min, max]`. */
function NumberField({
  label,
  value,
  min,
  max,
  onChange,
}: {
  label: string;
  value: number;
  min: number;
  max: number;
  onChange: (next: number) => void;
}) {
  return (
    <label className="block">
      <span className="mb-1 block text-[12px] text-[var(--muted)]">{label}</span>
      <input
        type="number"
        min={min}
        max={max}
        value={value}
        onChange={(e) => {
          const n = Number(e.target.value);
          if (Number.isFinite(n) && n >= min && n <= max) {
            onChange(Math.round(n));
          }
        }}
        className="cv-focus w-full rounded-[8px] border border-[var(--border)] bg-[var(--canvas)] px-3 py-1.5 text-[13px] text-[var(--text)]"
      />
    </label>
  );
}
