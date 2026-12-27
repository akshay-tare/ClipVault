/**
 * @file Unit tests for `StatsView` using the built-in browser mock IPC fallback.
 */
import { fireEvent, render, screen, waitFor } from '@testing-library/react';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { ipc } from '@/shared/ipc/client';
import { StatsView } from './StatsView';

describe('StatsView', () => {
  afterEach(() => {
    vi.restoreAllMocks();
  });

  it('renders summary cards from mock usage stats', async () => {
    const onToast = vi.fn();
    render(<StatsView onToast={onToast} />);

    expect(await screen.findByText('Total Items')).toBeInTheDocument();
    expect(screen.getByRole('heading', { name: 'Local Usage Stats' })).toBeInTheDocument();
    expect(screen.getByText('Pinned')).toBeInTheDocument();
    expect(screen.getByText('Sensitive Flagged')).toBeInTheDocument();
    expect(screen.getByText('Vault Storage')).toBeInTheDocument();

    // Built-in browser mock dataset has 4 active items (2 pinned, 2 favorites, 0 sensitive, 42_000 bytes).
    expect(screen.getAllByText('4').length).toBeGreaterThanOrEqual(1);
    expect(screen.getByText('8 copies · 9 pastes')).toBeInTheDocument();
    expect(screen.getByText('2 favorites')).toBeInTheDocument();
    expect(screen.getByText('41.0 KB')).toBeInTheDocument();
    expect(onToast).not.toHaveBeenCalled();
  });

  it('renders capture activity chart with 14-day bars and snapshot counts', async () => {
    render(<StatsView onToast={vi.fn()} />);

    expect(await screen.findByRole('heading', { name: 'Capture Activity' })).toBeInTheDocument();
    expect(screen.getByText('Items captured over the last 14 days')).toBeInTheDocument();
    expect(screen.getAllByText('Today').length).toBeGreaterThanOrEqual(2);
    expect(screen.getByText('7d')).toBeInTheDocument();
    expect(screen.getByText('30d')).toBeInTheDocument();

    const dayBars = screen.getAllByTitle(/: \d+ items?$/);
    expect(dayBars).toHaveLength(14);
  });

  it('renders type breakdown and top source apps sections', async () => {
    render(<StatsView onToast={vi.fn()} />);

    expect(await screen.findByRole('heading', { name: 'Type Breakdown' })).toBeInTheDocument();
    expect(screen.getByText('Code')).toBeInTheDocument();
    expect(screen.getByText('Link')).toBeInTheDocument();
    expect(screen.getByText('Text')).toBeInTheDocument();

    expect(screen.getByRole('heading', { name: 'Top Source Apps' })).toBeInTheDocument();
    expect(screen.getByText('Visual Studio Code')).toBeInTheDocument();
    expect(screen.getByText('Microsoft Edge')).toBeInTheDocument();
    expect(screen.getByText('OneNote')).toBeInTheDocument();
    expect(screen.getByText('Windows Terminal')).toBeInTheDocument();
  });

  it('reloads usage stats when the Refresh button is clicked', async () => {
    const spy = vi.spyOn(ipc, 'getUsageStats');
    render(<StatsView onToast={vi.fn()} />);

    await screen.findByText('Total Items');
    expect(spy).toHaveBeenCalledTimes(1);

    const refreshBtn = screen.getByRole('button', { name: 'Refresh' });
    await waitFor(() => expect(refreshBtn).not.toBeDisabled());
    fireEvent.click(refreshBtn);

    await waitFor(() => expect(spy).toHaveBeenCalledTimes(2));
    expect(screen.getByText('41.0 KB')).toBeInTheDocument();
  });
});
