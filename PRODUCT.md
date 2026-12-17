# Product

<!-- impeccable:product-schema 1 -->

## Platform

web

## Users

Windows 10/11 users who select text anywhere — writers, students, translators, developers, chat users. Their job: act on selected text (translate, summarize, rewrite, search, clipboard ops) without leaving the app they are working in. The landing page's audience is the global GitHub/Store visitor; the page itself is in English.

## Product Purpose

ToastBar is a free, open-source Windows tray app that pops up an AI-powered action bar whenever text is selected, right where the user is working. Success on the landing page: the visitor understands what the bar does in seconds and installs it — Microsoft Store first, installer or portable zip second.

## Positioning

The free, open-source (MIT) answer to Snipdo, which is subscription-only and closed. Mechanism a neighbor cannot copy: a global mouse/keyboard watch that raises a floating pill above the cursor over ANY Windows text surface — no browser extension, no per-app setup — with any OpenAI-compatible AI provider (including fully local Ollama/LM Studio) and API keys encrypted with Windows DPAPI, stored locally, no telemetry.

## Operating Context

The landing page is `docs/index.html` — one self-contained HTML file (inline CSS/JS, no build step; the only external assets are the self-hosted Archivo woff2 and the GitHub releases API call), served by GitHub Pages at `crowking63.github.io/ToastBar/`. README.md mirrors the page's claims; both must stay consistent with the code. The hero runs a live DOM/CSS demo of the action bar — the real demo GIF is README-only.

## Capabilities and Constraints

- Triggers: mouse drag, double-click, keyboard selection (Shift+arrows, Ctrl+A), long-press, custom hotkey; five trigger-sensitivity levels (Minimum→Maximum) with a verified clipboard fallback at Relaxed/Maximum for apps that do not expose selections to Windows UIA.
- Actions: AI (Replace, Copy, Popup via `{text}` prompt templates) and utility (Copy, Cut, Paste, key simulation, Google Search); action packs import/export as one JSON file.
- Providers: OpenAI, OpenRouter, Ollama, LM Studio, any OpenAI-compatible endpoint.
- Themes dark/light/system with a lavender accent; UI in 10 languages.
- Downloads: Microsoft Store (MSIX, primary CTA, ProductID 9P70G14963BX), Inno per-user installer (`%LocalAppData%\ToastBar`), portable zip (single exe, settings beside it). Windows 10/11 x64 only.
- The installer checks for new releases at startup and updates silently; portable has no auto-update.
- Page constraints: dark-only (confirmed 2026-12-17); no Snipdo comparison table on the page (README keeps one); Microsoft Store is the first/primary CTA everywhere.

## Brand Commitments

- Lavender accent `#C4B5FD` — the repo brand, mirrored from the app's design tokens in `src/themes.rs` (dark bg `#11131B`, panel `#191B23`, card `#1D1F27`, border `#434655`, text `#E1E2ED` / `#C3C6D7`). Read real values from `themes.rs`; never invent a token.
- Brand mark: the glowing dot + "ToastBar" wordmark — NOT an orbital ring; the product signature is the bar-shaped popup (PopClip-style).
- Hero visual must match the current overlay design (`src/overlay.rs`): single row of transparent buttons, frosted translucent fill, 1.5px border stroke, fully rounded ends, soft accent glow.
- Icon assets come from the tile master via `docs/assets/icon-concepts/render-tile.py`; favicon/og/apple-touch already wired.
- Voice: plain, factual, no hype; the product is free and open source — say so, don't sell.

## Evidence on Hand

- Real demo footage: `docs/assets/toastbar-demo.gif` (action bar over selected text in a real editor).
- Icons: `docs/assets/ToastBar.ico`, `docs/assets/toastbar-icon.png`, `docs/apple-touch-icon.png`.
- Live Store listing and public GitHub repo `CrowKing63/ToastBar` with published releases (the page fetches the latest tag at runtime).
- Absences future work must not fabricate: no user count, no testimonials, no benchmarks, no pricing (the product is free), no team photos.

## Product Principles

- Free and open source is the identity, not a footnote.
- Private by design: keys local (DPAPI), no telemetry, local models fully offline.
- Works everywhere on Windows — the pill meets the user where they are, not the other way round.
- The user picks the AI provider; ToastBar never gates intelligence behind a subscription.