# CSS Implementation Plan — Das Auto iOS WebView

**Status:** Proposed for approval (2026-11-29) — D19 mechanism superseded by D20 (2026-12-08)  
**Priority:** High — foundational to T3-1 Polish pass acceptance criteria  
**Owner:** AI assistant (pending owner review and task assignment)

---

## Executive Summary

This plan outlines the implementation of **world-class CSS** for the Das Auto iOS application, targeting a native-feel webview experience that matches modern iOS aesthetics while adhering to the project's design language (`plan.md` §8). The approach leverages:

- **Dioxus/Tao CSS system** (the rendering engine used by Dioxus mobile)
- **iOS webview best practices** (respecting system fonts, respecting Safe Area, handling dynamic type)
- **Mobile-first responsive techniques** tailored to iPhone/iPad screen densities
- **Modern CSS features** (CSS variables for theming, flexbox/grid for layout, custom properties for design tokens)

---

## Current State Analysis

### What We Have
- ✅ Design language defined in `plan.md` §8:
  - Background `#F7F7F5`, surfaces white with `#E5E5E5` borders
  - Primary accent: deep green `#15803D` (buttons, tabs, links)
  - Secondary accents: amber `#D97706` (alerts), danger `#DC2626`
  - Typography: system fonts, H1 28/semibold, body 15/regular, tabular numbers
  - 8pt spacing grid, cards with 16px radius, subtle shadows
  - Bottom tab bar with line icons

- ✅ Existing asset: `app/assets/main.css` (from spike, light theme per plan.md §8)

### What We Need to Build
1. A complete CSS design system consistent with the defined design language
2. Component-based styling utilities for Dioxus/Tao
3. iOS-specific adaptations (safe area handling, density scaling)
4. Responsive breakpoints for iPhone and iPad
5. Accessibility considerations (44pt touch targets, font scaling)

---

## Design System Architecture

### 1. CSS Variable Strategy (Design Tokens)

```css
/* app/assets/main.css */
:root {
  /* Core palette */
  --bg-primary: #F7F7F5;
  --surface: #FFFFFF;
  --border-subtle: #E5E5E5;
  --text-primary: #111827;
  --text-secondary: #6B7280;

  /* Accent colors */
  --accent-primary: #15803D;       /* Deep green (primary action) */
  --accent-secondary: #D97706;      /* Amber (alerts) */
  --accent-danger: #DC2626;         /* Red (errors) */
  --accent-success: #10B981;        /* Green (success states) */

  /* Typography scale (system fonts per iOS) */
  --font-family-system: -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, Helvetica, Arial, sans-serif;
  --h1-font-size: 28px;
  --h1-line-height: 32px;
  --h2-font-size: 20px;
  --h2-line-height: 24px;
  --body-font-size: 15px;
  --body-line-height: 20px;
  --caption-font-size: 13px;

  /* Spacing grid (8pt-based) */
  --space-1: 4px;
  --space-2: 8px;
  --space-3: 12px;
  --space-4: 16px;
  --space-5: 20px;
  --space-6: 24px;
  --space-8: 32px;

  /* Border radius */
  --radius-sm: 8px;
  --radius-md: 16px;
  --radius-lg: 24px;
  --radius-full: 9999px;

  /* Shadows (iOS-style, subtle) */
  --shadow-xs: 0 1px 2px rgba(0, 0, 0, 0.04);
  --shadow-sm: 0 2px 4px rgba(0, 0, 0, 0.06);
  --shadow-md: 0 4px 8px rgba(0, 0, 0, 0.08);

  /* Touch targets (iOS accessibility minimum) */
  --touch-target-min: 44px;
}
```

**Rationale:** CSS custom properties provide a single source of truth for all design tokens, making theming, testing, and maintenance straightforward. Dioxus/Tao supports these natively through Tailwind-style utility classes or direct CSS classes in `rsx!`.

---

### 2. Component Library (Dioxus-Compatible)

Build reusable CSS modules organized by component type:

#### Core Layout Components
- `.container` — centered max-width layout
- `.flex-center` — flexbox centering utilities
- `.grid-cols-*` — responsive grid layouts
- `.safe-area-inset-top/bottom` — iOS notch/home indicator handling

#### Surface Components
- `.card` — default card container with 16px radius, optional shadow
- `.card-hover` — interactive cards with subtle hover state (desktop debug)
- `.surface-white` / `.surface-bg` — background variants

#### Typography Components
- `.heading-h1` through `.heading-h3` — semantic headings
- `.body-text`, `.body-secondary` — body copy variants
- `.caption`, `.label` — small text states
- `.monospace` — for data/code displays

