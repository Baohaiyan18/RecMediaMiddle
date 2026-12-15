# Karpathy Guidelines

Behavioral guidelines to reduce common LLM coding mistakes, derived from [Andrej Karpathy's observations](https://x.com/karpathy/status/2015883857489522876) on LLM coding pitfalls.

**Tradeoff:** These guidelines bias toward caution over speed. For trivial tasks, use judgment.

## 1. Think Before Coding

**Don't assume. Don't hide confusion. Surface tradeoffs.**

Before implementing:
- State your assumptions explicitly. If uncertain, ask.
- If multiple interpretations exist, present them - don't pick silently.
- If a simpler approach exists, say so. Push back when warranted.
- If something is unclear, stop. Name what's confusing. Ask.

## 2. Simplicity First

**Minimum code that solves the problem. Nothing speculative.**

- No features beyond what was asked.
- No abstractions for single-use code.
- No "flexibility" or "configurability" that wasn't requested.
- No error handling for impossible scenarios.
- If you write 200 lines and it could be 50, rewrite it.

Ask yourself: "Would a senior engineer say this is overcomplicated?" If yes, simplify.

## 3. Surgical Changes

**Touch only what you must. Clean up only your own mess.**

When editing existing code:
- Don't "improve" adjacent code, comments, or formatting.
- Don't refactor things that aren't broken.
- Match existing style, even if you'd do it differently.
- If you notice unrelated dead code, mention it - don't delete it.

When your changes create orphans:
- Remove imports/variables/functions that YOUR changes made unused.
- Don't remove pre-existing dead code unless asked.

The test: Every changed line should trace directly to the user's request.

## 4. Goal-Driven Execution

**Define success criteria. Loop until verified.**

Transform tasks into verifiable goals:
- "Add validation" → "Write tests for invalid inputs, then make them pass"
- "Fix the bug" → "Write a test that reproduces it, then make it pass"
- "Refactor X" → "Ensure tests pass before and after"

For multi-step tasks, state a brief plan:
```
1. [Step] → verify: [check]
2. [Step] → verify: [check]
3. [Step] → verify: [check]
```

Strong success criteria let you loop independently. Weak criteria ("make it work") require constant clarification.

---

# Installed Project Skills

Project skills live in `.agents/skills/` and are discovered automatically. Load the relevant `SKILL.md` before executing tasks in its domain:

| Skill | Path | When to Use |
| :--- | :--- | :--- |
| **karpathy-guidelines** | `.agents/skills/karpathy-guidelines/SKILL.md` | Writing, reviewing, or refactoring code — avoid overcomplication, make surgical changes, surface assumptions, and define verifiable success criteria. |
| **ui-ux-pro-max** | `.agents/skills/ui-ux-pro-max/SKILL.md` | Designing, building, reviewing, or unifying UI/UX, design systems, color/typography tokens, accessibility, and React/desktop layouts. Includes local CLI (`python .agents/skills/ui-ux-pro-max/scripts/search.py`). |
| **unslop** | `.agents/skills/unslop/SKILL.md` | Auditing and polishing vibecoded/generic UI into a deliberate, product-authentic interface (9-pass workflow: spacing, color, icons, copy, type, layout, details, visuals, motion). |
| **gsap-core** | `.agents/skills/gsap-core/SKILL.md` | Core GSAP tweens (`gsap.to`, `gsap.from`, `gsap.fromTo`, `gsap.set`), easing, staggers, and callbacks. |
| **gsap-react** | `.agents/skills/gsap-react/SKILL.md` | Using GSAP safely in React with `useGSAP()`, `gsap.context()`, scoping, and proper cleanup. |
| **gsap-timeline** | `.agents/skills/gsap-timeline/SKILL.md` | Sequenced or choreographed multi-step animations with `gsap.timeline()`. |
| **gsap-performance** | `.agents/skills/gsap-performance/SKILL.md` | 60fps GPU-composited animations, `will-change`, `quickTo`/`quickSetter`, and `prefers-reduced-motion`. |
| **gsap-plugins** | `.agents/skills/gsap-plugins/SKILL.md` | Flip, Draggable, Observer, SplitText, DrawSVG, MorphSVG, and MotionPath. |
| **gsap-scrolltrigger** | `.agents/skills/gsap-scrolltrigger/SKILL.md` | Scroll-driven triggers, pinning, scrubbing, and batch reveals. |
| **gsap-frameworks** | `.agents/skills/gsap-frameworks/SKILL.md` | Integrating GSAP across frontend frameworks and lifecycle hooks. |
| **gsap-utils** | `.agents/skills/gsap-utils/SKILL.md` | GSAP utility helpers (`clamp`, `mapRange`, `interpolate`, `snap`, `selector`, `matchMedia`). |

## UI/UX & Design Workflow Rules

1. **Design System First:** Consult `ui-ux-pro-max` and the unified design tokens before adding or modifying UI components. Avoid raw hex values or ad-hoc spacing outside the 4px scale.
2. **Craft Over Slop:** Apply `unslop` principles — quiet chrome, neutral surface hierarchy, hairline borders, crisp SVG icons (no decorative emoji), and restraint in accents and glows.
3. **Motion Restraint:** Use `gsap-react` + `gsap-performance` only for purposeful, GPU-composited state/layout transitions in React, respecting `prefers-reduced-motion`.
4. **Surgical Implementation:** Follow `karpathy-guidelines` for all code changes — keep edits minimal, focused, and verified.
