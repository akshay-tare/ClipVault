/**
 * @file Unit tests for the accessible `Toggle` switch component.
 */
import { fireEvent, render, screen } from '@testing-library/react';
import { describe, expect, it, vi } from 'vitest';
import { Toggle } from './Toggle';

describe('Toggle', () => {
  it('renders an unchecked switch button with its accessible label', () => {
    render(<Toggle checked={false} onChange={vi.fn()} label="Enable monitoring" />);

    const toggle = screen.getByRole('switch', { name: 'Enable monitoring' });
    expect(toggle).toHaveAttribute('type', 'button');
    expect(toggle).toHaveAttribute('aria-checked', 'false');
    expect(toggle).not.toBeDisabled();
  });

  it('renders aria-checked="true" when checked', () => {
    render(<Toggle checked={true} onChange={vi.fn()} label="Enable monitoring" />);

    expect(screen.getByRole('switch', { name: 'Enable monitoring' })).toHaveAttribute(
      'aria-checked',
      'true',
    );
  });

  it('calls onChange with true when clicked while unchecked', () => {
    const onChange = vi.fn();
    render(<Toggle checked={false} onChange={onChange} label="Pause capture" />);

    fireEvent.click(screen.getByRole('switch', { name: 'Pause capture' }));
    expect(onChange).toHaveBeenCalledTimes(1);
    expect(onChange).toHaveBeenCalledWith(true);
  });

  it('calls onChange with false when clicked while checked', () => {
    const onChange = vi.fn();
    render(<Toggle checked={true} onChange={onChange} label="Pause capture" />);

    fireEvent.click(screen.getByRole('switch', { name: 'Pause capture' }));
    expect(onChange).toHaveBeenCalledTimes(1);
    expect(onChange).toHaveBeenCalledWith(false);
  });

  it('disables interaction and does not call onChange when disabled', () => {
    const onChange = vi.fn();
    render(<Toggle checked={false} onChange={onChange} label="Locked setting" disabled />);

    const toggle = screen.getByRole('switch', { name: 'Locked setting' });
    expect(toggle).toBeDisabled();

    fireEvent.click(toggle);
    expect(onChange).not.toHaveBeenCalled();
  });
});
