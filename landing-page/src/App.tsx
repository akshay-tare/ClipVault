import { useState } from 'react';
import {
  Search,
  Pin,
  Keyboard,
  ShieldCheck,
  Sliders,
  Layers,
  ChevronDown,
  Monitor,
  Apple,
  Terminal,
  Download,
  Lock,
  Coffee,
  EyeOff,
  Ban,
  HardDrive,
  Menu,
  X,
} from 'lucide-react';

const base = import.meta.env.BASE_URL;

const FEATURES = [
  {
    icon: Layers,
    title: 'Never lose a useful copy',
    body: 'Keep a searchable history of text, code, links, images, and file references with smart thumbnails.',
  },
  {
    icon: Search,
    title: 'Find it in seconds',
    body: 'Instant SQLite FTS5 search (0.86 ms p95 on 100k items) plus bounded Rust regex filters.',
  },
  {
    icon: Pin,
    title: 'Keep the important things',
    body: 'Pin snippets, organize collections and tags, and reuse templates with {{variable}} placeholders.',
  },
  {
    icon: Keyboard,
    title: 'Paste with a shortcut',
    body: 'Open Quick Paste with Ctrl+Shift+Space, navigate with arrows, and paste with Enter or Alt+1–9.',
  },
  {
    icon: Sliders,
    title: 'Built for your workflow',
    body: 'Non-destructive JSON, URL, and case transforms, date/source filters, bulk actions, and CSV export.',
  },
  {
    icon: Lock,
    title: 'Encrypted at rest',
    body: 'SQLCipher database, per-object AES-256-GCM attachments, DPAPI or Argon2id passphrase unlock, and age backups.',
  },
];

const FAQS = [
  {
    q: 'Does ClipVault work offline?',
    a: 'Yes. The installed desktop application runs completely offline with no account, cloud sync, or telemetry.',
  },
  {
    q: 'Does it send clipboard data to the cloud?',
    a: 'No. All clipboard history, previews, snippets, and FTS5 search indexes stay on your device encrypted at rest with SQLCipher.',
  },
  {
    q: 'Which operating systems are supported?',
    a: 'ClipVault v0.3.0 ships native installers for Windows x64 (.exe / .msi), macOS Universal (.dmg / .tar.gz, Beta), and Linux x86_64 (.AppImage / .deb / .rpm, Beta).',
  },
  {
    q: 'Does it support regular expressions?',
    a: 'Yes. Toggle regex mode (.*) directly in History or Quick Paste to run safe, bounded Rust regular expressions.',
  },
  {
    q: 'What about passwords and confidential information?',
    a: 'ClipVault respects OS confidential clipboard flags, supports per-app exclusions, offers Private mode and Vault Lock, and applies best-effort secret detection.',
  },
];

