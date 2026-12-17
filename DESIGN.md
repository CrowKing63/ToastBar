# DESIGN.md — docs/index.html (ToastBar landing)

Full redo 2026-12-17. Direction contract: **Lower-Third / Chyron** — assigned through the
impeccable concept-seed round (decision key `5c492703`); the user took THE ROLL, code-led
build. It replaces the rejected "Gesture Sheet" concept (ruled reference rows read as a
forced metaphor). Dark-only, English, one self-contained HTML file.

## World — Lower-Third / Chyron

Lineage: broadcast lower thirds · chyron · news graphics.
Thesis: the page is broadcast graphics — a bar rises over what you are watching, does one
job, and leaves. Exactly what ToastBar's bar does to selected text. The live action-bar
reproduction is the held event at the page's center of gravity; every other section is an
annotation orbiting it.

Materials: acrylic frost (backdrop-blur panels), chyron bars (masthead, feat-tags, the
pill), soft-glow edge (the brand dot).

Honest risk: too many bars tips into news-opener kitsch. Mitigation: bars are reserved for
real chrome (masthead, pill, feat-tags, panels); prose stays bar-free.

### Raised disciplines (donated by the five declined challengers)

1. **Tabular numerics** (from *ikeda-datamatics*) — every figure the page states (version,
   locale count, install paths) sets in tabular mono (`.spec-line`, `.ver`, `.step-num`).
   Facts read like a spec sheet, not a slogan.
2. **One held event** (from *scientific-notation-particle-detector*) — the live bar demo is
   the frozen collision the rest of the page annotates around. It opens the hero; it is the
   center of gravity, not one strip among many.
3. **Decisive snap** (from *pop-culture-shelf-rebel-menu*) — real commits (CTA press,
   download click, nav) land with one committed response on `--ease-snap`, never a soft fade.
4. **No seams** (from *design-canon-op-art-textile*) — sections continue in one material
   breath. No hairline rule announces where one begins; separation is spacing + frosted
   panels only. (Panel borders are the acrylic's own material edge, not a section seam.)
5. **States as material change** (from *reefs-chromatophore*) — hover/active deepen the frost
   (`--frost` → `--frost-deep`) or step the text ladder on the same surface; nothing pops in,
   scales, or swaps to answer the visitor.

## Pinned constraints (brand — PRODUCT.md + src/themes.rs)

- Dark-only ground `#11131B`; ONE lavender ink `#C4B5FD`; text ladder `#E1E2ED` /
  `#C3C6D7` / `#8E93A9`; panel `#191B23`, element `#1D1F27`, border `#434655`.
- Brand mark = glowing dot + wordmark (not an orbital ring). Microsoft Store is the primary
  CTA (ProductID `9P70G14963BX`). Plain factual voice; no hype, no Snipdo comparison.
- The pill replica must match the real overlay (`src/overlay.rs`): single row of transparent
  buttons, frosted translucent fill, 1.5px border stroke, fully rounded ends, soft shadow.
- English page; self-contained single HTML — no external font/script CDN; the lone external
  call is the GitHub releases API for the version badge.

## Tokens

| Token | Value | Role |
|---|---|---|
| `--bg` | `#11131B` | the broadcast field |
| `--panel` / `--element` | `#191B23` / `#1D1F27` | frosted panel fill, keycaps, code |
| `--border` | `#434655` | panel edges, keycap strokes |
| `--accent` | `#C4B5FD` | the single lavender ink — brand dot, selection mark, CTA, chyron ticks, step numerals |
| `--text-high` / `--text-mid` / `--text-low` | `#E1E2ED` / `#C3C6D7` / `#8E93A9` | three-step text ladder |
| `--frost` / `--frost-deep` | `rgba(25,27,35,.55)` / `rgba(29,31,40,.82)` | acrylic panels + hover deepening |
| `--col` | `580px` | the one prose column |
| `.wrap` grid | `728px` → 680px content | the single centered column — masthead, hero, sections, footer, spec line all sit on it |
| `--ease-damped` | `cubic-bezier(.22,1,.36,1)` | material transitions |
| `--ease-snap` | `cubic-bezier(.34,.02,.2,1)` | committed press (decisive snap) |

Palette mirrors `src/themes.rs`. **Type:** display = Archivo (self-hosted variable woff2,
`assets/fonts/archivo-var-latin.woff2`) → Segoe UI Variable; body = Segoe UI Variable system
stack; mono = Cascadia Mono → Consolas for captions, tags, numerals, spec line. No external
font CDN.

## Components

- **Masthead** (`.site-head`) — sticky frosted chyron bar; dot + wordmark left, nav + Store
  CTA right. Soft shadow edge, no hairline seam. Condenses on mobile (nav links hidden).
- **Title** (`.title`) — the page `<h1>`: dot + wordmark at display scale above the demo.
  `margin-bottom: 46px` reserves clearance for the pill's rise (see Behavior).
- **Demo stage** (`.demo-stage`) — the held event's frame: a frosted acrylic panel housing
  the passage, the sweeping selection mark (`.strip-mark`), and the pill rising above it.
  Mono caption below. Opens the hero.
- **The pill** (`.pill` / `.strip-pill`) — frosted `rgba(29,31,39,.82)` + `blur(12px)`, 1.5px
  stroke, 999px radius; reproduces `src/overlay.rs`. Copy + Search transparent buttons.
- **Spec line** (`.spec-line`) — one tabular-mono facts strip under the hero:
  Windows 10/11 · x64 · 10 locales · MIT · DPAPI-local keys.
- **How panel** (`.how-panel`) — one frosted panel housing the three steps; steps separated
  by breath (padding), never hairlines. Step numerals (`.step-num`) hang in tabular mono
  accent at the left gutter.
- **Chyron tags** (`.feat-tag`) — each feature is a small frosted bar with an accent tick +
  display name; the description flows below in a two-column grid (no card grid, no ruled rows).
- **Download desk** — Store-dominant frosted primary panel (`.dl-primary`, lavender CTA) +
  one frosted desk panel (`.dl-desk`) for installer + portable: tabular `.ver` badges, mono paths.
- **Keycaps / chips** (`kbd`, `.chip`, `.keys`) — trigger vocabulary, retained.

## Behavior contracts

- **Version JS** — the `data-hero-download`, `data-version-badge`, `data-download` hooks and
  the GitHub releases fetch must survive edits (brief constraint). Graceful fallback: "latest".
- **Demo loop** — pure CSS, no JS: one shared 8s clock (`selection-sweep` + `pill-rise`),
  both `infinite`. The pill is an `aria-hidden` span inside the mark — nothing to position,
  show, or hide in JS. The old interactive fig. 2 and its JS stay removed.
- **Pill rise clearance** — the pill is anchored `bottom: calc(100% + 9px)` to the mark and
  rises ~30–37px above the stage top; `.title` carries `margin-bottom: 46px` so the rise never
  collides with the h1 (measured clearance: 10px mobile, 16px desktop).
- **Reduced motion** — `prefers-reduced-motion: reduce` collapses the demo to its
  demonstrated static state (`.strip-mark` full, `.strip-pill` opacity 1, animations none),
  sets `scroll-behavior: auto`, and neutralizes transitions/snaps.
- **No seams** — sections separate by spacing only; no hairline rules between them.
- **One column, two tiers** — every visible block sits on a single centered column
  (`.wrap` 728px → 680px content): the demo stage and frosted panels fill 680, prose caps
  at `--col: 580px` inside it, the feat grid splits 680 into two 323px columns. Left edges
  are identical page-wide; the only right-edge step (580 vs 680) is the intentional
  media-vs-text hierarchy — never ragged tiers.

## Detector status (`impeccable detect`, 2026-12-17)

**0 anti-patterns.** 1 advisory, accepted:
- `[gpt-thin-border-wide-shadow]` on `.pill` (1.5px border + 24px shadow) — intentional: the
  pill reproduces the real overlay's defined-edge-plus-lift (product fidelity, not a
  generated-UI tell).

