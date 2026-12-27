# ClipVault — Professional Application File & Folder Structure

**Version:** 1.0 — proposed implementation standard  
**Product:** Local-first clipboard history manager  
**Target platforms:** Windows, macOS and Linux  
**Repository scope:** Desktop application only  
**Related documents:** ClipVault Product Requirements v1.0; ClipVault UI/UX Design Specification v1.0; ClipVault Landing Page Website Specification v1.0.

> The cross-platform target supersedes the Windows-first recommendation in the earlier PRD. OS support, installer formats and native capability parity must be established by testing. This document specifies the intended repository structure; it is not a runnable implementation.

## 1. Architecture decisions

- **Desktop shell:** Tauri 2.
- **UI:** React, Vite, TypeScript, Tailwind CSS, a reusable accessible UI component library, and Lucide icons.
- **UI state:** Redux Toolkit for cross-feature/window UI state and query caching where justified. Keep simple ephemeral state local to components. Never persist clipboard data through Redux persistence, browser storage or localStorage.
- **Local application core:** Rust, organized into cohesive modules inside a single Cargo crate initially. No separate local HTTP server.
- **Persistence:** SQLite using rusqlite, with FTS5 where validated. SQLite is authoritative for persistent clipboard data.
- **Integration:** Tauri commands and narrowly scoped events, with a typed TypeScript IPC interface. No network API is required.
- **Background work:** A managed native clipboard-monitoring lifecycle, coordinated with asynchronous workers and a serialized database write path.
- **Platform support:** Build Windows, macOS, and Linux adapters behind Rust interfaces. Native clipboard monitoring, permissions, focus recovery and paste vary by platform. Linux X11 and Wayland must be tested separately and feature capability must be exposed to the UI.
- **Testing:** Cargo tests, Vitest, component tests, UI smoke tests, and platform-native end-to-end verification.
- **Distribution:** Native CI build jobs per OS, verified installers and platform-specific signing/notarization where required.
- **Scope:** No cloud services, external APIs, authentication server, telemetry, or renderer-owned database.
- **Website:** The marketing/download website is a separate project/repository. Do not bundle it into the desktop application.

## 2. Repository overview

Use a feature-oriented React frontend and a capability-oriented Rust core. The root is conventional for Tauri projects; do not introduce unnecessary monorepo tooling, additional packages or services before there is a concrete need.

```text
clipvault/
├── .github/
│   ├── workflows/
│   │   ├── ci.yml
│   │   ├── cross-platform-smoke.yml
│   │   └── release.yml
│   ├── ISSUE_TEMPLATE/
│   │   ├── bug_report.yml
│   │   └── feature_request.yml
│   └── pull_request_template.md
├── .vscode/
│   ├── extensions.json
│   └── settings.json
├── docs/
│   ├── product/
│   │   ├── requirements.md
│   │   └── release-scope.md
│   ├── design/
│   │   ├── design-system.md
│   │   ├── screen-specifications.md
│   │   └── assets/
│   ├── architecture/
│   │   ├── overview.md
│   │   ├── project-structure.md
│   │   ├── data-model.md
│   │   ├── ipc-contracts.md
│   │   ├── platform-capabilities.md
│   │   ├── privacy-threat-model.md
│   │   └── decisions/
│   │       ├── 0001-tauri-rust-react.md
│   │       └── 0002-local-sqlite.md
│   └── development/
│       ├── getting-started.md
│       ├── testing.md
│       ├── release-process.md
│       └── troubleshooting.md
├── scripts/
│   ├── verify.mjs
│   ├── check-ipc-contracts.mjs
│   └── verify-release-artifacts.mjs
├── public/
│   └── brand/
│       ├── clipvault-logo.svg
│       └── clipvault-icon.svg
├── src/                          # React frontend
├── src-tauri/                    # Rust core + Tauri native shell
├── tests/                        # UI integration and acceptance tests
├── .editorconfig
├── .gitignore
├── .gitattributes
├── .prettierignore
├── .prettierrc.json
├── eslint.config.js
├── index.html
├── package.json
├── pnpm-lock.yaml
├── tsconfig.json
├── tsconfig.app.json
├── tsconfig.node.json
├── vite.config.ts
├── vitest.config.ts
├── README.md
├── CONTRIBUTING.md
├── SECURITY.md
├── PRIVACY.md
├── CHANGELOG.md
└── LICENSE                       # Add the confirmed license before release
```