export function App() {
  const [openFaq, setOpenFaq] = useState<number | null>(0);
  const [mobileMenuOpen, setMobileMenuOpen] = useState(false);

  return (
    <div className="min-h-screen bg-[var(--canvas)] text-[var(--text)]">
      {/* Sticky Header */}
      <header className="sticky top-0 z-30 border-b border-[var(--border)]/70 bg-[var(--canvas)]/85 backdrop-blur-md">
        <div className="mx-auto flex max-w-[1200px] items-center justify-between px-6 py-3.5">
          <a href="#" className="flex items-center gap-2.5 font-bold tracking-tight text-[var(--text)]">
            <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64" className="h-7 w-7" fill="none">
              <rect x="18" y="14" width="32" height="40" rx="8" stroke="#6E56F8" strokeWidth="4.5" opacity="0.72" />
              <rect x="12" y="10" width="32" height="40" rx="8" fill="#161923" stroke="#8878FA" strokeWidth="4.5" />
              <rect x="20" y="6" width="16" height="9" rx="4.5" fill="#8878FA" />
              <circle cx="28" cy="27" r="4.5" fill="#8878FA" />
              <path d="M25.6 29.8h4.8l1.6 8.2H24l1.6-8.2Z" fill="#8878FA" />
            </svg>
            <span className="text-[17px]">ClipVault</span>
          </a>

          <nav className="hidden items-center gap-6 text-[14px] text-[var(--muted)] md:flex">
            <a href={`${import.meta.env.BASE_URL}features.html`} className="transition-colors hover:text-[var(--text)]">Features</a>
            <a href={`${import.meta.env.BASE_URL}security.html`} className="transition-colors hover:text-[var(--text)]">Security</a>
            <a href={`${import.meta.env.BASE_URL}comparison.html`} className="transition-colors hover:text-[var(--text)]">Compare</a>
            <a href={`${import.meta.env.BASE_URL}guide.html`} className="transition-colors hover:text-[var(--text)]">Guide</a>
            <a href="#downloads" className="transition-colors hover:text-[var(--text)]">Downloads</a>
            <a href="#faq" className="transition-colors hover:text-[var(--text)]">FAQ</a>
            <a
              href="https://buymeacoffee.com/akshaytare"
              target="_blank"
              rel="noopener noreferrer"
              className="inline-flex items-center gap-1.5 text-[var(--text)] transition-colors hover:text-[var(--primary)]"
            >
              <Coffee className="h-3.5 w-3.5" />
              Support
            </a>
          </nav>

          <div className="flex items-center gap-2.5">
            <a
              href="#downloads"
              className="inline-flex items-center gap-2 rounded-[9px] bg-[var(--primary)] px-4 py-2 text-[13.5px] font-medium text-white shadow-[0_0_24px_rgba(136,120,250,0.35)] transition-colors hover:bg-[var(--primary-hover)]"
            >
              <Download className="h-4 w-4" />
              <span className="hidden sm:inline">Download</span>
            </a>
            <button
              type="button"
              aria-label={mobileMenuOpen ? 'Close navigation menu' : 'Open navigation menu'}
              aria-expanded={mobileMenuOpen}
              onClick={() => setMobileMenuOpen((open) => !open)}
              className="inline-flex h-9 w-9 items-center justify-center rounded-[9px] border border-[var(--border)] bg-[var(--surface)] text-[var(--text)] transition-colors hover:border-[var(--primary)] md:hidden"
            >
              {mobileMenuOpen ? <X className="h-4 w-4" /> : <Menu className="h-4 w-4" />}
            </button>
          </div>
        </div>

        {/* Responsive MobileMenu drawer (< md) */}
        {mobileMenuOpen && (
          <nav
            aria-label="Mobile navigation"
            className="border-t border-[var(--border)]/70 bg-[var(--surface)] px-6 py-4 md:hidden"
          >
            <div className="flex flex-col gap-3 text-[14.5px] text-[var(--muted)]">
              <a href={`${base}features.html`} onClick={() => setMobileMenuOpen(false)} className="hover:text-[var(--text)]">Features</a>
              <a href={`${base}clipboard-history.html`} onClick={() => setMobileMenuOpen(false)} className="hover:text-[var(--text)]">Clipboard History</a>
              <a href={`${base}clipboard-sync.html`} onClick={() => setMobileMenuOpen(false)} className="hover:text-[var(--text)]">Clipboard Sync</a>
              <a href={`${base}security.html`} onClick={() => setMobileMenuOpen(false)} className="hover:text-[var(--text)]">Security</a>
              <a href={`${base}comparison.html`} onClick={() => setMobileMenuOpen(false)} className="hover:text-[var(--text)]">Compare</a>
              <a href={`${base}guide.html`} onClick={() => setMobileMenuOpen(false)} className="hover:text-[var(--text)]">Guide</a>
              <a href="#downloads" onClick={() => setMobileMenuOpen(false)} className="hover:text-[var(--text)]">Downloads</a>
              <a href="#faq" onClick={() => setMobileMenuOpen(false)} className="hover:text-[var(--text)]">FAQ</a>
              <a
                href="https://buymeacoffee.com/akshaytare"
                target="_blank"
                rel="noopener noreferrer"
                onClick={() => setMobileMenuOpen(false)}
                className="inline-flex items-center gap-1.5 pt-1 text-[var(--text)] hover:text-[var(--primary)]"
              >
                <Coffee className="h-4 w-4 text-[#fbbf24]" />
                Support on Buy Me a Coffee
              </a>
            </div>
          </nav>
        )}
      </header>

      {/* Hero Section */}
      <section className="bg-grid relative overflow-hidden px-6 pb-24 pt-16 md:pt-24">
        <div className="glow-violet pointer-events-none absolute right-[8%] top-[10%] h-[460px] w-[620px] rounded-full" />
        <div className="glow-violet pointer-events-none absolute left-[-10%] top-[40%] h-[340px] w-[420px] rounded-full opacity-40" />

        <div className="relative z-10 mx-auto grid max-w-[1200px] items-center gap-12 lg:grid-cols-[0.92fr_1.18fr]">
          <div>
            <div className="mb-5 inline-flex items-center gap-2 rounded-full border border-[var(--primary)]/35 bg-[var(--primary-soft)] px-3 py-1 text-[12px] font-medium text-[var(--primary)]">
              <span className="h-2 w-2 rounded-full bg-[var(--success)]" />
              v0.3.0 · Windows, macOS &amp; Linux
            </div>
            <h1 className="text-[42px] font-bold leading-[1.06] tracking-tight sm:text-[58px]">
              Copy anything.
              <br />
              <span className="bg-gradient-to-r from-[#f3f4f6] via-[#c4b5fd] to-[#8878fa] bg-clip-text text-transparent">
                Find everything.
              </span>
              <br />
              Paste instantly.
            </h1>
            <p className="mt-5 max-w-lg text-[16.5px] leading-relaxed text-[var(--muted)]">
              Search your copy history in under a millisecond, save frequently used snippets, and
              paste instantly with ClipVault — a 100% local, SQLCipher-encrypted clipboard manager.
            </p>
            <div className="mt-8 flex flex-wrap items-center gap-3.5">
              <a
                href="#downloads"
                className="inline-flex items-center gap-2 rounded-[10px] bg-[var(--primary)] px-6 py-3 text-[15px] font-medium text-white shadow-[0_10px_30px_rgba(136,120,250,0.4)] transition-colors hover:bg-[var(--primary-hover)]"
              >
                <Download className="h-4 w-4" />
                Download ClipVault
              </a>
              <a
                href="#quick-paste"
                className="inline-flex items-center gap-2 rounded-[10px] border border-[var(--border)] bg-[var(--surface)]/80 px-6 py-3 text-[15px] font-medium text-[var(--text)] backdrop-blur transition-colors hover:border-[var(--primary)]"
              >
                See how it works
              </a>
            </div>
            <p className="mt-5 flex items-center gap-2 text-[13px] text-[var(--muted)]">
              <ShieldCheck className="h-4 w-4 text-[var(--success)]" />
              Local SQLCipher vault · No account · No cloud sync
            </p>
          </div>

          {/* Hero App Screenshot */}
          <div className="relative">
            <div className="screenshot-frame overflow-hidden rounded-[14px] bg-[var(--surface)]">
              <img
                src={`${base}screenshots/history.png`}
                alt="ClipVault Midnight Violet clipboard history workspace preview"
                className="block w-full object-cover"
              />
            </div>
            <p className="mt-2.5 text-right text-[11.5px] text-[var(--muted)]">
              Design preview · Midnight Violet dark workspace
            </p>
          </div>
        </div>
      </section>

      {/* Feature Grid */}
      <section id="features" className="mx-auto max-w-[1200px] px-6 py-20">
        <div className="mb-12 text-center">
          <h2 className="text-[32px] font-bold tracking-tight sm:text-[38px]">
            Everything you copy, always within reach.
          </h2>
          <p className="mt-2 text-[16px] text-[var(--muted)]">
            Engineered to keep keyboard-heavy workflows fast, organized, and completely private.
          </p>
        </div>
        <div className="grid gap-5 md:grid-cols-2 lg:grid-cols-3">
          {FEATURES.map((f) => {
            const Icon = f.icon;
            return (
              <div
                key={f.title}
                className="group rounded-[14px] border border-[var(--border)] bg-gradient-to-b from-[var(--surface)] to-[var(--canvas)] p-6 transition-colors hover:border-[var(--primary)]/60"
              >
                <div className="mb-4 flex h-11 w-11 items-center justify-center rounded-[10px] border border-[var(--primary)]/25 bg-[var(--primary-soft)] text-[var(--primary)]">
                  <Icon className="h-5 w-5" />
                </div>
                <h3 className="text-[17px] font-semibold">{f.title}</h3>
                <p className="mt-2 text-[14px] leading-relaxed text-[var(--muted)]">{f.body}</p>
              </div>
            );
          })}
        </div>
      </section>

      {/* Quick Paste Showcase */}
      <section id="quick-paste" className="relative overflow-hidden px-6 py-20">
        <div className="glow-violet pointer-events-none absolute left-[25%] top-[20%] h-[360px] w-[520px] rounded-full opacity-60" />
        <div className="relative z-10 mx-auto grid max-w-[1200px] items-center gap-12 lg:grid-cols-[0.82fr_1.18fr]">
          <div>
            <h2 className="text-[32px] font-bold tracking-tight sm:text-[38px]">
              A shortcut away.
            </h2>
            <p className="mt-3 text-[15.5px] leading-relaxed text-[var(--muted)]">
              Access your clipboard history from anywhere with Quick Paste — a draggable,
              keyboard-first overlay that restores focus right back where you were typing.
            </p>
            <div className="mt-6 flex flex-wrap items-center gap-2">
              <span className="keycap">Ctrl</span>
              <span className="text-[var(--muted)]">+</span>
              <span className="keycap">Shift</span>
              <span className="text-[var(--muted)]">+</span>
              <span className="keycap">Space</span>
            </div>
            <p className="mt-3 text-[12.5px] text-[var(--muted)]">
              Conflict-free default — leaves <code className="text-[var(--text)]">Ctrl+Shift+V</code> free for paste without formatting.
            </p>
          </div>
          <div className="screenshot-frame overflow-hidden rounded-[14px] bg-[var(--surface)]">
            <img
              src={`${base}screenshots/quick-paste.png`}
              alt="ClipVault Quick Paste overlay floating above desktop app"
              loading="lazy"
              className="block w-full object-cover"
            />
          </div>
        </div>
      </section>

      {/* Privacy Section */}
      <section id="privacy" className="mx-auto max-w-[1200px] px-6 py-20">
        <div className="grid items-center gap-10 rounded-[18px] border border-[var(--border)] bg-gradient-to-br from-[var(--surface)] via-[var(--canvas)] to-[#161426] p-8 lg:grid-cols-[0.88fr_1.12fr] lg:p-12">
          <div>
            <div className="mb-4 inline-flex items-center gap-2 rounded-full border border-[var(--success)]/30 bg-[var(--success)]/10 px-3 py-1 text-[12px] font-medium text-[var(--success)]">
              <ShieldCheck className="h-4 w-4" />
              100% Local &amp; Encrypted
            </div>
            <h2 className="text-[32px] font-bold tracking-tight">Your clipboard. Your device.</h2>
            <p className="mt-3 text-[15px] leading-relaxed text-[var(--muted)]">
              All persisted history, FTS5 indexes, previews, and attachments are encrypted at rest
              on your device. No account, no cloud sync, and no tracking.
            </p>
            <ul className="mt-6 space-y-3.5 text-[14px]">
              <li className="flex items-start gap-3">
                <HardDrive className="mt-0.5 h-4 w-4 shrink-0 text-[var(--primary)]" />
                <span><strong className="text-[var(--text)]">SQLCipher &amp; AES-256-GCM:</strong> Encrypted DB pages, FTS5, WAL, and per-object attachment envelopes.</span>
              </li>
              <li className="flex items-start gap-3">
                <EyeOff className="mt-0.5 h-4 w-4 shrink-0 text-[var(--primary)]" />
                <span><strong className="text-[var(--text)]">Private mode &amp; Vault Lock:</strong> Pause saving or lock the vault behind Windows DPAPI or an Argon2id passphrase.</span>
              </li>
              <li className="flex items-start gap-3">
                <Ban className="mt-0.5 h-4 w-4 shrink-0 text-[var(--primary)]" />
                <span><strong className="text-[var(--text)]">Exclusions &amp; encrypted backups:</strong> Skip sensitive apps automatically and export portable <code>.cvbak.age</code> archives.</span>
              </li>
            </ul>
          </div>
          <div className="screenshot-frame overflow-hidden rounded-[14px] bg-[var(--surface)]">
            <img
              src={`${base}screenshots/privacy.png`}
              alt="ClipVault Privacy and Security settings preview"
              loading="lazy"
              className="block w-full object-cover"
            />
          </div>
        </div>
      </section>

      {/* Downloads */}
      <section id="downloads" className="mx-auto max-w-[1200px] px-6 py-20">
        <div className="mb-12 text-center">
          <h2 className="text-[32px] font-bold tracking-tight sm:text-[38px]">
            Your desktop. Your ClipVault.
          </h2>
          <p className="mt-2 text-[16px] text-[var(--muted)]">
            Latest release: <strong className="text-[var(--text)]">v0.3.0</strong> — Windows, macOS (Universal), and Linux.
          </p>
        </div>
        <div className="grid gap-5 md:grid-cols-3">
          <div className="flex flex-col rounded-[14px] border border-[var(--primary)]/60 bg-gradient-to-b from-[var(--surface)] to-[var(--canvas)] p-6 shadow-[0_0_40px_rgba(136,120,250,0.12)]">
            <Monitor className="mb-4 h-8 w-8 text-[var(--primary)]" />
            <h3 className="text-[20px] font-semibold">Windows</h3>
            <p className="mt-1 text-[13.5px] text-[var(--muted)]">x64 · v0.3.0 · <code>.exe</code> &amp; <code>.msi</code></p>
            <div className="mt-6 flex flex-wrap gap-2">
              <a
                href="https://github.com/akshay-tare/ClipVault/releases/download/v0.3.0/ClipVault_0.3.0_x64-setup.exe"
                target="_blank"
                rel="noopener noreferrer"
                className="inline-flex items-center gap-2 rounded-[8px] bg-[var(--primary)] px-4 py-2 text-[13px] font-medium text-white hover:bg-[var(--primary-hover)]"
              >
                <Download className="h-4 w-4" />
                Setup (.exe)
              </a>
              <a
                href="https://github.com/akshay-tare/ClipVault/releases/download/v0.3.0/ClipVault_0.3.0_x64_en-US.msi"
                target="_blank"
                rel="noopener noreferrer"
                className="inline-flex items-center gap-2 rounded-[8px] border border-[var(--border)] bg-[var(--raised)] px-3.5 py-2 text-[13px] font-medium text-[var(--text)] hover:border-[var(--primary)]"
              >
                .msi
              </a>
            </div>
          </div>

          <div className="flex flex-col rounded-[14px] border border-[var(--border)] bg-gradient-to-b from-[var(--surface)] to-[var(--canvas)] p-6">
            <Apple className="mb-4 h-8 w-8 text-[var(--primary)]" />
            <h3 className="text-[20px] font-semibold">macOS</h3>
            <p className="mt-1 text-[13.5px] text-[var(--muted)]">Universal (Apple silicon &amp; Intel) · Beta · <code>.dmg</code></p>
            <div className="mt-6">
              <a
                href="https://github.com/akshay-tare/ClipVault/releases/download/v0.3.0/ClipVault_0.3.0_universal.dmg"
                target="_blank"
                rel="noopener noreferrer"
                className="inline-flex items-center gap-2 rounded-[8px] border border-[var(--border)] bg-[var(--raised)] px-4 py-2 text-[13px] font-medium text-[var(--text)] hover:border-[var(--primary)]"
              >
                <Download className="h-4 w-4" />
                Download Beta (.dmg)
              </a>
            </div>
          </div>

          <div className="flex flex-col rounded-[14px] border border-[var(--border)] bg-gradient-to-b from-[var(--surface)] to-[var(--canvas)] p-6">
            <Terminal className="mb-4 h-8 w-8 text-[var(--primary)]" />
            <h3 className="text-[20px] font-semibold">Linux</h3>
            <p className="mt-1 text-[13.5px] text-[var(--muted)]">x86_64 · Beta · <code>.AppImage</code>, <code>.deb</code>, <code>.rpm</code></p>
            <div className="mt-6">
              <a
                href="https://github.com/akshay-tare/ClipVault/releases/download/v0.3.0/ClipVault_0.3.0_amd64.AppImage"
                target="_blank"
                rel="noopener noreferrer"
                className="inline-flex items-center gap-2 rounded-[8px] border border-[var(--border)] bg-[var(--raised)] px-4 py-2 text-[13px] font-medium text-[var(--text)] hover:border-[var(--primary)]"
              >
                <Download className="h-4 w-4" />
                Download Beta (.AppImage)
              </a>
            </div>
          </div>
        </div>
      </section>

      {/* FAQ */}
      <section id="faq" className="mx-auto max-w-[800px] px-6 py-16">
        <h2 className="mb-8 text-center text-[32px] font-bold tracking-tight">FAQ</h2>
        <div className="space-y-3">
          {FAQS.map((item, idx) => {
            const open = openFaq === idx;
            return (
              <div
                key={item.q}
                className="overflow-hidden rounded-[11px] border border-[var(--border)] bg-[var(--surface)]"
              >
                <button
                  type="button"
                  onClick={() => setOpenFaq(open ? null : idx)}
                  className="flex w-full items-center justify-between px-5 py-4 text-left text-[15px] font-medium"
                >
                  <span>{item.q}</span>
                  <ChevronDown
                    className={`h-4 w-4 text-[var(--muted)] transition-transform ${open ? 'rotate-180' : ''}`}
                  />
                </button>
                {open && (
                  <div className="border-t border-[var(--border)] px-5 py-4 text-[14px] leading-relaxed text-[var(--muted)]">
                    {item.a}
                  </div>
                )}
              </div>
            );
          })}
        </div>
      </section>

      {/* Final CTA Banner */}
      <section className="mx-auto max-w-[1200px] px-6 pb-20 pt-6">
        <div className="cta-banner rounded-[18px] px-6 py-14 text-center">
          <h2 className="text-[30px] font-bold tracking-tight sm:text-[36px]">
            Make your clipboard work for you.
          </h2>
          <p className="mx-auto mt-2 max-w-xl text-[15.5px] text-[var(--muted)]">
            Keep useful copies close, find them in under a millisecond, and get back to what you
            were doing.
          </p>
          <div className="mt-7 flex flex-wrap items-center justify-center gap-3">
            <a
              href="https://github.com/akshay-tare/ClipVault/releases/tag/v0.3.0"
              target="_blank"
              rel="noopener noreferrer"
              className="inline-flex items-center gap-2 rounded-[10px] bg-[var(--primary)] px-6 py-3 text-[15px] font-medium text-white shadow-[0_10px_30px_rgba(136,120,250,0.4)] hover:bg-[var(--primary-hover)]"
            >
              <Download className="h-4 w-4" />
              Download ClipVault v0.3.0
            </a>
            <a
              href="https://buymeacoffee.com/akshaytare"
              target="_blank"
              rel="noopener noreferrer"
              className="inline-flex items-center gap-2 rounded-[10px] border border-[var(--border)] bg-[var(--surface)]/80 px-5 py-3 text-[14.5px] font-medium text-[var(--text)] hover:border-[var(--primary)]"
            >
              <Coffee className="h-4 w-4 text-[#fbbf24]" />
              Buy Me a Coffee
            </a>
          </div>
        </div>
      </section>

      {/* Footer */}
      <footer className="border-t border-[var(--border)] px-6 py-8">
        <div className="mx-auto flex max-w-[1200px] flex-wrap items-center justify-between gap-4 text-[13px] text-[var(--muted)]">
          <span>ClipVault v0.3.0 — Local-first encrypted clipboard manager</span>
          <div className="flex flex-wrap gap-6">
            <a href={`${import.meta.env.BASE_URL}features.html`} className="hover:text-[var(--text)]">Features</a>
            <a href={`${import.meta.env.BASE_URL}clipboard-history.html`} className="hover:text-[var(--text)]">Clipboard History</a>
            <a href={`${import.meta.env.BASE_URL}clipboard-sync.html`} className="hover:text-[var(--text)]">Clipboard Sync</a>
            <a href={`${import.meta.env.BASE_URL}security.html`} className="hover:text-[var(--text)]">Security</a>
            <a href={`${import.meta.env.BASE_URL}comparison.html`} className="hover:text-[var(--text)]">Compare</a>
            <a href={`${import.meta.env.BASE_URL}guide.html`} className="hover:text-[var(--text)]">Guide</a>
            <a href="https://github.com/akshay-tare/ClipVault" target="_blank" rel="noopener noreferrer" className="hover:text-[var(--text)]">GitHub</a>
            <a href="https://github.com/akshay-tare/ClipVault/releases" target="_blank" rel="noopener noreferrer" className="hover:text-[var(--text)]">Releases</a>
            <a href="https://github.com/akshay-tare/ClipVault/blob/main/PRIVACY.md" target="_blank" rel="noopener noreferrer" className="hover:text-[var(--text)]">Privacy</a>
            <a
              href="https://buymeacoffee.com/akshaytare"
              target="_blank"
              rel="noopener noreferrer"
              className="inline-flex items-center gap-1.5 hover:text-[var(--text)]"
            >
              <Coffee className="h-3.5 w-3.5" />
              Buy Me a Coffee
            </a>
          </div>
        </div>
      </footer>
    </div>
  );
}
