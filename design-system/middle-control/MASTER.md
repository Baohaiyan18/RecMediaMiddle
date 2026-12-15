# Middle Control — Unified Design Language (`MASTER.md`)

> Single Source of Truth for UI/UX across **Middle Control Desktop** (`desktop/src/`) and **Middle Control Pro Prototype** (`Middle-Control-Pro.html`).  
> Synthesized using `ui-ux-pro-max`, `unslop`, `gsap-performance`, and `karpathy-guidelines`.

---

## 1. Design Direction (Unslop 5-Line Brief)

- **Product:** A Windows desktop live-production control surface for studio operators managing Blackmagic/IP cameras, gimbals, VISCA/Canon XC controllers, ATEM switchers, multiview, and synced multi-deck recording.
- **Character:** `exact, quiet, broadcast-grade` — built for multi-hour control-room shifts without visual fatigue.
- **World:** Broadcast engineering rack & control-room instruments — anodized dark graphite hardware, hairline panel seams, crisp tabular telemetry, and unmistakable physical tally lamps.
- **Moments:**
  1. **Live / Multi View & Tally Frames** — the video feeds and their crisp PGM (red) / PVW (green) tally indicators carry the primary visual energy.
  2. **Active Camera & Motion Telemetry** — high-contrast tabular readouts (Shutter, Iris, WB, Pan/Tilt/Roll/Zoom) and the 15-camera ID matrix.
- **Signature:** A restrained **3px RecMedia crimson active indicator bar** (`--accent`) + **live broadcast tally/REC status dots** (`PGM` red, `PVW` green) on quiet dark graphite or light studio-paper surfaces, paired with the official **RecMedia** light/dark wordmark.

---

## 2. Color System (Graphite Neutral Ramp + Broadcast Semantics)

All colors MUST be consumed via CSS custom properties — no raw hex values in components or ad-hoc alpha hacks (`#ffffff0c`, `#0003`).

### Surface & Neutral Ramp (4 Surface Steps)

| Token | Value | Role |
| :--- | :--- | :--- |
| `--bg-canvas` | `#14161a` | App frame, sidebar rail, playout backdrop |
| `--bg-surface` | `#1c1e24` | Main workspace pane, primary panels |
| `--bg-elevated` | `#24272f` | Cards, fieldsets, multiview tiles, dialogs |
| `--bg-control` | `#2c303a` | Inputs, selects, secondary buttons, segmented track |
| `--bg-control-hover` | `#353a46` | Hover state for interactive controls |
| `--bg-control-active` | `#22262e` | Pressed state for interactive controls |
| `--bg-video` | `#0d0e12` | Video canvas / no-signal well |

### Borders (Quiet Hairlines)

| Token | Value | Role |
| :--- | :--- | :--- |
| `--border-subtle` | `rgba(255, 255, 255, 0.08)` | Default card, panel, table row, and sidebar seams |
| `--border-default` | `rgba(255, 255, 255, 0.14)` | Inputs, buttons, fieldsets, inactive tiles |
| `--border-strong` | `rgba(255, 255, 255, 0.24)` | Dialogs, hovered controls |

### Text Roles (Strictly 3 Tiers — Replaces 6 Ad-Hoc Grays)

| Token | Value | Contrast on `--bg-elevated` | Role |
| :--- | :--- | :--- | :--- |
| `--text-primary` | `#f3f4f6` | ~13.5:1 | Headings, active values, primary labels |
| `--text-secondary` | `#b8bcc7` | ~8.1:1 | Body copy, readbacks, secondary labels, icons |
| `--text-muted` | `#858a98` | ~4.6:1 | Captions, hints, section headers, inactive tags |

### Brand Accent & Broadcast Semantic Tokens (RecMedia Brand Sync)

| Token | Dark Value | Light Value | Role |
| :--- | :--- | :--- | :--- |
| `--accent` | `#cf2435` | `#bf1e2e` | RecMedia brand crimson — primary CTA, active nav bar, selected Camera ID / preset (`≥5.0:1` with `--on-accent: #ffffff`) |
| `--accent-hover` | `#b51d2c` | `#9e1724` | Primary CTA hover |
| `--accent-soft` | `rgba(207, 36, 53, 0.18)` | `rgba(191, 30, 46, 0.10)` | Soft selection / active card tint |
| `--on-accent` | `#ffffff` | `#ffffff` | Text/icon color on `--accent` |
| `--tally-pgm` | `#ef4444` | `#dc2626` | ATEM Program tally, REC live indicator, destructive actions |
| `--tally-pvw` | `#22c55e` | `#16a34a` | ATEM Preview tally, healthy/connected status |
| `--status-warn` | `#f59e0b` | `#b45309` | Stale telemetry, unverified/degraded warnings |
| `--status-info` | `#60a5fa` | `#1d4ed8` | Network probe / readback info notices |
| `--ring` | `#f26b78` | `#bf1e2e` | `:focus-visible` keyboard focus outline (`2px solid var(--ring)`, `outline-offset: 2px`) |

