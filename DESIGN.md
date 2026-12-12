---
name: ClearCore
theme: Precision Instrument Graphite
colors:
  background: "oklch(0.155 0.012 255)"
  surface: "oklch(0.195 0.014 255)"
  primary: "oklch(0.54 0.21 258)"
  ink: "oklch(0.935 0.008 255)"
  muted: "oklch(0.68 0.014 255)"
  accent: "oklch(0.62 0.19 257)"
---

# Design System: ClearCore（净核）

## 1. Visual Theme & Atmosphere

ClearCore is a local-first, ad-free, lightweight cross-platform (macOS + Windows) system cleaning and resource management workbench. Its visual direction is **Precision Instrument Graphite** (`Modern-Minimal / Console` genre):

- **Surface Mode**: `Operate` — high-clarity desktop utility workspace built for direct inspection, deterministic risk judgment, and zero visual noise.
- **Atmosphere**: Calm, calibrated instrument surfaces tinted with cool slate-graphite (`hue ~255`), rejecting pure `#000000` / `#ffffff` extremes, marketing gradients, pop-up banners, and cluttered antivirus-style cards.
- **Signature Mechanisms**:
  1. **Dual-Track Space Ledger**: Every cleaning summary visibly distinguishes `Reclaimable` vs. `Quarantined (same-disk, 0 B freed)` vs. `Actually Freed`, enforcing truthful accounting.
  2. **L1–L4 Risk Shield System**: Every scannable item communicates safety through 4 parallel cues (shield icon, level code `L1–L4`, semantic wording, tinted hairline border), never relying on color alone.

---

## 2. Color Palette & Roles

All tokens in `src/styles/tokens.css` are authored strictly in perceptual `oklch(L C H)` with zero mixed hex values.

### Primary Foundation (60% Canvas & Surfaces)
- **Dark Mode (Default)**:
  - Canvas (`--bg-canvas`): `oklch(0.155 0.012 255)` — deep cool graphite workspace
  - Sidebar (`--bg-sidebar`): `oklch(0.135 0.011 255)` — recessed navigation rail
  - Surface (`--bg-surface`): `oklch(0.195 0.014 255)` — primary workbench panels
  - Elevated (`--bg-elevated`): `oklch(0.235 0.016 255)` — drawers, dialogs, command palette
  - Borders (`--border-subtle` / `--border-default`): `oklch(0.28 0.015 255)` / `oklch(0.34 0.018 255)`
- **Light Mode**:
  - Canvas (`--bg-canvas`): `oklch(0.968 0.004 255)` — cool mist paper
  - Sidebar (`--bg-sidebar`): `oklch(0.945 0.006 255)` — subtle recessed rail
  - Surface (`--bg-surface`): `oklch(0.992 0.002 255)` — crisp instrument panel
  - Elevated (`--bg-elevated`): `oklch(0.996 0.002 255)` — drawers & overlays

### Accent & Interactive (10% Brand Tech Blue)
- **Primary Button Fill (`--brand-primary`)**: `oklch(0.54 0.21 258)` — WCAG AA `>= 4.5:1` contrast with `--brand-on-primary` (`oklch(0.99 0.003 255)`).
- **Tech Blue Accent (`--brand-accent`)**: `oklch(0.62 0.19 257)` (`#4285F4` perceptual equivalent) — reserved for focus rings (`>= 3:1`), scan arc gauge, progress tracks, and active icons.

### Typography & Text Hierarchy (30% Inks)
- Primary Ink (`--ink-primary`): `oklch(0.935 0.008 255)` (Dark) / `oklch(0.195 0.018 255)` (Light)
- Secondary Ink (`--ink-secondary`): `oklch(0.775 0.012 255)` (Dark) / `oklch(0.41 0.018 255)` (Light)
- Muted Ink (`--ink-muted`): `oklch(0.64 0.014 255)` (Dark) / `oklch(0.53 0.016 255)` (Light)

### Functional & L1–L4 Risk States
- **L1 Safe (`--risk-l1-*`)**: Emerald green hue `152` — default selectable, verified cache/logs.
- **L2 Optional (`--risk-l2-*`)**: Tech blue hue `245` — unchecked by default, rebuildable developer/browser caches.
- **L3 High Risk (`--risk-l3-*`)**: Amber hue `68` — explicit detail review + AlertDialog confirmation required.
- **L4 Protected (`--risk-l4-*`)**: Crimson/slate lock hue `24` — permanently disabled checkbox with inline protection rationale.

---

## 3. Typography Rules

- **UI Sans (`--font-sans`)**: `'PingFang SC', 'Microsoft YaHei UI', 'SF Pro Text', 'Segoe UI Variable', -apple-system, BlinkMacSystemFont, sans-serif`
- **Instrument Mono (`--font-mono`)**: `'JetBrains Mono', 'SF Mono', 'Cascadia Mono', ui-monospace, monospace` — used strictly for file paths, rule IDs, hashes, CLI references, and byte figures where monospace alignment helps.
- **Hard Rules**:
  - Unitless line-height (`1.5` body, `1.1` hero KPIs).
  - Body/table text `< 18px` uses weight `>= 400`.
  - `font-variant-numeric: tabular-nums` mandatory on all byte counters, percentages, file counts, and timers.
  - `font-synthesis: none` globally; `text-wrap: balance` on headings; `text-wrap: pretty` on descriptions.

---

## 4. Component Stylings

- **Buttons**: Compact desktop height `32px–36px`, `6px–8px` radius, `scale(0.97)` on `:active` (`100ms ease-out`), explicit action-verb labels (`开始智能扫描`, `移入隔离区`, `彻底清空`).
- **Containers**: Layered via spacing and subtle background luminance steps + 1px hairline border; **never nest cards inside cards**.
- **Navigation**: Collapsible left rail (`220px` expanded / `64px` collapsed) organized into 4 functional groups with a single-instance sliding active indicator (`transform: translateY(...)`).
- **Overlays**:
  - Detail inspection -> Right `Drawer` (`380px`, `overscroll-behavior: contain`)
  - High-risk / irreversible confirmation -> `AlertDialog` (`reka-ui`)
  - Quarantine undo feedback -> `Snackbar` with real restore action
  - Permission / running-app blockers -> persistent `Inline Alert`

---

## 5. Layout Principles & Concentric Radius

- **Window Bounds**: Default `1100 × 740px`, minimum `900 × 600px`, `overflow-x: clip`.
- **Concentric Radius Formula**: $R_{\text{outer}} = R_{\text{inner}} + P + B$:
  - Inner control/row (`--radius-sm: 6px`) inside `8px` padded rail/container -> `--radius-xl: 14px` outer container.
  - Standalone workbench panels (`padding >= 16px`) -> `--radius-lg: 12px`; inputs/buttons -> `--radius-md: 8px` or `--radius-sm: 6px`.
- **Virtualization**: File lists use `@tanstack/vue-virtual` for 60FPS scrolling across tens of thousands of entries.

---

## 6. Design System Notes & Anti-AI-Slop Floor

- Strictly compositor-only animations (`transform`, `opacity`); zero `transition: all`; zero `width/height/top/left` transitions.
- Immediate `:focus-visible` ring (`>= 3:1`, zero delay).
- Mandatory `@media (prefers-reduced-motion: reduce)` instant state transitions.
- Forbidden: eyebrow pill labels above headings, uppercase wide-tracked micro-labels (`letter-spacing > 0.03em`), middle-dot metadata chains (`A · B · C`), arrows inside button labels, Emoji UI icons, fake browser/window chrome dots, or fabricated metrics.