The logo SVG paths are desired production assets. Convert the approved identity to a clean vector before committing; do not use the artifacted transparent concept.

## 3. Frontend — React

### 3.1 Directory structure

```text
src/
├── main.tsx                      # Select shell from trusted window context
├── app/
│   ├── App.tsx
│   ├── providers/
│   │   ├── AppProviders.tsx
│   │   ├── StoreProvider.tsx
│   │   └── ThemeProvider.tsx
│   ├── store/
│   │   ├── store.ts
│   │   ├── rootReducer.ts
│   │   └── hooks.ts
│   ├── routing/
│   │   ├── mainRoutes.tsx
│   │   └── routePaths.ts
│   ├── windows/
│   │   ├── MainWindow.tsx
│   │   ├── QuickPasteWindow.tsx
│   │   └── SettingsWindow.tsx
│   └── errors/
│       ├── AppErrorBoundary.tsx
│       └── WindowErrorFallback.tsx
├── layouts/
│   ├── MainLayout.tsx
│   ├── QuickPasteLayout.tsx
│   ├── SettingsLayout.tsx
│   └── components/
│       ├── TitleBar.tsx
│       ├── AppSidebar.tsx
│       ├── ResizablePanels.tsx
│       └── StatusBar.tsx
├── features/
│   ├── onboarding/
│   │   ├── components/
│   │   │   ├── WelcomeScreen.tsx
│   │   │   └── CaptureConsentForm.tsx
│   │   ├── pages/
│   │   │   └── OnboardingPage.tsx
│   │   └── index.ts
│   ├── history/
│   │   ├── components/
│   │   │   ├── HistoryToolbar.tsx
│   │   │   ├── HistoryList.tsx
│   │   │   ├── ClipboardRow.tsx
│   │   │   ├── DateGroupHeader.tsx
│   │   │   └── BulkActionsBar.tsx
│   │   ├── pages/
│   │   │   ├── HistoryPage.tsx
│   │   │   ├── PinnedPage.tsx
│   │   │   ├── FavoritesPage.tsx
│   │   │   └── ContentTypePage.tsx
│   │   ├── hooks/
│   │   │   ├── useHistoryQuery.ts
│   │   │   └── useHistorySelection.ts
│   │   ├── state/
│   │   │   ├── historySlice.ts
│   │   │   └── historySelectors.ts
│   │   └── index.ts
│   ├── search/
│   │   ├── components/
│   │   │   ├── ClipboardSearch.tsx
│   │   │   ├── RegexToggle.tsx
│   │   │   ├── FilterBar.tsx
│   │   │   └── SortMenu.tsx
│   │   ├── hooks/
│   │   │   └── useSearchQuery.ts
│   │   ├── state/
│   │   │   └── searchSlice.ts
│   │   └── index.ts
│   ├── item-inspector/
│   │   ├── components/
│   │   │   ├── ItemInspector.tsx
│   │   │   ├── ItemActionBar.tsx
│   │   │   ├── ItemMetadata.tsx
│   │   │   └── previews/
│   │   │       ├── TextPreview.tsx
│   │   │       ├── CodePreview.tsx
│   │   │       ├── ImagePreview.tsx
│   │   │       ├── LinkPreview.tsx
│   │   │       ├── FileReferencePreview.tsx
│   │   │       └── UnsupportedPreview.tsx
│   │   └── index.ts
│   ├── quick-paste/
│   │   ├── components/
│   │   │   ├── QuickPastePanel.tsx
│   │   │   ├── QuickPasteResults.tsx
│   │   │   ├── QuickPasteRow.tsx
│   │   │   ├── QuickPastePreview.tsx
│   │   │   └── PasteFallbackNotice.tsx
│   │   ├── hooks/
│   │   │   ├── useQuickPaste.ts
│   │   │   └── useQuickPasteKeyboard.ts
│   │   └── index.ts
│   ├── collections/              # P1
│   │   ├── components/
│   │   │   ├── CollectionTree.tsx
│   │   │   ├── CollectionDialog.tsx
│   │   │   └── TagPicker.tsx
│   │   ├── pages/
│   │   │   └── CollectionPage.tsx
│   │   └── index.ts
│   ├── snippets/                 # P1
│   │   ├── components/
│   │   │   ├── SnippetEditor.tsx
│   │   │   └── TemplateVariableDialog.tsx
│   │   ├── pages/
│   │   │   └── SnippetsPage.tsx
│   │   └── index.ts
│   ├── transformations/          # P1
│   │   ├── components/
│   │   │   ├── TransformMenu.tsx
│   │   │   └── TransformPreview.tsx
│   │   └── index.ts
│   ├── trash/
│   │   ├── components/
│   │   │   └── TrashActions.tsx
│   │   ├── pages/
│   │   │   └── TrashPage.tsx
│   │   └── index.ts
│   ├── monitoring/
│   │   ├── components/
│   │   │   ├── MonitoringStatus.tsx
│   │   │   └── CaptureWarning.tsx
│   │   ├── hooks/
│   │   │   └── useMonitoringStatus.ts
│   │   └── index.ts
│   └── settings/
│       ├── components/
│       │   ├── SettingsNavigation.tsx
│       │   ├── SettingsSection.tsx
│       │   ├── ShortcutRecorder.tsx
│       │   ├── ExcludedApplicationList.tsx
│       │   └── StorageUsage.tsx
│       ├── pages/
│       │   ├── GeneralSettings.tsx
│       │   ├── AppearanceSettings.tsx
│       │   ├── ClipboardSettings.tsx
│       │   ├── ShortcutSettings.tsx
│       │   ├── PrivacySettings.tsx
│       │   ├── StorageSettings.tsx
│       │   ├── BackupSettings.tsx
│       │   └── AboutSettings.tsx
│       ├── hooks/
│       │   └── useSettings.ts
│       ├── state/
│       │   └── settingsSlice.ts
│       └── index.ts
├── entities/                    # Shared product vocabulary and view types
│   ├── clipboard-item/
│   │   ├── types.ts
│   │   ├── formatters.ts
│   │   └── index.ts
│   ├── collection/
│   │   ├── types.ts
│   │   └── index.ts
│   ├── snippet/
│   │   ├── types.ts
│   │   └── index.ts
│   └── settings/
│       ├── types.ts
│       └── index.ts
├── shared/
│   ├── ui/                       # Generic components; no product or IPC logic
│   │   ├── Button.tsx
│   │   ├── IconButton.tsx
│   │   ├── Input.tsx
│   │   ├── Dialog.tsx
│   │   ├── DropdownMenu.tsx
│   │   ├── Tabs.tsx
│   │   ├── Toggle.tsx
│   │   ├── Tooltip.tsx
│   │   ├── Keycap.tsx
│   │   ├── EmptyState.tsx
│   │   ├── InlineError.tsx
│   │   ├── Toast.tsx
│   │   └── index.ts
│   ├── ipc/                      # The sole frontend native integration boundary
│   │   ├── client.ts             # invoke wrapper, timeout and typed errors
│   │   ├── contracts.ts          # Shared transport types/check against Rust DTOs
│   │   ├── history.ts
│   │   ├── search.ts
│   │   ├── paste.ts
│   │   ├── settings.ts
│   │   ├── backup.ts
│   │   ├── monitoring.ts
│   │   ├── platform.ts
│   │   └── events.ts             # Typed subscription + cleanup
│   ├── hooks/
│   │   ├── useDebouncedValue.ts
│   │   ├── useReducedMotion.ts
│   │   └── useWindowContext.ts
│   ├── lib/
│   │   ├── cn.ts
│   │   ├── date.ts
│   │   └── formatBytes.ts
│   ├── config/
│   │   ├── defaults.ts
│   │   └── featureFlags.ts
│   ├── styles/
│   │   ├── index.css
│   │   ├── tokens.css
│   │   ├── dark.css
│   │   ├── light.css
│   │   └── accessibility.css
│   └── i18n/
│       ├── index.ts
│       └── locales/
│           └── en.json
├── assets/
│   ├── icons/
│   └── fonts/                    # Only local/licensed assets
└── test/
    ├── setup.ts
    ├── renderWithProviders.tsx
    ├── fixtures/
    │   └── clipboardItems.ts
    └── mocks/
        └── fakeIpc.ts
```

