# Project Instructions (GEMINI.md)

This workspace uses a shared set of engineering guidelines and project-scoped skills stored in `.agents/skills/`. Follow `AGENTS.md` (Karpathy Guidelines) on every task, and activate the relevant skill(s) below before writing or modifying UI, motion, or application code.

## Core Engineering Rules

- Follow all principles in [AGENTS.md](./AGENTS.md) (`karpathy-guidelines`):
  1. **Think Before Coding** — state assumptions, surface tradeoffs, and clarify ambiguity before implementing.
  2. **Simplicity First** — write the minimum code needed; no speculative abstractions.
  3. **Surgical Changes** — touch only what is necessary; preserve existing working behavior.
  4. **Goal-Driven Execution** — define verifiable checks and confirm they pass.

## Declared Project Skills (`.agents/skills/`)

### 1. Engineering Discipline
- **`karpathy-guidelines`** (`.agents/skills/karpathy-guidelines/SKILL.md`)
  - Use when writing, reviewing, or refactoring any code in `desktop/src/`, `desktop/src-tauri/`, or scripts.

### 2. UI/UX & Design System
- **`ui-ux-pro-max`** (`.agents/skills/ui-ux-pro-max/SKILL.md`)
  - Use when designing, auditing, or building UI, design tokens, typography, color contrast, accessibility, and React/desktop interfaces.
  - Local search tool:
    ```bash
    python .agents/skills/ui-ux-pro-max/scripts/search.py "<query>" --domain <domain>
    ```
- **`unslop`** (`.agents/skills/unslop/SKILL.md`)
  - Use when reviewing, cleaning up, or unifying interfaces to remove AI-generated visual clutter (excessive glows, inconsistent spacing, emoji-as-icons, noisy gradients) and establish a cohesive, product-authentic design language.

### 3. Motion & Animation (GSAP)
Load only the GSAP skill(s) matching the task:
- **`gsap-core`** (`.agents/skills/gsap-core/SKILL.md`) — tweens, eases, staggers, callbacks.
- **`gsap-react`** (`.agents/skills/gsap-react/SKILL.md`) — `useGSAP()`, `gsap.context()`, cleanup in React components.
- **`gsap-timeline`** (`.agents/skills/gsap-timeline/SKILL.md`) — choreographed multi-step sequences.
- **`gsap-performance`** (`.agents/skills/gsap-performance/SKILL.md`) — GPU-composited transforms, `quickTo`, reduced-motion compliance.
- **`gsap-plugins`** (`.agents/skills/gsap-plugins/SKILL.md`) — Flip, Draggable, Observer, SplitText, etc.
- **`gsap-scrolltrigger`** (`.agents/skills/gsap-scrolltrigger/SKILL.md`) — scroll-linked animations and pinning.
- **`gsap-frameworks`** (`.agents/skills/gsap-frameworks/SKILL.md`) — framework lifecycle integration.
- **`gsap-utils`** (`.agents/skills/gsap-utils/SKILL.md`) — `clamp`, `mapRange`, `snap`, `matchMedia`.

## Design Language Enforcement

- **Master Design System:** Always read and follow [design-system/middle-control/MASTER.md](./design-system/middle-control/MASTER.md) before modifying UI or styles.
- Maintain **one unified design language** across the entire application (`desktop/src/` and `Middle-Control-Pro.html`).
- All colors, surfaces, borders, radii, spacing (4px grid), and typography must come from semantic CSS custom properties (`:root` design tokens) — avoid hard-coded hex values or ad-hoc spacing inside components.
- Prefer quiet broadcast/studio-grade neutral surfaces with restrained semantic accents (tally red/green, focus/active accent, muted telemetry), crisp SVG icons (no decorative emoji), and WCAG-compliant contrast.
