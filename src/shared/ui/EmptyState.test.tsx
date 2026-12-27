/**
 * @file Unit tests for the `EmptyState` placeholder component.
 */
import { fireEvent, render, screen } from '@testing-library/react';
import { describe, expect, it, vi } from 'vitest';
import { EmptyState } from './EmptyState';

describe('EmptyState', () => {
  it('renders the icon, heading title, and description text', () => {
    render(
      <EmptyState
        icon={<span data-testid="empty-icon">Icon</span>}
        title="No clipboard items"
        description="Copy something to see it appear here."
      />,
    );

    expect(screen.getByTestId('empty-icon')).toBeInTheDocument();
    expect(screen.getByRole('heading', { name: 'No clipboard items' })).toBeInTheDocument();
    expect(screen.getByText('Copy something to see it appear here.')).toBeInTheDocument();
  });

  it('does not render an action button when action is omitted', () => {
    render(
      <EmptyState
        icon={<span>Icon</span>}
        title="Nothing found"
        description="Try adjusting your filters."
      />,
    );

    expect(screen.queryByRole('button')).not.toBeInTheDocument();
  });

  it('renders the optional action and preserves its click handler', () => {
    const onReset = vi.fn();
    render(
      <EmptyState
        icon={<span>Icon</span>}
        title="No matches"
        description="Your current search returned no results."
        action={
          <button type="button" onClick={onReset}>
            Reset filters
          </button>
        }
      />,
    );

    const button = screen.getByRole('button', { name: 'Reset filters' });
    expect(button).toBeInTheDocument();

    fireEvent.click(button);
    expect(onReset).toHaveBeenCalledTimes(1);
  });
});
