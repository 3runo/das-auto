# Das Auto — CSS Usage Guide

This document explains how to use the CSS design system defined in `main.css` when working with Dioxus.

## Table of Contents

1. [Getting Started](#getting-started)
2. [Component Reference](#component-reference)
3. [Typography](#typography)
4. [Colors & Palette](#colors--palette)
5. [Spacing Grid](#spacing-grid)
6. [Dioxus Integration Examples](#dioxus-integration-examples)
7. [Best Practices](#best-practices)

---

## Getting Started

### In Dioxus rsx

When writing Dioxus components, add CSS classes to elements:

```rust
// Button primary example
rsx! {
  button {
    class: "button-primary",
    onclick: move |_| alert("clicked"),
    "Salvar Gasto"
  }
}
```

### Class Names

All classes follow **kebab-case** (BEM-lite):

- ✅ `.card`, `.button-primary`, `.input-field`
- ❌ `Card`, `ButtonPrimary`, `cardClassName`

---

## Component Reference

### Layout Components

| Class | Description | Example |
| ------- | ------------- | --------- |
| `.container` | Centered max-width layout (mobile-first) | Wraps page content |
| `.safe-area-inset-top` | Adds padding for iOS notch | Top of screen |
| `.safe-area-inset-bottom` | Space for home indicator | Bottom navigation |

### Surface Components

| Class | Description | Example |
| ------- | ------------- | --------- |
| `.card` | Default card with 16px radius, border | `<div class="card">...</div>` |
| `.card-elevated` | Card with subtle shadow | List items |
| `.card-bordered` | Border only (no shadow) | Alternating rows |

### Typography

| Class | Font Size | Weight | Use Case |
| ------- | ----------- | -------- | ---------- |
| `h1` | 28px | semibold | Page titles |
| `h2` | 20px | semibold | Section headings |
| `h3` | 17px | semibold | Card titles |
| `text-secondary` | 14px | regular | Body copy |
| `caption` | 13px | regular | Metadata, footers |

### Interactive Components

| Class | Minimum Height | Description |
| ------- | ---------------- | ------------- |
| `.button-primary` | 56px (comfortable) | Primary action, deep green |
| `.button-secondary` | 56px | Outline variant |
| `.button-icon` | 44×44px | Icon-only buttons |

### Input Components

| Class | Description | Example |
|-------|-------------|---------|
| `.input-field` | Large input (56px height) | Amount fields, text |
| `.textarea-field` | Resizable textarea | Notes, descriptions |

### Status Badges

| Class | Background | Use Case |
| ------- | ------------ | ---------- |
| `.badge-valid` | Light green (`rgba(16, 185, 129, 0.1)`) | Expired: ≤ 30 days away |
| `.badge-expiring-soon` | Light amber (`rgba(217, 119, 6, 0.12)`) | Valid but urgent |
| `.badge-expired` | Light red (`rgba(220, 38, 38, 0.12)`) | Overdue/deadlines past |

---

## Colors & Palette

### Primary Accent

```css
--accent-primary: #15803D; /* Deep green — main brand color */
```

Use for:

- Primary buttons (`.button-primary`)
- Active tab indicators
- Links
- Focus rings

### Backgrounds

| Token | Value | Use Case |
| ------- | ------- | ---------- |
| `--bg-primary` | `#F7F7F5` | Main app background |
| `--surface` | `#FFFFFF` | Cards, panels |
| `--border-subtle` | `#E5E5E5` | Card borders |

### Text Colors

| Token | Value | Use Case |
| ------- | ------- | ---------- |
| `--text-primary` | `#111827` | Headings, important text |
| `--text-secondary` | `#6B7280` | Body copy, metadata |
| `--text-tertiary` | `#9CA3AF` | Disabled states, placeholders |

---

## Spacing Grid (8pt-based)

All margins/paddings should use these values:

```css
--space-1: 4px;   /* Rare — tight spacing */
--space-2: 8px;   /* Compact gaps between items */
--space-3: 12px;  /* Half-grid (use sparingly) */
--space-4: 16px;  /* Standard card padding, buttons */
--space-5: 20px;  /* Section breaks */
--space-6: 24px;  /* Card margin on page */
```

**Rule of thumb:** Always use multiples of 8px unless there's a strong reason not to.

---

## Dioxus Integration Examples

### Example 1: Expense List Row

```rust
rsx! {
  div { class: "card card-elevated" }
  div {
    class: "d-flex justify-between items-center",
    style: r#"padding: var(--space-3);"#
  }
  div {}
}
```

### Example 2: Button with Icon

```rust
rsx! {
  button {
    class: "button-icon",
    aria_label: "Editar",
    // SVG icon goes here
  }
}
```

### Example 3: Card with Title and Content

```rust
rsx! {
  div {
    class: "card",
    style: r#"min-height: auto;"#
  }
  h3 {}
  p { color: "var(--text-secondary)" }
}
```

---

## Best Practices

### 1. Always Use CSS Variables

Never hardcode colors or spacing:

```rust
// ❌ Bad
style: r#"background: #15803D;"#

// ✅ Good
style: r#"background: var(--accent-primary);"#
```

### 2. Respect Touch Targets

All interactive elements must be at least **44×44px**. The `.button-primary` class provides `56px` (comfortable).

```rust
// ✅ Correct — uses pre-defined height
button { class: "button-primary" }

// ❌ Wrong — too small for touch
div { style: r#"height: 32px;"# } /* Below 44pt */
```

### 3. Use Card-Based Layout

For expense items, deadline rows, etc., always wrap in `.card`:

```rust
div { class: "card" } // Provides border-radius, overflow, shadow
```

### 4. Empty States Matter

Use `.empty-state` inside a card for empty lists:

```rust
div {
  class: "empty-state",
  p { "Nenhum gasto neste mês" }
}
```

### 5. Loading = Skeletons

Never show spinning loaders. Use CSS skeletons:

```rust
div {
  class: "card loading-shimmer",
  style: r#"min-height: 120px;"#
}
```

---

## Testing Your CSS Changes

Before committing any CSS changes, verify with:

```bash
# 1. Build for web
cargo build --workspace

# 2. Run web build
dx build --web

# 3. Serve and test in browser
dx serve --web

# 4. Or open public/test-css.html directly
open public/test-css.html
```

Run quality gates:

```bash
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test --workspace
```

---

## Next Steps

To implement a specific screen (e.g., Home, Expenses):

1. Create Dioxus component in `app/src/`
2. Add rsx! with `.card`, `.button-primary`, etc. classes
3. Test in browser via `dx build --web` → `dx serve`
4. Check accessibility: all interactive elements ≥ 44pt
5. Verify no hardcoded colors — use CSS variables

---

**Last updated:** 2026-11-29
