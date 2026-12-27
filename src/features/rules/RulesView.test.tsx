/**
 * @file Unit tests for `RulesView` using the built-in browser mock IPC fallback.
 */
import { fireEvent, render, screen, waitFor } from '@testing-library/react';
import { describe, expect, it, vi } from 'vitest';
import { RulesView } from './RulesView';

describe('RulesView', () => {
  it('renders the existing mock rule and its badges', async () => {
    render(<RulesView onToast={vi.fn()} />);

    expect(await screen.findByText('Clean tracking params from links')).toBeInTheDocument();
    expect(screen.getByRole('heading', { name: 'Automation Rules' })).toBeInTheDocument();
    expect(screen.getByText('#10')).toBeInTheDocument();
    expect(screen.getByText('type: url')).toBeInTheDocument();
    expect(screen.getByText('contains: utm_')).toBeInTheDocument();
    expect(screen.getByText('tag: #clean-link')).toBeInTheDocument();
    expect(screen.getByText('transform: url_clean')).toBeInTheDocument();
  });

  it('applies a quick preset to pre-fill the rule editor and cancels cleanly', async () => {
    render(<RulesView onToast={vi.fn()} />);

    await screen.findByText('Clean tracking params from links');
    fireEvent.click(screen.getByRole('button', { name: '+ Auto-pin terminal commands' }));

    expect(screen.getByRole('heading', { name: 'Create automation rule' })).toBeInTheDocument();
    expect(screen.getByLabelText('Rule name')).toHaveValue('Auto-pin terminal commands');
    expect(screen.getByLabelText('Match source app (contains)')).toHaveValue('Terminal');
    expect(screen.getByLabelText('Auto-add tag')).toHaveValue('cli');
    expect(screen.getByLabelText('Auto-pin')).toBeChecked();

    fireEvent.click(screen.getByRole('button', { name: 'Cancel' }));
    expect(screen.queryByRole('heading', { name: 'Create automation rule' })).not.toBeInTheDocument();
    expect(screen.getByRole('button', { name: '+ Auto-pin terminal commands' })).toBeInTheDocument();
  });

  it('creates a new rule via the editor form', async () => {
    const onToast = vi.fn();
    render(<RulesView onToast={onToast} />);

    await screen.findByText('Clean tracking params from links');
    fireEvent.click(screen.getByRole('button', { name: 'New rule' }));

    fireEvent.change(screen.getByLabelText('Rule name'), {
      target: { value: 'Pin VS Code snippets' },
    });
    fireEvent.change(screen.getByLabelText('Match source app (contains)'), {
      target: { value: 'Visual Studio Code' },
    });
    fireEvent.click(screen.getByLabelText('Auto-pin'));
    fireEvent.change(screen.getByLabelText('Auto-add tag'), {
      target: { value: 'vscode' },
    });

    fireEvent.click(screen.getByRole('button', { name: 'Save rule' }));

    expect(await screen.findByText('Pin VS Code snippets')).toBeInTheDocument();
    expect(screen.getByText('app contains: Visual Studio Code')).toBeInTheDocument();
    expect(screen.getByText('tag: #vscode')).toBeInTheDocument();
    expect(onToast).toHaveBeenCalledWith('success', 'Automation rule saved.');
  });

  it('toggles an automation rule enabled state', async () => {
    render(<RulesView onToast={vi.fn()} />);

    await screen.findByText('Pin VS Code snippets');
    const toggle = screen.getByRole('switch', { name: 'Toggle rule Pin VS Code snippets' });
    expect(toggle).toHaveAttribute('aria-checked', 'true');

    fireEvent.click(toggle);
    await waitFor(() => expect(toggle).toHaveAttribute('aria-checked', 'false'));
  });

  it('deletes an automation rule while keeping existing rules intact', async () => {
    const onToast = vi.fn();
    render(<RulesView onToast={onToast} />);

    await screen.findByText('Pin VS Code snippets');
    fireEvent.click(screen.getByRole('button', { name: 'Delete rule Pin VS Code snippets' }));

    await waitFor(() => {
      expect(screen.queryByText('Pin VS Code snippets')).not.toBeInTheDocument();
    });
    expect(onToast).toHaveBeenCalledWith('info', 'Automation rule deleted.');
    expect(screen.getByText('Clean tracking params from links')).toBeInTheDocument();
  });
});