### Light Theme Surface & Text Ramp (`[data-theme="light"]`)

| Token | Value | Role |
| :--- | :--- | :--- |
| `--bg-canvas` | `#eceef2` | Sidebar rail, header bar, app frame |
| `--bg-surface` | `#f4f5f7` | Main workspace pane |
| `--bg-elevated` | `#ffffff` | Cards, fieldsets, multiview tiles, dialogs |
| `--bg-control` | `#f1f3f6` | Inputs, selects, secondary buttons, segmented track |
| `--bg-control-hover` | `#e5e8ee` | Hover state for interactive controls |
| `--bg-control-active` | `#dce0e8` | Pressed state for interactive controls |
| `--bg-video` | `#0d0e12` | Video canvas / no-signal well (always dark for true video contrast) |
| `--border-subtle` | `rgba(17, 19, 24, 0.08)` | Default card, panel, table row, and sidebar seams |
| `--border-default` | `rgba(17, 19, 24, 0.14)` | Inputs, buttons, fieldsets, inactive tiles |
| `--border-strong` | `rgba(17, 19, 24, 0.24)` | Dialogs, hovered controls |
| `--text-primary` | `#111318` | Headings, active values, primary labels (~17:1 on white) |
| `--text-secondary` | `#4b5162` | Body copy, readbacks, secondary labels, icons (~7.6:1 on white) |
| `--text-muted` | `#6b7280` | Captions, hints, section headers, inactive tags (~4.8:1 on white) |

**Strict Rules:**
- Remove multi-hue background gradients (`linear-gradient(150deg, ...)`) and skeuomorphic radial gradients (`.dial`).
- No colored box-shadow glows on buttons, cards, or pills. Depth comes strictly from the 4 surface steps and hairline borders.
- Tally red (`--tally-pgm`) and green (`--tally-pvw`) are reserved for real broadcast state (PGM/PVW/REC/Online/Error), never decorative chrome.

---

## 3. Typography & Telemetry Rules

```css
:root {
  --font-sans: "Segoe UI Variable Text", "Segoe UI", system-ui, -apple-system, sans-serif;
  --font-mono: "Cascadia Mono", "Consolas", ui-monospace, monospace;
}
```

| Role | Size | Weight | Line-Height | Usage |
| :--- | :--- | :--- | :--- | :--- |
| Page Title (`h1`) | `22px` | `600` | `28px` | Left-aligned section title (replaces centered `24px` / `30px` mismatch) |
| Section / Card Heading (`h2`, `legend`) | `15px` | `600` | `20px` | Card headers, fieldset legends, modal titles |
| Telemetry Value | `18px` | `600` | `24px` | Shutter, Iris, WB, Pan/Tilt/Zoom values (`tabular-nums`) |
| Body / Control | `14px` | `400` / `500` | `20px` | Buttons, inputs, table cells, nav items |
| Secondary / Caption | `12px` | `400` / `500` | `16px` | Labels, readbacks, badges, table headers |

**Rules:**
- Apply `font-variant-numeric: tabular-nums` on **all** numeric telemetry: `.values`, `.motion`, `.ids`, `.slots`, `.tile output`, `.recorder`, and all `table` cells.
- Apply `font-family: var(--font-mono)` on IP addresses, serial numbers, ports, timecodes (`HH:MM:SS`), and camera ID chips.
- Use sentence case everywhere — no wide-tracked `ALL CAPS` chrome labels except standard broadcast abbreviations (`CAM`, `PGM`, `PVW`, `REC`, `WB`, `ATEM`, `VISCA`, `TCP`, `IP`).

---

## 4. Spacing, Layout & Radius Scale (Strict 4px Grid)

### Spacing Tokens
- `--space-1: 4px` (tight control gaps, segmented padding)
- `--space-2: 8px` (icon-to-label gap, inline button groups, compact stack)
- `--space-3: 12px` (form field gap, inner card grid gap)
- `--space-4: 16px` (standard card/panel padding, section grid gap)
- `--space-5: 20px` (dialog padding, major card padding)
- `--space-6: 24px` (workspace edge padding, vertical section separation)

### Layout Dimensions (Normalized to 4px Grid)
- Sidebar expanded: `248px` (replaces `261px` and `242px`)
- Sidebar collapsed: `52px` (replaces `49px`)
- Nav item height: `36px` with `4px` vertical gap; icon box fixed `20px` wide
- Standard button/input height: `36px` (compact table/tile actions: `32px`; primary transport/stepper buttons: `40px`)
- Main content max-width: `1120px` centered with `24px` horizontal padding (collapsing to `16px` below `970px`)

