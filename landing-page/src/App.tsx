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
} from 'lucide-react';

const FEATURES = [
  {
    icon: Layers,
    title: 'Never lose a useful copy',
    body: 'Keep a searchable history of text, code, links, images, and file references.',
  },
  {
    icon: Search,
    title: 'Find it in seconds',
    body: 'Use instant FTS5 search and bounded regular-expression filters to narrow your history.',
  },
  {
    icon: Pin,
    title: 'Keep the important things',
    body: 'Pin frequently reused items and snippets so routine cleanup never removes them.',
  },
  {
    icon: Keyboard,
    title: 'Paste with a shortcut',
    body: 'Open a floating Quick Paste overlay with Ctrl+Shift+Space and paste without losing focus.',
  },
  {
    icon: Sliders,
    title: 'Built for your workflow',
    body: 'Organize with collections and tags, preview files safely, and run non-destructive transforms.',
  },
  {
    icon: Lock,
    title: 'Encrypted at rest',
    body: 'SQLCipher database, per-object AES-256-GCM attachments, DPAPI keys, and age-encrypted backups.',
  },
];

const FAQS = [
  {
    q: 'Does ClipVault work offline?',
    a: 'Yes. The installed desktop application operates completely offline with no account, cloud sync, or telemetry.',
  },
  {
    q: 'Does it send clipboard data to the cloud?',
    a: 'No. All clipboard history, previews, snippets, and search indexes stay on your device and are encrypted at rest with SQLCipher.',
  },
  {
    q: 'Which operating systems are supported?',
    a: 'Windows x64 (v0.1.0 MSI & NSIS installers) is built and tested. macOS and Linux (X11/Wayland) native adapters are planned.',
  },
  {
    q: 'Does it support regular expressions?',
    a: 'Yes. Toggle regex mode (.*) directly in the History workspace or Quick Paste to run safe, bounded Rust regular expressions.',
  },
  {
    q: 'What about passwords and confidential information?',
    a: 'ClipVault respects OS confidential clipboard flags, supports per-app exclusions, offers Private mode, and applies best-effort secret detection.',
  },
];

