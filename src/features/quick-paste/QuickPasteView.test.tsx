/**
 * @file Unit tests for `QuickPasteView` using the built-in browser mock IPC fallback.
 */
import { fireEvent, render, screen, waitFor } from '@testing-library/react';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { ipc } from '@/shared/ipc/client';
import { QuickPasteView } from './QuickPasteView';

describe('QuickPasteView', () => {
  afterEach(() => {
    vi.restoreAllMocks();
  });

  it('renders mock clipboard items, preview pane, and monitoring status', async () => {
    render(<QuickPasteView />);

    expect(await screen.findByText('const client = await connect();')).toBeInTheDocument();
    expect(screen.getByText('https://docs.example.com/setup')).toBeInTheDocument();
    expect(screen.getByText('Meeting notes — design sprint')).toBeInTheDocument();
    expect(screen.getAllByText('cargo test --all-targets').length).toBeGreaterThanOrEqual(1);

    expect(await screen.findByRole('button', { name: 'Paste this item' })).toBeInTheDocument();
    expect(screen.getByText('Monitoring')).toBeInTheDocument();
  });

  it('filters items via search input and shows regex errors when regex mode is enabled', async () => {
    render(<QuickPasteView />);

    await screen.findByText('const client = await connect();');
    const searchInput = screen.getByPlaceholderText('Search clipboard…');

    fireEvent.change(searchInput, { target: { value: 'cargo test' } });
    await waitFor(() => {
      expect(screen.queryByText('Meeting notes — design sprint')).not.toBeInTheDocument();
    });
    expect(screen.getAllByText('cargo test --all-targets').length).toBeGreaterThanOrEqual(1);

    fireEvent.click(screen.getByRole('button', { name: 'Toggle regular expression search' }));
    expect(screen.getByPlaceholderText('Filter with regular expression…')).toBeInTheDocument();

    fireEvent.change(searchInput, { target: { value: '(unclosed' } });
    expect(await screen.findByText(/Invalid regular expression/i)).toBeInTheDocument();
  });

  it('handles keyboard navigation, Enter to paste, and Escape to clear query then close', async () => {
    const pasteSpy = vi.spyOn(ipc, 'pasteItem');
    const hideSpy = vi.spyOn(ipc, 'hideQuickPaste').mockResolvedValue();

    render(<QuickPasteView />);
    await screen.findByText('const client = await connect();');

    // Move selection down from first item (demo-1) to second item (demo-2) and press Enter.
    fireEvent.keyDown(window, { key: 'ArrowDown' });
    fireEvent.keyDown(window, { key: 'Enter' });

    await waitFor(() => {
      expect(pasteSpy).toHaveBeenCalledWith('demo-2', 'normal');
    });
    expect(
      await screen.findByText('Preview mode: item copied to clipboard for manual paste.'),
    ).toBeInTheDocument();

    // First Escape clears a non-empty query instead of hiding.
    const searchInput = screen.getByPlaceholderText('Search clipboard…');
    fireEvent.change(searchInput, { target: { value: 'notes' } });
    fireEvent.keyDown(window, { key: 'Escape' });
    expect(searchInput).toHaveValue('');
    expect(hideSpy).not.toHaveBeenCalled();

    // Second Escape with empty query calls hideQuickPaste.
    fireEvent.keyDown(window, { key: 'Escape' });
    expect(hideSpy).toHaveBeenCalledTimes(1);
  });

  it('calls window callbacks when header close or expand buttons are clicked', async () => {
    const hideSpy = vi.spyOn(ipc, 'hideQuickPaste').mockResolvedValue();
    const openMainSpy = vi.spyOn(ipc, 'openMainWindow').mockResolvedValue();

    render(<QuickPasteView />);
    await screen.findByText('const client = await connect();');

    fireEvent.click(screen.getByRole('button', { name: 'Open full ClipVault window' }));
    expect(openMainSpy).toHaveBeenCalledTimes(1);
    expect(hideSpy).toHaveBeenCalledTimes(1);

    fireEvent.click(screen.getByRole('button', { name: 'Close Quick Paste' }));
    expect(hideSpy).toHaveBeenCalledTimes(2);
  });
});
