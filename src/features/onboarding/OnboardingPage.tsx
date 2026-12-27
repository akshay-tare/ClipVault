/**
 * @file First-run consent and privacy overview screen shown before clipboard monitoring starts.
 */
import { ShieldCheck, Lock, Keyboard, Check } from 'lucide-react';
import { Button } from '@/shared/ui/Button';

/** Props for the `OnboardingPage` component. */
interface OnboardingPageProps {
  onEnable: () => void;
  onNotNow: () => void;
}

/**
 * Explains ClipVault's local-only storage, encryption, and tray behavior, letting the user
 * opt in to background clipboard capture or defer for now.
 */
export function OnboardingPage({ onEnable, onNotNow }: OnboardingPageProps) {
  return (
    <div className="flex h-full w-full items-center justify-center bg-[var(--canvas)] p-6">
      <div className="w-full max-w-lg rounded-[14px] border border-[var(--border)] bg-[var(--surface)] p-7 shadow-[var(--shadow)]">
        <div className="mb-5 flex items-center gap-3">
          <img
            src="/brand/clipvault-icon.svg"
            alt="ClipVault"
            className="h-10 w-10"
          />
          <div>
            <h1 className="text-[22px] font-semibold leading-tight text-[var(--text)]">
              Welcome to ClipVault
            </h1>
            <p className="text-[13px] text-[var(--muted)]">
              Copy anything. Find everything. Paste instantly.
            </p>
          </div>
        </div>

        <p className="mb-5 text-[13px] leading-relaxed text-[var(--text)]">
          ClipVault saves your clipboard history locally on this device so you can search, pin, and
          reuse items anytime without an account or internet connection.
        </p>

        <div className="mb-6 space-y-3 rounded-[10px] border border-[var(--border)] bg-[var(--raised)] p-4">
          <div className="flex items-start gap-3">
            <ShieldCheck className="mt-0.5 h-4 w-4 shrink-0 text-[var(--success)]" />
            <div>
              <div className="font-medium text-[var(--text)]">100% local storage</div>
              <div className="text-[12px] text-[var(--muted)]">
                No cloud sync, no accounts, no analytics, and no network calls.
              </div>
            </div>
          </div>
          <div className="flex items-start gap-3">
            <Lock className="mt-0.5 h-4 w-4 shrink-0 text-[var(--primary)]" />
            <div>
              <div className="font-medium text-[var(--text)]">Privacy controls built in</div>
              <div className="text-[12px] text-[var(--muted)]">
                Pause monitoring, enable Private mode, exclude apps, and skip likely credentials at
                any time. Local history is encrypted at rest with SQLCipher and Windows user-scoped
                DPAPI, and attachments use AES-256-GCM envelopes.
              </div>
            </div>
          </div>
          <div className="flex items-start gap-3">
            <Keyboard className="mt-0.5 h-4 w-4 shrink-0 text-[var(--primary)]" />
            <div>
              <div className="font-medium text-[var(--text)]">Runs quietly in your tray</div>
              <div className="text-[12px] text-[var(--muted)]">
                Closing the window hides it to the system tray so capture continues. Use Quit in the
                tray menu to exit completely.
              </div>
            </div>
          </div>
        </div>

        <div className="flex items-center justify-end gap-2.5">
          <Button variant="ghost" onClick={onNotNow}>
            Not now
          </Button>
          <Button variant="primary" onClick={onEnable}>
            <Check className="h-4 w-4" />
            Enable clipboard monitoring
          </Button>
        </div>
      </div>
    </div>
  );
}