### 3.2 Responsibilities and dependency direction

- `app` composes providers, routes, and native windows. `layouts` contains shared chrome. A window wrapper renders the appropriate layout; it does not own persistent product state.
- `features` owns workflows, pages, and feature-specific state. Use a small public `index.ts` entry point for each feature; do not import private files of another feature.
- `entities` contains cross-feature product types and deterministic formatting. These may be derived from IPC DTOs, not independent database logic.
- `shared/ui` contains accessible, reusable visual primitives; no data access or knowledge of clipboard rules.
- `shared/ipc` is the sole frontend native boundary. Do not call Tauri invoke or subscribe directly from random components. Subscribe/unsubscribe safely when windows mount/unmount.
- Dependency direction: `app → layouts/features → entities → shared`. Layouts may compose public features when appropriate. Features may use their own code, entity types, shared UI and IPC; avoid feature-to-feature deep coupling.
- History, Pinned, Favorites and type-specific views are filtered variants of one reusable history list and query mechanism. Do not replicate history storage or paste logic in each view.
- Keep Redux state for selected IDs, filter state and other UI coordination; native data is authoritative. In-memory DTO cache is disposable and must invalidate or refresh after native changes. Window IPC events synchronize the views; do not assume separate WebViews share a JavaScript store.
- Virtualize long lists and request paginated summaries. Request full content or local image previews only for selected items. Do not hydrate the entire database into the renderer.