### Radius Scale (4 Steps Only — Replaces 6 Ad-Hoc Radii)
- `--radius-sm: 4px` — badges, chips, active bar, segmented inner items
- `--radius-md: 6px` — buttons, inputs, selects, camera ID keys
- `--radius-lg: 8px` — cards, fieldsets, multiview tiles, preset pads
- `--radius-xl: 12px` — modal dialogs

---

## 5. Component Standards

1. **Buttons (3 Clear Variants):**
   - **Primary** (`.primary` / `.btn-primary`): `--accent` background, `#ffffff` text, `--accent-hover` on hover. Used once per action bar (e.g., `Gửi WB`, `Lưu`, `Áp dụng`).
   - **Secondary** (`.secondary` / default `button`): `--bg-control` background, `--border-default` hairline, `--text-primary` text. (Fixes undefined `.secondary` class in JSX.)
   - **Danger / Record** (`.danger` / `.rec-trigger`): `--tally-pgm-soft` background + `--tally-pgm` border/dot when armed/recording.
2. **Cards & Fieldsets:**
   - Unified surface `--bg-elevated`, `1px solid var(--border-subtle)`, `--radius-lg`, `--space-4` padding.
   - Nested wells (e.g., `.network-check`, `.discovery > div`) step down to `--bg-surface` with `--radius-md` and `--space-3` padding.
3. **Multiview Tiles (`.tile`):**
   - Surface `--bg-elevated`, `1px solid var(--border-default)`, `--radius-lg`, `overflow: hidden`.
   - Tally state: `2px solid var(--tally-pgm)` (PGM) or `2px solid var(--tally-pvw)` (PVW) — no glow.
4. **Icons:**
   - Standardize icon box to `16px` glyph in a `20px × 20px` flex/grid container, inheriting `--text-secondary` (or `--text-primary` when active).
   - Replace raw Unicode geometric placeholders (`■`, `●`) with CSS status indicators or consistent SVG/glyph icons.
5. **Motion (`gsap-performance` + CSS):**
   - Micro-transitions on hover/active/border: `150ms cubic-bezier(0.2, 0, 0, 1)` on `background-color`, `border-color`, `color`, `opacity` only (never `transition: all`, never animating `width`/`height`).
   - Always include `@media (prefers-reduced-motion: reduce)` disabling transitions/animations.
   - If GSAP is added later for panel/multiview layout flips, use `gsap-react` (`useGSAP`) + GPU transforms only.

---

## 6. Reference `:root` Token Block (Ready to Drop Into `desktop/src/style.css` & `Middle-Control-Pro.html`)

```css
:root {
  color-scheme: dark;

  /* Typography */
  --font-sans: "Segoe UI Variable Text", "Segoe UI", system-ui, -apple-system, sans-serif;
  --font-mono: "Cascadia Mono", "Consolas", ui-monospace, monospace;

  /* Surfaces */
  --bg-canvas: #14161a;
  --bg-surface: #1c1e24;
  --bg-elevated: #24272f;
  --bg-control: #2c303a;
  --bg-control-hover: #353a46;
  --bg-control-active: #22262e;
  --bg-video: #0d0e12;

  /* Borders */
  --border-subtle: rgba(255, 255, 255, 0.08);
  --border-default: rgba(255, 255, 255, 0.14);
  --border-strong: rgba(255, 255, 255, 0.24);

  /* Text */
  --text-primary: #f3f4f6;
  --text-secondary: #b8bcc7;
  --text-muted: #858a98;

  /* Accent & Broadcast Semantics (RecMedia Brand) */
  --accent: #cf2435;
  --accent-hover: #b51d2c;
  --accent-soft: rgba(207, 36, 53, 0.18);
  --on-accent: #ffffff;
  --tally-pgm: #ef4444;
  --tally-pgm-soft: rgba(239, 68, 68, 0.16);
  --tally-pvw: #22c55e;
  --tally-pvw-soft: rgba(34, 197, 94, 0.16);
  --status-warn: #f59e0b;
  --status-warn-soft: rgba(245, 158, 11, 0.16);
  --status-info: #60a5fa;
  --ring: #f26b78;

  /* Spacing & Radii */
  --space-1: 4px;
  --space-2: 8px;
  --space-3: 12px;
  --space-4: 16px;
  --space-5: 20px;
  --space-6: 24px;
  --radius-sm: 4px;
  --radius-md: 6px;
  --radius-lg: 8px;
  --radius-xl: 12px;

  /* Motion */
  --ease-out: cubic-bezier(0.2, 0, 0, 1);
  --dur-fast: 150ms;
}
```