Fixed this pass: the `tiny-text` anti-pattern (every sub-12px font bumped to 12px); four
`gpt-thin-border-wide-shadow` advisories on the frosted panels (their wide 36–44px diffuse
shadows removed to commit to defined edges — only the product-faithful pill keeps its lift);
`em-dash-overuse` (body em-dashes 8 → 4, below saturation).

## Asset provenance

| Asset | Origin |
|---|---|
| `assets/toastbar-demo.gif` | screen recording of the real app; README-only — the page's demo stage loops the mechanism live |
| `assets/fonts/archivo-var-latin.woff2` | Google Fonts v25, latin subset, OFL — self-hosted |
| `apple-touch-icon.png`, `assets/ToastBar.ico` | app icon set (rounded purple tile + capsule), pre-existing |

## Verification (2026-12-17)

- Syntax gate: `node --check` on the extracted script passes; tag balance OK; exactly one
  `<h1>`; 9 JS-contract hooks intact.
- `impeccable detect`: 0 anti-patterns (see Detector status).
- Demo animation: `pill-rise` + `selection-sweep` keyframes present and assigned `infinite`;
  confirmed running via `getAnimations()`. (The QA headless tab reports `visibility: hidden`,
  which freezes the timeline at t=0 — an environment artifact, not a page bug; on a visible
  tab the loop runs.)
- Demo composition: the pill rising above the stage edge reads as intentional layering
  (vision-verified desktop + mobile); selection highlight visible; no title/pill collision
  after the 46px clearance fix.
- Responsive: 390px — no horizontal overflow, zero out-of-viewport elements, How section and
  hero vision-CLEAN; 748px — hero CTA lands ~487px (visible on standard desktop viewports).
- Grid unification (user feedback — widths read inconsistent): the page had three tiers
  (prose 580 / stage 680 / panels 912) with ragged right edges; unified to one
  728/680/580/323 system. Re-measured at 1280px: left edges 271 (wrap) / 295 (content)
  only, right edges 875 (prose) / 975 (column); hero, how, features, download all
  vision-CLEAN. Mobile unchanged (max-width-only change).
- **Pending:** the user's own browser pass before any commit.