### 3.3 Naming conventions

- React components: `PascalCase.tsx`.
- Feature folders: `kebab-case`.
- Hooks: `useFeatureName.ts`, files: `camelCase.ts`.
- Slices and selectors: `historySlice.ts`, `historySelectors.ts`.
- Feature-local unit tests: `*.test.ts` / `*.test.tsx` beside subject. API cross-feature tests under test directories.
- UI tokens belong in `shared/styles`; use semantic variables for light/dark/system mode. Do not scatter magic colors and inline styles.
- No generic catch-all `helpers/`, `common/`, `misc/` folders or arbitrary `Utils.ts` dumping grounds. Name modules by responsibility.

## 4. Native core — Rust + Tauri

### 4.1 Directory structure

```text
src-tauri/
├── Cargo.toml
├── Cargo.lock
├── build.rs
├── tauri.conf.json
├── capabilities/
│   ├── main.json
│   ├── quick-paste.json
│   └── settings.json
├── permissions/                   # Custom command grants if needed by Tauri ACL
│   └── clipboard.toml
├── icons/
│   ├── icon.png
│   ├── icon.ico
│   └── icon.icns
├── resources/                     # Optional bundled, licensed runtime assets
├── migrations/
│   ├── 0001_initial_schema.sql
│   ├── 0002_search_index.sql
│   └── 0003_preferences.sql
├── src/
│   ├── main.rs                    # Binary entry point only
│   ├── lib.rs                     # Tauri builder and application entry
│   ├── app/
│   │   ├── mod.rs
│   │   ├── bootstrap.rs           # Construct dependencies/register commands
│   │   ├── state.rs               # Managed handles, not global mutable data
│   │   ├── lifecycle.rs           # Startup/shutdown/background worker ownership
│   │   ├── windows.rs             # Main/Quick Paste/settings window lifecycle
│   │   ├── tray.rs                # Native tray menu and commands
│   │   └── shortcuts.rs           # Registration and conflict handling
│   ├── commands/                  # Thin Tauri IPC handlers
│   │   ├── mod.rs
│   │   ├── history.rs
│   │   ├── search.rs
│   │   ├── paste.rs
│   │   ├── monitoring.rs
│   │   ├── settings.rs
│   │   ├── collections.rs         # P1
│   │   ├── snippets.rs            # P1
│   │   ├── transformations.rs     # P1
│   │   ├── trash.rs
│   │   ├── backup.rs
│   │   └── platform.rs
│   ├── contracts/
│   │   ├── mod.rs
│   │   ├── dto.rs                 # Serialized request/response structs
│   │   ├── events.rs              # Typed event definitions
│   │   └── error.rs               # Sanitized public error contract
│   ├── core/                      # Product rules and app-level use cases
│   │   ├── mod.rs
│   │   ├── error.rs               # Internal error taxonomy
│   │   ├── clipboard/
│   │   │   ├── mod.rs
│   │   │   ├── models.rs          # Item, content, metadata and format
│   │   │   ├── capture.rs         # Capture orchestration / policy pipeline
│   │   │   ├── classification.rs
│   │   │   ├── deduplication.rs
│   │   │   └── service.rs
│   │   ├── history/
│   │   │   ├── mod.rs
│   │   │   ├── service.rs
│   │   │   ├── query.rs
│   │   │   └── retention.rs
│   │   ├── search/
│   │   │   ├── mod.rs
│   │   │   ├── service.rs
│   │   │   ├── query.rs
│   │   │   └── regex_filter.rs
│   │   ├── paste/
│   │   │   ├── mod.rs
│   │   │   ├── service.rs
│   │   │   └── result.rs
│   │   ├── privacy/
│   │   │   ├── mod.rs
│   │   │   ├── policy.rs
│   │   │   ├── exclusions.rs
│   │   │   ├── sensitive_content.rs
│   │   │   └── service.rs
│   │   ├── monitoring/
│   │   │   ├── mod.rs
│   │   │   ├── service.rs
│   │   │   └── state.rs
│   │   ├── settings/
│   │   │   ├── mod.rs
│   │   │   ├── models.rs
│   │   │   ├── validation.rs
│   │   │   └── service.rs
│   │   ├── trash/
│   │   │   ├── mod.rs
│   │   │   └── service.rs
│   │   ├── backup/
│   │   │   ├── mod.rs
│   │   │   ├── service.rs
│   │   │   ├── manifest.rs
│   │   │   └── validation.rs
│   │   ├── collections/           # P1
│   │   │   ├── mod.rs
│   │   │   ├── models.rs
│   │   │   └── service.rs
│   │   ├── snippets/              # P1
│   │   │   ├── mod.rs
│   │   │   ├── models.rs
│   │   │   ├── template.rs
│   │   │   └── service.rs
│   │   └── transformations/       # P1
│   │       ├── mod.rs
│   │       ├── text.rs
│   │       ├── json.rs
│   │       └── urls.rs
│   ├── ports/                     # Interfaces implemented by infrastructure
│   │   ├── mod.rs
│   │   ├── clipboard.rs
│   │   ├── input.rs
│   │   ├── focus.rs
│   │   ├── repository.rs
│   │   ├── attachments.rs
│   │   ├── secrets.rs
│   │   └── clock.rs
│   ├── platform/                  # All platform-specific native integration
│   │   ├── mod.rs                 # Factory and platform selection
│   │   ├── capabilities.rs        # Runtime supported/unsupported/degraded
│   │   ├── windows/
│   │   │   ├── mod.rs
│   │   │   ├── clipboard.rs
│   │   │   ├── focus.rs
│   │   │   ├── input.rs
│   │   │   └── application.rs
│   │   ├── macos/
│   │   │   ├── mod.rs
│   │   │   ├── clipboard.rs
│   │   │   ├── focus.rs
│   │   │   ├── input.rs
│   │   │   ├── application.rs
│   │   │   └── permissions.rs
│   │   └── linux/
│   │       ├── mod.rs
│   │       ├── session.rs
│   │       ├── x11/
│   │       │   ├── mod.rs
│   │       │   ├── clipboard.rs
│   │       │   ├── focus.rs
│   │       │   └── input.rs
│   │       └── wayland/
│   │           ├── mod.rs
│   │           ├── clipboard.rs
│   │           └── input.rs
│   ├── storage/                   # Concrete local persistence adapters
│   │   ├── mod.rs
│   │   ├── database/
│   │   │   ├── mod.rs
│   │   │   ├── connection.rs
│   │   │   ├── migrations.rs
│   │   │   └── transaction.rs
│   │   ├── repositories/
│   │   │   ├── mod.rs
│   │   │   ├── clipboard_repository.rs
│   │   │   ├── settings_repository.rs
│   │   │   ├── search_repository.rs
│   │   │   ├── trash_repository.rs
│   │   │   ├── collection_repository.rs  # P1
│   │   │   └── snippet_repository.rs     # P1
│   │   ├── attachments/
│   │   │   ├── mod.rs
│   │   │   ├── store.rs
│   │   │   ├── thumbnails.rs
│   │   │   └── cleanup.rs
│   │   ├── encryption/           # P1; create only when encryption designed
│   │   │   ├── mod.rs
│   │   │   ├── key_store.rs
│   │   │   └── encrypted_store.rs
│   │   ├── backup/
│   │   │   ├── mod.rs
│   │   │   ├── exporter.rs
│   │   │   └── importer.rs
│   │   └── paths.rs
│   ├── workers/
│   │   ├── mod.rs
│   │   ├── capture_worker.rs
│   │   ├── retention_worker.rs
│   │   └── attachment_worker.rs
│   └── support/
│       ├── mod.rs
│       ├── clock.rs
│       ├── ids.rs
│       └── diagnostics.rs
└── tests/
    ├── capture_integration.rs
    ├── storage_integration.rs
    ├── search_integration.rs
    ├── privacy_integration.rs
    ├── retention_integration.rs
    ├── paste_integration.rs
    ├── backup_integration.rs
    ├── migration_integration.rs
    └── common/
        ├── mod.rs
        ├── fake_clipboard.rs
        ├── fake_platform.rs
        └── temp_database.rs
```