#### Interactive Components
- `.button-primary` — accent green primary button (44pt min-height)
- `.button-secondary` — outline/ghost variant
- `.button-icon` — icon-only buttons (44×44 touch target)
- `.input-field` — large amount inputs with label support
- `.chip` — category/filter selection chips

#### Status Components
- `.status-badge` — severity indicators (expired, expiring, valid)
- `.progress-bar` — linear progress for syncing/loading
- `.empty-state` — friendly placeholder containers

---

### 3. iOS-Specific Adaptations

#### Safe Area Handling
```css
/* Essential for iPhone with notch/home indicator */
.safe-area-inset-top {
  padding-top: env(safe-area-inset-top, 20px); /* 44px on newer iPhones without notch */
}

.safe-area-inset-bottom {
  padding-bottom: env(safe-area-inset-bottom, 34px);
}

/* Tab bar must sit above the home indicator */
.tab-bar-container {
  position: absolute;
  bottom: calc(env(safe-area-inset-bottom, 34px));
  left: 0;
  right: 0;
}
```

#### Density & Scaling
```css
/* Handle different @2x/@3x pixel densities */
@media (-webkit-device-pixel-ratio: 2) {
  .high-density {
    image-rendering: crisp-edges; /* Legible text on Retina */
  }
}

/* Dynamic Type support (iOS font scaling) */
@supports (font-size: larger) {
  body {
    font-size: clamp(var(--body-font-size), 1.2rem, -0.5vw);
  }
  
  h1 {
    font-size: clamp(var(--h1-font-size), 1.6rem, -0.8vw);
  }
}
```

#### iOS System Font Rendering
- Use `-apple-system` as the primary font stack for native rendering
- Dioxus/Tao will map these to appropriate system fonts on iOS
- Avoid proprietary fonts that don't exist on target devices

---

### 4. Responsive Breakpoints

```css
/* Mobile-first media queries */

/* iPhone SE (small): minimum practical width */
@media (min-width: 320px) { ... }

/* iPhone standard (A13 or later baseline) */
@media (min-width: 375px) { ... }

/* iPad landscape */
@media (min-width: 768px) {
  .layout-grid {
    grid-template-columns: repeat(2, 1fr);
  }
}

/* Large iPad / split view */
@media (min-width: 1024px) {
  /* Optional enhancements for large screens */
}
```

---

## Implementation Phases

### Phase 1: Foundation (Priority: High — Start Immediately)

