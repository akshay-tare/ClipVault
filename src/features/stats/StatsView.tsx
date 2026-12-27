/**
 * @file Offline clipboard usage analytics dashboard computed strictly from the local database.
 */
import { useCallback, useEffect, useState } from 'react';
import {
  BarChart3,
  Copy,
  HardDrive,
  Pin,
  RefreshCw,
  ShieldAlert,
  ShieldCheck,
  Star,
} from 'lucide-react';
import type { UsageStats } from '@/entities/types';
import { formatKindLabel } from '@/entities/format';
import { ipc } from '@/shared/ipc/client';
import { formatBytes } from '@/shared/lib/formatBytes';

/** Props for the `StatsView` component. */
interface StatsViewProps {
  onToast: (kind: 'info' | 'success' | 'error', text: string) => void;
}

/**
 * Displays summary stat cards, a 14-day capture activity bar chart, content-type breakdown,
 * and top source applications, auto-refreshing on `history:changed` IPC events.
 */
export function StatsView({ onToast }: StatsViewProps) {
  const [stats, setStats] = useState<UsageStats | null>(null);
  const [loading, setLoading] = useState(true);

  const load = useCallback(async () => {
    setLoading(true);
    try {
      const next = await ipc.getUsageStats();
      setStats(next);
    } catch (e) {
      onToast('error', e instanceof Error ? e.message : 'Failed to load usage stats.');
    } finally {
      setLoading(false);
    }
  }, [onToast]);

  useEffect(() => {
    void load();
  }, [load]);

  // Recompute stats automatically whenever clipboard history changes in the backend.
  useEffect(() => {
    const sub = ipc.subscribe('history:changed', () => {
      void load();
    });
    return () => {
      void sub.then((fn) => fn());
    };
  }, [load]);

  const maxDaily = Math.max(1, ...(stats?.dailyActivity.map((d) => d.count) ?? [0]));
  const maxApp = Math.max(1, ...(stats?.topApps.map((a) => a.count) ?? [0]));
  const totalForPct = Math.max(1, stats?.totalItems ?? 0);

  return (
    <main className="flex min-w-0 flex-1 flex-col overflow-y-auto bg-[var(--canvas)] px-6 py-6">
      <div className="mx-auto w-full max-w-4xl space-y-6">
        <header className="flex flex-wrap items-center justify-between gap-3">
          <div>
            <div className="flex items-center gap-2">
              <BarChart3 className="h-5 w-5 text-[var(--primary)]" />
              <h1 className="text-[20px] font-semibold tracking-tight text-[var(--text)]">
                Local Usage Stats
              </h1>
            </div>
            <p className="mt-1 flex items-center gap-1.5 text-[12.5px] text-[var(--muted)]">
              <ShieldCheck className="h-3.5 w-3.5 text-[var(--success)]" />
              Computed 100% offline from your encrypted local database. Nothing leaves this device.
            </p>
          </div>
          <button
            type="button"
            onClick={() => void load()}
            disabled={loading}
            className="cv-focus inline-flex items-center gap-1.5 rounded-[8px] border border-[var(--border)] bg-[var(--surface)] px-3 py-1.5 text-[12.5px] font-medium text-[var(--text)] transition-colors hover:bg-[var(--raised)] disabled:opacity-60"
          >
            <RefreshCw className={`h-3.5 w-3.5 ${loading ? 'animate-spin' : ''}`} />
            Refresh
          </button>
        </header>

        {!stats ? (
          <div className="rounded-[12px] border border-[var(--border)] bg-[var(--surface)] p-8 text-center text-[13px] text-[var(--muted)]">
            {loading ? 'Loading local stats…' : 'No stats available yet.'}
          </div>
        ) : (
          <>
            {/* Summary Cards */}
            <section className="grid grid-cols-2 gap-3 lg:grid-cols-4">
              <StatCard
                icon={Copy}
                label="Total Items"
                value={stats.totalItems.toLocaleString()}
                hint={`${stats.totalCopies.toLocaleString()} copies · ${stats.totalUses.toLocaleString()} pastes`}
              />
              <StatCard
                icon={Pin}
                label="Pinned"
                value={stats.pinnedItems.toLocaleString()}
                hint={`${stats.favoriteItems.toLocaleString()} favorites`}
              />
              <StatCard
                icon={ShieldAlert}
                label="Sensitive Flagged"
                value={stats.sensitiveItems.toLocaleString()}
                hint="Protected in previews"
              />
              <StatCard
                icon={HardDrive}
                label="Vault Storage"
                value={formatBytes(stats.storageBytes)}
                hint="Encrypted DB + attachments"
              />
            </section>

            {/* Activity Snapshot + 14-day Bar Chart */}
            <section className="rounded-[12px] border border-[var(--border)] bg-[var(--surface)] p-5">
              <div className="flex flex-wrap items-center justify-between gap-3">
                <div>
                  <h2 className="text-[14px] font-semibold text-[var(--text)]">Capture Activity</h2>
                  <p className="text-[12px] text-[var(--muted)]">Items captured over the last 14 days</p>
                </div>
                <div className="flex items-center gap-4 text-[12px]">
                  <span className="text-[var(--muted)]">
                    Today{' '}
                    <strong className="font-semibold text-[var(--text)]">
                      {stats.capturedToday.toLocaleString()}
                    </strong>
                  </span>
                  <span className="text-[var(--muted)]">
                    7d{' '}
                    <strong className="font-semibold text-[var(--text)]">
                      {stats.capturedLast7Days.toLocaleString()}
                    </strong>
                  </span>
                  <span className="text-[var(--muted)]">
                    30d{' '}
                    <strong className="font-semibold text-[var(--text)]">
                      {stats.capturedLast30Days.toLocaleString()}
                    </strong>
                  </span>
                </div>
              </div>

              <div className="mt-5 flex h-36 items-end gap-2">
                {stats.dailyActivity.map((day) => {
                  const pct = day.count === 0 ? 4 : Math.max(10, Math.round((day.count / maxDaily) * 100));
                  return (
                    <div
                      key={day.dayOffset}
                      className="flex flex-1 flex-col items-center gap-1.5"
                      title={`${day.dayLabel}: ${day.count} item${day.count === 1 ? '' : 's'}`}
                    >
                      <span className="text-[10.5px] font-medium text-[var(--muted)]">
                        {day.count > 0 ? day.count : ''}
                      </span>
                      <div className="flex h-24 w-full items-end">
                        <div
                          className={`w-full rounded-t-[5px] transition-all ${
                            day.count > 0
                              ? 'bg-gradient-to-t from-[var(--primary)]/70 to-[var(--primary)]'
                              : 'bg-[var(--raised)]'
                          }`}
                          style={{ height: `${pct}%` }}
                        />
                      </div>
                      <span className="text-[10px] text-[var(--muted)]">
                        {day.dayOffset === 0 || day.dayOffset === -6 || day.dayOffset === -13
                          ? day.dayLabel
                          : ''}
                      </span>
                    </div>
                  );
                })}
              </div>
            </section>

            {/* Type Breakdown & Top Source Apps */}
            <section className="grid gap-4 md:grid-cols-2">
              <div className="rounded-[12px] border border-[var(--border)] bg-[var(--surface)] p-5">
                <div className="mb-4 flex items-center justify-between">
                  <h2 className="text-[14px] font-semibold text-[var(--text)]">Type Breakdown</h2>
                  <Star className="h-4 w-4 text-[var(--muted)]" />
                </div>
                {stats.byType.length === 0 ? (
                  <p className="text-[12.5px] text-[var(--muted)]">No captured items yet.</p>
                ) : (
                  <div className="space-y-3">
                    {stats.byType.map((entry) => {
                      const pct = Math.round((entry.count / totalForPct) * 100);
                      return (
                        <div key={entry.formatKind} className="space-y-1">
                          <div className="flex items-center justify-between text-[12.5px]">
                            <span className="font-medium text-[var(--text)]">
                              {formatKindLabel(entry.formatKind)}
                            </span>
                            <span className="text-[var(--muted)]">
                              {entry.count.toLocaleString()} ({pct}%)
                            </span>
                          </div>
                          <div className="h-2 w-full overflow-hidden rounded-full bg-[var(--raised)]">
                            <div
                              className="h-full rounded-full bg-[var(--primary)]"
                              style={{ width: `${Math.max(4, pct)}%` }}
                            />
                          </div>
                        </div>
                      );
                    })}
                  </div>
                )}
              </div>

              <div className="rounded-[12px] border border-[var(--border)] bg-[var(--surface)] p-5">
                <h2 className="mb-4 text-[14px] font-semibold text-[var(--text)]">Top Source Apps</h2>
                {stats.topApps.length === 0 ? (
                  <p className="text-[12.5px] text-[var(--muted)]">No source app data yet.</p>
                ) : (
                  <div className="space-y-3">
                    {stats.topApps.map((app) => {
                      const widthPct = Math.max(6, Math.round((app.count / maxApp) * 100));
                      return (
                        <div key={app.appName} className="space-y-1">
                          <div className="flex items-center justify-between gap-2 text-[12.5px]">
                            <span className="truncate font-medium text-[var(--text)]">
                              {app.appName}
                            </span>
                            <span className="shrink-0 text-[var(--muted)]">
                              {app.count.toLocaleString()}
                            </span>
                          </div>
                          <div className="h-2 w-full overflow-hidden rounded-full bg-[var(--raised)]">
                            <div
                              className="h-full rounded-full bg-[var(--primary)]/85"
                              style={{ width: `${widthPct}%` }}
                            />
                          </div>
                        </div>
                      );
                    })}
                  </div>
                )}
              </div>
            </section>
          </>
        )}
      </div>
    </main>
  );
}

/** Summary KPI card displaying an icon, label, primary metric value, and helper caption. */
function StatCard({
  icon: Icon,
  label,
  value,
  hint,
}: {
  icon: typeof Copy;
  label: string;
  value: string;
  hint: string;
}) {
  return (
    <div className="rounded-[12px] border border-[var(--border)] bg-[var(--surface)] p-4">
      <div className="flex items-center justify-between text-[var(--muted)]">
        <span className="text-[11.5px] font-medium">{label}</span>
        <Icon className="h-4 w-4 text-[var(--primary)]" />
      </div>
      <div className="mt-2 text-[24px] font-bold tracking-tight text-[var(--text)]">{value}</div>
      <div className="mt-0.5 text-[11px] text-[var(--muted)]">{hint}</div>
    </div>
  );
}