### 4.2 Dependency direction and module rules

```text
                         Tauri lifecycle + UI
                                 |
                            commands/
                                 |
                         core/ use cases
                                 |
                              ports/
                            /       \
                 platform/          storage/
                (native OS)        (SQLite/files)
```

The diagram describes how use cases call interfaces that concrete adapters implement. The Rust core does not depend on Tauri windows, SQL statements, or native OS implementations. `app/bootstrap.rs` assembles concrete implementations with dependency injection. `contracts` defines public transport types; command handlers map them to internal core requests and results. Storage adapters depend on core models and port traits, **not** on Tauri commands. Workers orchestrate core services through owned handles. Never create dependency cycles.

- Keep `main.rs` and `lib.rs` thin. Do not place implementation in a giant Tauri command file.
- Commands validate request shape, call a use case and map results into safe DTOs. Domain validation must still occur inside core services.
- Avoid per-entity abstraction boilerplate: pin/favorite/reorder are history operations; do not invent separate repositories or crates for each UI button. Separate crates only when independent reuse or build isolation becomes real.
- Trait boundaries are for substituting platform, storage, clock, and other genuinely variable integrations; no need for a trait for every internal function.
- Rust uses snake_case files/module/function names, PascalCase structs, enums and traits, SCREAMING_SNAKE_CASE constants. Prefer one coherent public entry per module.
- Keep platform-specific dependencies in target-specific Cargo configuration. Use conditional compilation only in platform selection/build boundaries. Test platform adapters on their own OS.
- Use an error enum and Result; no panic/unwrap on runtime I/O, properties, native clipboard access or untrusted data.