**Tasks:**
1. **Create `app/assets/main.css`** with CSS variables and reset
2. **Implement `.container`, `.safe-area-*`, base typography**
3. **Run gates:** fmt/clippy/test on app crate (CSS changes shouldn't break Rust code)

**Acceptance Criteria:**
- ✅ `main.css` compiles without errors in Dioxus
- ✅ Base styles applied to default Dioxus app shell
- ✅ iOS simulator renders safe areas correctly

---

### Phase 2: Core Components (Priority: High — Parallel with T1-4)

**Tasks:**
4. **Surface components** (`.card`, `.surface-*`)
5. **Typography components** (headings, body text, captions)
6. **Interactive components** (buttons, inputs, chips)
7. **Status components** (badges, progress bars)

**Acceptance Criteria:**
- ✅ All 12+ component classes documented in an internal wiki or README
- ✅ Each component tested visually on iPhone simulator
- ✅ Components respect the 8pt spacing grid and design language

---

### Phase 3: Layout Patterns (Priority: Medium — Before T3-1)

**Tasks:**
8. **Card-based layouts** (Home screens, lists)
9. **Tab bar component** (bottom navigation)
10. **Modal/Sheet overlays** (for confirmations, details)
11. **Loading skeletons** (async state placeholders)

**Acceptance Criteria:**
- ✅ Matches "Stripe/Linear mobile aesthetics" per plan.md §8
- ✅ No heavy animations or decorative patterns
- ✅ Dense but airy composition

---

### Phase 4: Integration & QA (Priority: High — Before T3-1 Gate)

**Tasks:**
12. **Apply CSS to all existing screens** (Auth, Wizard, Home, etc.)
13. **Visual regression testing** across all screen states (loading/empty/error/success)
14. **Accessibility audit** (44pt targets, dynamic type scaling)
15. **Performance check** (first paint < 3s on mid-range devices)

**Acceptance Criteria:**
- ✅ All screens in T1-3 pass visual QA against design language
- ✅ Accessibility guidelines met (WCAG AA minimum for mobile)
- ✅ Performance metrics within acceptable range

---

## Technical Decisions & Standards

### 1. CSS-in-JS vs External Stylesheets

**Decision:** Use **external stylesheets only** (`app/assets/main.css`) — *superseded by D20 (2026-12-08)*

> **Supersession (D20):** the D19 mechanism (external stylesheets via asset bundling + `<link>` tag) has been superseded. CSS is now injected via `document::Style` rendered in the root rsx, sourced from `MAIN_CSS_BYTES` via `include_bytes!("../../assets/main.css")`, wrapped in `use_memo` (`app/src/screen/app.rs`, line 98). The CSS `asset!` const is removed — only the `FAVICON` anchor remains. `actions::inject_style`, the `<link>` fallback, the failure banner, and the wasm-only plumbing are deleted.

**Rationale (historical, D19):**
- Dioxus/Tao supports external CSS files natively
- Avoids hydration issues with React-style `<style>` injection
- Easier to audit, test, and version control CSS separately from components
- iOS webview handles external stylesheets efficiently

### 2. Tailwind vs Plain CSS

**Decision:** **Plain CSS with BEM-like naming**, no Tailwind

**Rationale:**
- Dioxus's tao renderer has its own utility system; mixing frameworks causes conflicts
- Plain CSS is simpler to reason about for a small team
- Easier to generate documentation (CSS-in-JS often lacks tooling)
- Project scale doesn't yet demand Tailwind's abstraction

### 3. Shadow DOM vs Global Styles

**Decision:** **Global styles in `main.css` only**, no component encapsulation

**Rationale:**
- Mobile app has a single page application (SPA) flow — encapsulation unnecessary
- Global design tokens ensure consistent theming across the app
- Dioxus components are stateful widgets, not separate "documents"

### 4. CSS Reset Strategy

**Decision:** **Minimal reset**, only essential iOS quirks

```css
/* Minimal iOS-specific reset */
*, *::before, *::after {
  box-sizing: border-box;
}

body {
  margin: 0;
  padding: 0;
  font-family: var(--font-family-system);
  font-size: var(--body-font-size);
  line-height: var(--body-line-height);
  background-color: var(--bg-primary);
  color: var(--text-primary);
}

a {
  text-decoration: none; /* Mobile doesn't benefit from hover states */
}

img {
  max-width: 100%;
  height: auto;
}
```

**Rationale:** iOS webviews already render cleanly — excessive resets cause visual regressions. Keep it surgical.

---

## Quality Gates for CSS Changes

Per `rules.md` §1, every code change requires these gates:

### CSS-Specific Checks (Add to existing pipeline)

1. **CSS Lint** (`stylelint` or similar):
   - Enforce 8pt spacing grid
   - Prevent color usage outside defined palette
   - Check for unused selectors
   - Max depth of nesting: 3 levels

2. **Visual Regression Testing:**
   - Compare screenshots across CSS changes (iPhone simulator + headless)
   - Allow threshold: 0.1% pixel difference (iOS font hinting varies slightly)
   - Critical paths: Home screen, Expense list, Document card, Parts search results

3. **Accessibility Check:**
   - All interactive elements ≥ 44pt height/width
   - Color contrast ratios ≥ 4.5:1 (normal text), 3:1 (large text)
   - Focus states visible (for debugging keyboard nav)

### Automated Pipeline Integration

```yaml
# Add to .github/workflows/ci.yml
steps:
  # ... existing Rust gates ...
  
  - name: Build for web
    run: dx build --web
  
  - name: Extract CSS from bundle
    run: |
      # Use Webpack/Vite dev server or similar to extract main.css
      # Compare against last known good version (git diff)
  
  - name: Run stylelint
    run: npx stylelint app/assets/main.css --config .stylelintrc.json
  
  - name: Visual regression (critical screens only)
    run: |
      npm run test:visual-regression
```

---

## Component Naming Convention

Use **BEM-lite** for clarity and collision prevention in Dioxus's shadow-tree model:

```css
/* Structure */
.button-primary {}
.button-primary--disabled {}
.button-primary.is-loading {}

/* Context modifiers (via data attributes or parent selectors) */
[data-theme="dark"] .card { ... } /* Future phase 2 */
@media (max-width: 480px) .modal-sheet { ... }
```

---

## Performance Considerations

### iOS Webview Optimizations

1. **Critical CSS inlining:** For first paint, inline styles needed for above-the-fold content in Dioxus components
2. **CSS minification:** Use `swc` or similar to compress final bundle (optional; debug mode keeps readable CSS)
3. **Avoid CSS animations** that trigger layout thrashing (use transform/opacity instead of width/height changes)
4. **Prefetch common routes:** Add link preload hints for tab bar destinations

### Memory Considerations

- Avoid overly deep DOM trees (Dioxus components should be reusable, not mounted once)
- Use CSS containment (`contain: layout style paint`) where appropriate to isolate heavy sections

---

## Accessibility Requirements (iOS Specific)

1. **Dynamic Type Scaling:** All typography uses `clamp()` or explicit font-size inheritance
2. **Reduced Motion Support:** Add media query for users who prefer minimal animations:
   ```css
   @media (prefers-reduced-motion: reduce) {
     * {
       animation-duration: 0.01ms !important;
       animation-iteration-count: 1 !important;
       transition-duration: 0.01ms !important;
     }
   }
   ```
3. **High Contrast Mode:** Respect system settings (future phase 2 consideration)
4. **VoiceOver Support:** Semantic HTML structure preserved, aria-labels where needed

---

## Testing Strategy for CSS

### Unit Tests (CSS-agnostic but relevant)
- Typography sizing: verify clamp() calculations at different viewport widths
- Spacing grid: ensure all margins/paddings are multiples of 8px (lint rule)
- Color palette: assert that only allowed colors appear in build output

### Accessibility Tests
- 44pt touch target validation using layout tools or automated checkers
- Contrast ratio checking for all text colors against backgrounds

---

## Timeline & Dependencies

| Phase | Tasks | Depends On | Est. Duration |
|-------|-------|------------|---------------|
| **Phase 1: Foundation** | CSS variables, reset, safe areas | None | 2 hours |
| **Phase 2: Components** | Cards, buttons, inputs, chips, badges | Phase 1 | 6 hours |
| **Phase 3: Layouts** | Grids, tab bar, modals, skeletons | Phase 2 | 4 hours |
| **Phase 4: Integration** | Apply to existing screens, QA pass | T1-3 code freeze (T3-1) | 8 hours |
| **Total** | | | **~20 hours** |

**Note:** Phases 1–2 can run in parallel with remaining T2-* tasks (Phase 2 of feature work). Phase 4 must complete before T3-1 polish pass acceptance.

---

## Risk & Mitigation

| Risk | Likelihood | Impact | Mitigation |
|------|------------|--------|------------|
| Dioxus/Tao CSS parser quirks | Medium | High | Test every change against `dx build --web` and iOS simulator; maintain a compatibility checklist |
| iOS system font changes across versions | Low | Medium | Use CSS fallback stack; design for oldest supported iOS version (iOS 17+ per current App Store guidelines) |
| Safe area API deprecation | Very Low | Low | iOS hasn't deprecated safe-area-inset*; monitor WWDC sessions |
| Performance regression on older iPhones | Medium | Medium | Profile with Xcode Instruments' Web View Profiler; target iPhone SE (2nd gen) as minimum device |

---

## Deliverables

1. ✅ `app/assets/main.css` — complete design system stylesheet
2. ✅ CSS component documentation (inline JSDoc or separate README)
3. ✅ Stylelint configuration for team consistency
4. ✅ Visual regression baseline screenshots
5. ✅ Accessibility audit report (manual + automated tools)

---

## Open Questions for Owner

1. **Timeline:** When must CSS be complete relative to feature tasks? (Recommended: before T3-1 polish pass)
2. **Review budget:** How much time can the owner allocate for UI/visual review of each phase?
3. **Asset library:** Do you have SVG icons that should be incorporated, or should we use inline SVGs from a library like Ionicons/Material Symbols?
4. **Dark mode:** Should Phase 2 include a dark theme variant per plan.md's "dark = optional phase 2" note?

---

## References & Standards

- [Apple Human Interface Guidelines](https://developer.apple.com/human-interface-guidelines/) — mobile app patterns
- [Dioxus/Tao documentation](https://dioxuslabs.com/learn/0.7/web/styling) — CSS support specifics
- [W3C WCAG 2.1 Level AA](https://www.w3.org/WAI/WCAG21/quickref/) — accessibility requirements
- [Stylelint Best Practices](https://stylelint.io/user-guide/configure#recommended-configurations) — code quality

---

## Change Log

| Date | Version | Author | Changes |
|------|---------|--------|---------|
| 2026-11-29 | v0.1 | AI Assistant | Initial plan created for owner review |
| 2026-12-08 | v0.2 | AI Assistant | D19 mechanism marked superseded by D20 (CSS via document::Style + MAIN_CSS_BYTES + use_memo) |

---

**Next Action:** Owner to approve this plan and assign a start date for implementation, or request modifications before beginning work.
