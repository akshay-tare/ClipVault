/**
 * @file Unit tests for `SnippetsView` using the built-in browser mock IPC fallback.
 */
import { fireEvent, render, screen, waitFor } from '@testing-library/react';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { SnippetsView } from './SnippetsView';

describe('SnippetsView', () => {
  afterEach(() => {
    vi.restoreAllMocks();
  });

  it('renders the existing mock snippet and selects it into the editor', async () => {
    render(<SnippetsView onToast={vi.fn()} />);

    expect(screen.getByRole('heading', { name: 'Snippets' })).toBeInTheDocument();
    const snippetBtn = await screen.findByRole('button', { name: /Project kickoff email/i });
    expect(snippetBtn).toBeInTheDocument();
    expect(screen.getByText('email')).toBeInTheDocument();
    expect(screen.getByText('template')).toBeInTheDocument();

    fireEvent.click(snippetBtn);
    expect(screen.getByRole('heading', { name: 'Edit snippet' })).toBeInTheDocument();
    expect(screen.getByLabelText('Title')).toHaveValue('Project kickoff email');
    expect(screen.getByLabelText('Tags (comma-separated)')).toHaveValue('email, template');
    expect(screen.getByRole('button', { name: 'Pinned' })).toBeInTheDocument();
  });

  it('detects template variables and copies rendered output to the clipboard', async () => {
    const writeText = vi.fn().mockResolvedValue(undefined);
    Object.defineProperty(navigator, 'clipboard', {
      value: { writeText },
      configurable: true,
    });
    const onToast = vi.fn();

    render(<SnippetsView onToast={onToast} />);
    fireEvent.click(await screen.findByRole('button', { name: /Project kickoff email/i }));

    expect(screen.getByText('Template variables')).toBeInTheDocument();
    fireEvent.change(screen.getByLabelText('{{name}}'), { target: { value: 'Ada' } });
    fireEvent.change(screen.getByLabelText('{{project}}'), { target: { value: 'ClipVault' } });

    fireEvent.click(screen.getByRole('button', { name: 'Copy rendered snippet' }));

    await waitFor(() => {
      expect(writeText).toHaveBeenCalledWith(
        'Hi Ada,\n\nSharing a quick summary for our ClipVault kickoff.\n\nBest,\n[Your Name]',
      );
    });
    expect(onToast).toHaveBeenCalledWith('success', 'Rendered snippet copied to clipboard.');
  });

  it('creates a new snippet with live variable detection and validates required title', async () => {
    const onToast = vi.fn();
    render(<SnippetsView onToast={onToast} />);

    await screen.findByRole('button', { name: /Project kickoff email/i });
    fireEvent.click(screen.getByRole('button', { name: 'New' }));
    expect(screen.getByRole('heading', { name: 'New snippet' })).toBeInTheDocument();

    fireEvent.click(screen.getByRole('button', { name: 'Save' }));
    expect(onToast).toHaveBeenCalledWith('error', 'Snippet title is required.');

    fireEvent.change(screen.getByLabelText('Title'), { target: { value: 'Deploy command' } });
    fireEvent.change(screen.getByLabelText('Tags (comma-separated)'), {
      target: { value: 'cli, deploy' },
    });
    fireEvent.change(screen.getByLabelText('Template body'), {
      target: { value: 'deploy --env {{env}}' },
    });

    expect(screen.getByLabelText('{{env}}')).toBeInTheDocument();
    fireEvent.click(screen.getByRole('button', { name: 'Save' }));

    await waitFor(() => {
      expect(onToast).toHaveBeenCalledWith('success', 'Snippet saved locally.');
    });
    expect(screen.getByRole('heading', { name: 'Edit snippet' })).toBeInTheDocument();
  });
});