export function App() {
  const [openFaq, setOpenFaq] = useState<number | null>(0);

  return (
    <div className="min-h-screen bg-[var(--canvas)] text-[var(--text)]">
      {/* Sticky Header */}
      <header className="sticky top-0 z-30 border-b border-[var(--border)]/70 bg-[var(--canvas)]/90 backdrop-blur">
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

          <nav className="hidden items-center gap-7 text-[14px] text-[var(--muted)] md:flex">
            <a href="#features" className="hover:text-[var(--text)]">Features</a>
            <a href="#privacy" className="hover:text-[var(--text)]">Privacy</a>
            <a href="#downloads" className="hover:text-[var(--text)]">Downloads</a>
            <a href="#faq" className="hover:text-[var(--text)]">FAQ</a>
            <a
              href="https://buymeacoffee.com/akshaytare"
              target="_blank"
              rel="noopener noreferrer"
              className="inline-flex items-center gap-1.5 text-[var(--text)] hover:text-[var(--primary)]"
            >
              <Coffee className="h-3.5 w-3.5" />
              Support
            </a>
          </nav>

          <a
            href="#downloads"
            className="inline-flex items-center gap-2 rounded-[8px] bg-[var(--primary)] px-4 py-2 text-[13.5px] font-medium text-white hover:bg-[var(--primary-hover)]"
          >
            <Download className="h-4 w-4" />
            Download
          </a>
        </div>
      </header>

      {/* Hero */}
      <section className="relative overflow-hidden px-6 py-20 md:py-28">
        <div
          className="pointer-events-none absolute left-1/2 top-1/2 -z-0 h-[420px] w-[720px] -translate-x-1/2 -translate-y-1/2 rounded-full opacity-20 blur-[110px]"
          style={{ background: '#8878fa' }}
        />
        <div className="relative z-10 mx-auto max-w-[900px] text-center">
          <h1 className="text-[40px] font-bold leading-[1.08] tracking-tight sm:text-[56px]">
            Copy anything. Find everything. Paste instantly.
          </h1>
          <p className="mx-auto mt-5 max-w-2xl text-[17px] leading-relaxed text-[var(--muted)]">
            Search your copy history, save frequently used snippets, and paste instantly with
            ClipVault — a local, encrypted clipboard manager for Windows, macOS, and Linux.
          </p>
          <div className="mt-8 flex flex-wrap items-center justify-center gap-3.5">
            <a
              href="#downloads"
              className="inline-flex items-center gap-2 rounded-[10px] bg-[var(--primary)] px-6 py-3 text-[15px] font-medium text-white hover:bg-[var(--primary-hover)]"
            >
              <Download className="h-4 w-4" />
              Download ClipVault
            </a>
            <a
              href="#features"
              className="inline-flex items-center gap-2 rounded-[10px] border border-[var(--border)] bg-[var(--surface)] px-6 py-3 text-[15px] font-medium text-[var(--text)] hover:border-[var(--primary)]"
            >
              See how it works
            </a>
          </div>
          <p className="mt-5 text-[13px] text-[var(--muted)]">
            <span className="mr-1.5 inline-block h-2 w-2 rounded-full bg-[var(--success)]" />
            Local SQLCipher vault. No account. No cloud sync.
          </p>
        </div>
      </section>

      {/* Features */}
      <section id="features" className="mx-auto max-w-[1200px] px-6 py-20">
        <div className="mb-12 text-center">
          <h2 className="text-[32px] font-bold tracking-tight">Everything you copy, always within reach.</h2>
          <p className="mt-2 text-[16px] text-[var(--muted)]">
            Designed to keep keyboard-heavy workflows fast, focused, and completely local.
          </p>
        </div>
        <div className="grid gap-5 md:grid-cols-2 lg:grid-cols-3">
          {FEATURES.map((f) => {
            const Icon = f.icon;
            return (
              <div
                key={f.title}
                className="rounded-[12px] border border-[var(--border)] bg-[var(--surface)] p-6"
              >
                <div className="mb-4 flex h-10 w-10 items-center justify-center rounded-[10px] bg-[var(--primary)]/15 text-[var(--primary)]">
                  <Icon className="h-5 w-5" />
                </div>
                <h3 className="text-[17px] font-semibold">{f.title}</h3>
                <p className="mt-2 text-[14px] leading-relaxed text-[var(--muted)]">{f.body}</p>
              </div>
            );
          })}
        </div>
      </section>

      {/* Privacy */}
      <section id="privacy" className="mx-auto max-w-[1200px] px-6 py-20">
        <div className="grid items-center gap-10 rounded-[16px] border border-[var(--border)] bg-[var(--surface)] p-8 md:grid-cols-2 md:p-12">
          <div>
            <div className="mb-4 inline-flex items-center gap-2 rounded-full border border-[var(--success)]/30 bg-[var(--success)]/10 px-3 py-1 text-[12px] font-medium text-[var(--success)]">
              <ShieldCheck className="h-4 w-4" />
              100% Local &amp; Encrypted
            </div>
            <h2 className="text-[32px] font-bold tracking-tight">Your clipboard. Your device.</h2>
            <p className="mt-3 text-[15px] leading-relaxed text-[var(--muted)]">
              ClipVault keeps clipboard content on your device — no account, no cloud sync, and no
              clipboard uploads. All persisted history, FTS5 search indexes, and attachments are
              encrypted at rest with SQLCipher and AES-256-GCM.
            </p>
          </div>
          <ul className="space-y-4 text-[14.5px]">
            <li className="rounded-[10px] border border-[var(--border)] bg-[var(--canvas)] p-4">
              <strong className="block text-[var(--text)]">SQLCipher &amp; AES-256-GCM</strong>
              <span className="text-[var(--muted)]">Encrypted database pages, FTS5 index, WAL, and per-object attachment envelopes.</span>
            </li>
            <li className="rounded-[10px] border border-[var(--border)] bg-[var(--canvas)] p-4">
              <strong className="block text-[var(--text)]">Windows user-scoped DPAPI &amp; Vault Lock</strong>
              <span className="text-[var(--muted)]">Automatic OS-protected unlock with manual lock to hide previews and pause capture.</span>
            </li>
            <li className="rounded-[10px] border border-[var(--border)] bg-[var(--canvas)] p-4">
              <strong className="block text-[var(--text)]">Encrypted age backups</strong>
              <span className="text-[var(--muted)]">Portable passphrase-encrypted `.cvbak.age` archives; plaintext backups are disabled.</span>
            </li>
          </ul>
        </div>
      </section>

      {/* Downloads */}
      <section id="downloads" className="mx-auto max-w-[1200px] px-6 py-20">
        <div className="mb-12 text-center">
          <h2 className="text-[32px] font-bold tracking-tight">Your desktop. Your ClipVault.</h2>
          <p className="mt-2 text-[16px] text-[var(--muted)]">
            Windows x64 v0.1.0 is ready; macOS and Linux builds are planned.
          </p>
        </div>
        <div className="grid gap-5 md:grid-cols-3">
          <div className="flex flex-col rounded-[12px] border border-[var(--primary)]/50 bg-[var(--surface)] p-6">
            <Monitor className="mb-4 h-7 w-7 text-[var(--primary)]" />
            <h3 className="text-[19px] font-semibold">Windows</h3>
            <p className="mt-1 text-[13.5px] text-[var(--muted)]">x64 · v0.1.0 · MSI (4.68 MiB) &amp; NSIS (3.50 MiB)</p>
            <div className="mt-6">
              <a
                href="https://github.com/akshay-tare/ClipVault/releases/latest"
                target="_blank"
                rel="noopener noreferrer"
                className="inline-flex items-center gap-2 rounded-[8px] bg-[var(--primary)] px-4 py-2 text-[13px] font-medium text-white hover:bg-[var(--primary-hover)]"
              >
                <Download className="h-4 w-4" />
                Download from Releases
              </a>
            </div>
          </div>

          <div className="flex flex-col rounded-[12px] border border-[var(--border)] bg-[var(--surface)] p-6">
            <Apple className="mb-4 h-7 w-7 text-[var(--primary)]" />
            <h3 className="text-[19px] font-semibold">macOS</h3>
            <p className="mt-1 text-[13.5px] text-[var(--muted)]">Universal (Apple silicon &amp; Intel) · Beta · <code>.dmg</code></p>
            <div className="mt-6">
              <a
                href="https://github.com/akshay-tare/ClipVault/releases/download/v0.2.0/ClipVault_0.2.0_universal.dmg"
                target="_blank"
                rel="noopener noreferrer"
                className="inline-flex items-center gap-2 rounded-[8px] border border-[var(--border)] bg-[var(--raised)] px-4 py-2 text-[13px] font-medium text-[var(--text)] hover:border-[var(--primary)]"
              >
                <Download className="h-4 w-4" />
                Download Beta (.dmg)
              </a>
            </div>
          </div>

          <div className="flex flex-col rounded-[12px] border border-[var(--border)] bg-[var(--surface)] p-6">
            <Terminal className="mb-4 h-7 w-7 text-[var(--primary)]" />
            <h3 className="text-[19px] font-semibold">Linux</h3>
            <p className="mt-1 text-[13.5px] text-[var(--muted)]">x86_64 · Beta · <code>.AppImage</code>, <code>.deb</code>, <code>.rpm</code></p>
            <div className="mt-6">
              <a
                href="https://github.com/akshay-tare/ClipVault/releases/download/v0.2.0/ClipVault_0.2.0_amd64.AppImage"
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
      <section id="faq" className="mx-auto max-w-[800px] px-6 py-20">
        <h2 className="mb-8 text-center text-[32px] font-bold tracking-tight">FAQ</h2>
        <div className="space-y-3">
          {FAQS.map((item, idx) => {
            const open = openFaq === idx;
            return (
              <div
                key={item.q}
                className="overflow-hidden rounded-[10px] border border-[var(--border)] bg-[var(--surface)]"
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

      {/* Footer */}
      <footer className="border-t border-[var(--border)] px-6 py-8">
        <div className="mx-auto flex max-w-[1200px] flex-wrap items-center justify-between gap-4 text-[13px] text-[var(--muted)]">
          <span>ClipVault — Local-first encrypted clipboard manager</span>
          <div className="flex gap-6">
            <a href="#features" className="hover:text-[var(--text)]">Features</a>
            <a href="#privacy" className="hover:text-[var(--text)]">Privacy</a>
            <a href="#downloads" className="hover:text-[var(--text)]">Downloads</a>
            <a href="#faq" className="hover:text-[var(--text)]">FAQ</a>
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