### 4.3 Native cross-platform capability model

| Capability | Implementation location | Fallback and verification |
|---|---|---|
| Clipboard capture/read/write | Platform clipboard adapter | Native access can fail; retry briefly, skip unsupported formats and report status. |
| Focus recovery | Platform focus adapter | Track the previous target; do not inject a paste if the target cannot be verified. |
| Paste input | Platform input adapter | If direct paste is unavailable, copy to clipboard and offer manual paste. |
| Source application | Platform application detection | Record as unknown when not reliably identified; strict exclusions skip unknowns. |
| Shortcut registration | App shortcut coordinator + supported native integration | Detect conflicts or unavailable capability; use tray/main window fallback. |
| OS permission | Platform capabilities and permissions | Expose required/unavailable/degraded state and explain action needed. |
| Linux session | Linux session selector | Validate X11 and Wayland separately. Support varies by compositor; avoid promising identical automatic paste behavior. |

Wrap native facilities behind narrow interfaces. Do not cross-compile all OS-specific code indiscriminately or use unsafe FFI outside narrowly reviewed platform modules. Global hotkeys are user-configurable and must report conflicts.

## 5. Local runtime data layout

This is a runtime data location, separate from Git, resolved using the appropriate user-scoped application data directory for the current OS. Do not hardcode Windows paths or create data next to the executable.

```text
<OS application-data directory>/ClipVault/
├── database/
│   ├── clipvault.sqlite3
│   ├── clipvault.sqlite3-wal     # SQLite-managed when WAL enabled
│   └── clipvault.sqlite3-shm     # SQLite-managed when WAL enabled
├── attachments/
│   └── <opaque-id>.<approved-extension>
├── thumbnails/
│   └── <opaque-id>.webp
├── logs/                        # Local sanitized operational messages only
└── temp/                        # Bounded, app-owned staging; cleaned safely
```

- Resolve/cache paths centrally in `storage/paths.rs`. Respect OS user-data permissions.
- SQLite contains history, metadata, pins, retention settings, and search index; no parallel source of truth in a preferences JSON or browser storage. Native window bounds may be stored through a scoped shell preference if justified.
- Filenames use generated opaque identifiers, not copied text, original filenames or hashes exposed in UI. File reference entries store paths; they do not copy file bytes by default.
- Do not keep unlimited temporary backups or unbounded logs. Export backup to an explicitly user-chosen location; local staging must be private and cleaned.
- Never check runtime data, attachments, logs, secrets, test captures of real users, or installer signing materials into Git.
- Transactional migrations are forward-only and numbered; validate schema versions. Test a migration against previous releases. Avoid modifying applied migrations.
- Encryption is P1 pending confirmation. If implemented, protect payloads, indexes, side files, attachments, staging and backups, not merely a subset of rows. Keep keys in OS-protected storage and never log them.
- Perform deletion/cleanup consistently across rows, search index and attachments; never claim guaranteed forensic erasure.

## 6. IPC contract conventions

Use typed, narrow request and response DTOs. The following are proposed command names, not implemented APIs.

| Command group | Representative commands |
|---|---|
| History | `history_list`, `history_get`, `history_pin`, `history_favorite`, `history_delete` |
| Search | `search_items`, `search_validate_regex` |
| Paste | `paste_item`, `copy_item` |
| Monitoring | `monitoring_status`, `monitoring_set_paused`, `monitoring_set_private_mode` |
| Preferences | `settings_get`, `settings_update`, `shortcuts_update` |
| Privacy | use scoped settings commands or a distinct group if complexity warrants it |
| Trash | `trash_list`, `trash_restore`, `trash_delete_permanently`, `trash_empty` |
| Backup | `backup_export`, `backup_inspect`, `backup_restore` |
| Platform | `platform_capabilities` |

- Return cursor-based or bounded page results rather than unlimited records. Search must be cancellable or stale results ignored; regex validation and workload limits are enforced in Rust.
- Use structured public errors with code, safe message, and retryability. Never serialize raw sensitive payloads, full filesystem paths or native stack traces into UI errors.
- Events such as `history:changed`, `monitoring:changed` and `settings:changed` are invalidation signals, not broadcasts of clipboard content.
- Restrict capabilities per window: Quick Paste should receive only the commands it needs; settings commands and destructive operations are not available to arbitrary contexts. Avoid broad filesystem, process-spawn, shell or arbitrary external URL permissions.
- Ensure DTO parity through code generation or checked schema fixtures and CI. TypeScript type declarations alone are not authorization.
- Use independent IPC path for selected preview bytes with bounds; never load arbitrary file paths into a WebView.

### Capture pipeline

```text
OS clipboard change
  -> native monitor/coordinator
  -> early privacy/source policy checks
  -> bounded format/read + sensitive-content checks
  -> classify, hash and deduplicate
  -> transaction + attachment storage coordination
  -> committed-history notification
  -> window query invalidation
```

The monitor has one owner, independent of renderer mount state. Suppress only app-originated clipboard writes reliably associated with a reuse operation; do not suppress later legitimate external content. Use bounded queues, backpressure and safe shutdown; do not block async/UI threads on long SQLite, regex, image, or backup work.

### Paste pipeline

```text
Global hotkey -> preserve current target -> show Quick Paste
-> user explicitly selects/pastes -> core resolves allowed payload
-> write clipboard -> hide overlay -> restore verified focus
-> native paste or manual-paste fallback -> safe outcome event
```

Never send input to an uncertain target. Do not paste on selection changes alone. No copied code execution.

## 7. Tests, quality gates and distribution

```text
tests/
├── ui/
│   ├── history.spec.ts
│   ├── quick-paste.spec.ts
│   ├── settings.spec.ts
│   └── accessibility.spec.ts
├── acceptance/
│   ├── windows-checklist.md
│   ├── macos-checklist.md
│   ├── linux-x11-checklist.md
│   ├── linux-wayland-checklist.md
│   └── offline-checklist.md
└── fixtures/
    ├── synthetic-text.json
    └── synthetic-image.png
```

- Unit tests: feature behavior, pure Rust policies, regex validation, dedup, retention, sanitization, transformations. Use fake clock/platform and synthetic clipboard content.
- Integration tests: temporary SQLite, migrations, transactional capture, indexing, attachment lifecycle, backup integrity and restore rollback, IPC contracts.
- UI tests: use fake IPC in browser-based Vitest/Playwright tests; native global shortcuts, focus, tray, capture and paste need real desktop sessions and OS-specific smoke tests.
- Offline test: block networking and exercise installation/runtime as appropriate, capture, search, paste, storage and backups. Bundle all required fonts/assets and document any prerequisite installer runtime.
- CI: lint/typecheck/frontend tests, cargo fmt/clippy/tests, per-OS compilation, packaging with actual release metadata, signature verification and checksum publication. Linux test both session types before claiming support. Do not claim tests passed solely because a build succeeded.
- Keep reproducible lockfiles and pin toolchain/dependency versions. Sign using CI secrets, never committed keys.

## 8. Build and development commands

Define these as repository scripts during setup, not as already-existing commands.

| Script | Intent |
|---|---|
| `pnpm dev` | Vite renderer development with fake IPC where appropriate |
| `pnpm tauri dev` | Integrated desktop development |
| `pnpm lint` | Frontend lint |
| `pnpm typecheck` | TypeScript verification |
| `pnpm test` | Frontend tests |
| `pnpm verify` | Aggregate lint, typecheck, frontend tests and Rust quality gates |
| `cargo fmt --check` | Rust format check (run in src-tauri) |
| `cargo clippy --all-targets` | Rust lint (run in src-tauri) |
| `cargo test` | Rust tests (run in src-tauri) |
| `pnpm tauri build` | Native build using approved packaging configuration |

## 9. Implementation sequence

1. Scaffold root configuration, React shell, Rust entry/lifecycle, native app directory paths and SQLite migrations. Confirm builds on Windows/macOS/Linux.
2. Implement clipboard capability interfaces, platform adapters, privacy gating, capture worker and local transactional persistence. Support unavailable features explicitly.
3. Build history, search/regex, inspector, pin/favorite, filtering, and storage/retention controls.
4. Build Quick Paste, tray, shortcuts, explicit paste/fallback, and settings, with per-window capability restrictions.
5. Add trash, backup/restore, privacy testing, accessibility, diagnostics, installer and cross-platform smoke tests.
6. Implement P1 collections/tags, editable snippets/templates, transforms, rich formats and optional encryption after relevant release-scope decisions.
7. Validate performance against PRD targets and document actual platform compatibility.

**Do not create empty placeholder files simply to match this tree.** Create folders/files as the corresponding feature is implemented; prioritize P0 first. Proposed P1 file paths are reserved design guidance, not a mandate to scaffold dead code. Start with a compact implementation, preserve ownership boundaries, and split files when functionality warrants it.

## 10. Definition of done for repository organization

- Every new module has one clear responsibility and a named owner layer.
- UI cannot bypass IPC or directly access SQLite, native system services, user data files, or secret keys.
- Clipboard logic is not duplicated between OS adapters, renderer views, and commands.
- Supported vs degraded capabilities are communicated honestly on Windows, macOS and Linux.
- Capture and persistence work while windows are hidden; shutdown and pause are predictable.
- All changes include appropriate tests, docs, privacy review and platform verification.
- No unbounded caches, logging of clipboard content, inappropriate permissions, circular dependencies or unreviewed unsafe platform calls.
- A new developer or AI coding agent can locate any feature, its native use case, persistence adapter and related test without ambiguity.

**Open decisions:** Final license and repo ownership, precise OS/version/architecture support, approved vector logo, encryption release priority, exact native libraries and packaging/signing tools. Resolve these before claiming public availability. 
