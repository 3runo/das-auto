---
name: das-auto-ui
description: "Das Auto UI: canonical design system, class map, style-injection, multi-target verification."
version: 0.1.0
author: Bruno, Hermes Agent
license: MIT
platforms: [macos]
metadata:
  hermes:
    tags: [dioxus, css, ui, multi-target, das-auto]
    related_skills: [tailwindcss-mobile-first]
---

# Das Auto UI Skill

The design system, the CSS delivery mechanism, and the verification gates for the Das Auto Dioxus app (`/Users/bruno/git/das-auto`). Canonical plan: `plan/ui-implementation.md`. Design language source of truth: `plan/plan.md §8`. Binding rules: `plan/rules.md` (esp. §7 UI rules, §1 gates, §4 architecture).

This is a **single-codebase app**: `dx build --ios`/`--android` compiles Rust **natively** (`aarch64-apple-ios-sim`, dioxus-desktop/wry, NOT wasm) inside WKWebView/Android WebView; `dx build --web` compiles wasm32 (dioxus-web). All three targets render the same `rsx!` tree, so **one CSS file** is the entire styling surface — there is no native UI layer to style separately.

## When to Use

- Any change to `app/src/assets/main.css`, `app/assets/*`, `Dioxus.toml`, or any `class:` attribute in `app/src/*.rs`.
- Adding a new screen, component, or design token.
- "The UI looks broken / unstyled" on web, iOS, or Android (see Pitfalls first).
- Do NOT use for: backend/supabase work (supabase skill), domain logic (rules.md §4 keeps it in `core`), or the D16 Android build mechanics (decisions.md D16).

## The One File That Styles Everything

`app/assets/main.css` (crate root — manganis resolves `asset!` paths relative to `CARGO_MANIFEST_DIR`). **Moved here in U1** (was `app/src/assets/main.css`; that copy was deleted — do not recreate it). Do not create a second stylesheet. Hard budget: ≤ 600 lines / ≤ 25KB for MVP.

## Style injection (why + how, per target)

The canonical mechanism (decision **D20**, 2026-12-08; supersedes D19): a `document::Style` component rendered once in the root rsx of `app/src/screen/app.rs`:

```rust
// app/src/screen/app.rs — top of the component:
const MAIN_CSS_BYTES: &[u8] = include_bytes!("../../assets/main.css");
// ...
let main_css = use_memo(|| String::from_utf8_lossy(MAIN_CSS_BYTES).to_string());
// in the root rsx (before the main content):
document::Style { {main_css} }
```

`document::Style` → `dioxus_document::Style` → `Document::create_style` → `queue_effect` → `append_element_to_head` (web renderer) / `create_element_in_head` eval (native renderer) — the renderer's own head-injection path, **identical on every target**.

**Critical facts (D20):**

- **The native mobile target is NOT wasm.** `dx build --ios` produces a native `aarch64-apple-ios-sim` binary (dioxus-desktop/wry — the `mobile` feature maps to `dioxus_desktop::launch::launch`, confirmed in `dioxus-desktop/src/launch.rs`). A `#[cfg(target_arch = "wasm32")]`-gated injection compiles **out** of the iOS build — that was the actual bug behind the unstyled iOS app. Do NOT gate injection code on `target_arch = "wasm32"`; use the renderer-aware `document::Style`/`document()` path.
- The bytes are `include_bytes!`-embedded, so the webview never depends on the dx bundler shipping the file (the dx 0.7.x mobile bundler ships an empty `assets/` dir — verified: `DasAuto.app/assets/` has no files). Do NOT re-add an `asset!` const for the CSS — nothing reads it.
- The stylesheet is rendered by `document::Style` (which calls `document()` + `use_hook` once), so it is synchronous — do NOT move the injection behind a `spawn(async move { ... await ... })`: the 0.8-alpha runtime drops a spawned task before its first `await` (the same bug that forced the boot session restore synchronous).
- **Web:** the canonical component inlines a `<style>` element (no `id`, no console 404s, no root-level `<link href="main.css">` — the `[web.resource] style =` entry in `Dioxus.toml` was removed for that reason and must not return). Verified 2026-12-08: one `<style>` element, `body` computed `rgb(244,246,248)`, `.primary` computed `rgb(31,111,235)`.
- **iOS:** verified 2026-12-08 via `dx build --ios` → install → launch → screenshot (`plan/assets/u1-ios-styled.png`).
- `web_sys` is no longer used for injection (it stays for `window`/`location` on the web/PKCE path). `wasm-bindgen`/`js-sys` direct deps were removed.
- The D19 web-only `<link>` fallback, `actions::inject_style`, the `dasauto-styles` `id`, and the "estilos indisponíveis" banner were **deleted** — the canonical path surfaces errors via `tracing` in the renderer, not a banner.

If a future dx/dioxus version ships a working bundled-asset path for mobile AND the custom-protocol `<link href="/assets/main.css">` resolves in WKWebView, prefer that and delete the port — record as a new decision.

## Design tokens (plan §8 — the only place colors/sizes live)

```css
:root {
  --bg: #F7F7F5;      --surface: #FFFFFF;   --line: #E5E5E5;
  --ink: #111827;     --muted: #6B7280;
  --accent: #15803D;  --accent-hover: #166534;
  --warn: #D97706;    --danger: #DC2626;
  --radius-lg: 16px;  --radius-md: 8px;  --radius-sm: 4px;
  --sp-1: 4px; --sp-2: 8px; --sp-3: 12px; --sp-4: 16px;
  --sp-5: 24px; --sp-6: 32px; --sp-7: 48px; --sp-8: 64px;
  --text-sm: 13px; --text-body: 15px; --text-h2: 20px;
  --text-h1: clamp(1.625rem, 1.4rem + 1.1vw, 1.75rem); /* only 2 fluid sizes */
}
```

System font stack (plan says SF/Roboto): `font-family: "Inter", -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, sans-serif;` (the dx template HTML `@import`s Inter — keep it, declare the stack). Tabular numbers for all money: `font-variant-numeric: tabular-nums`.

## Class map (ad-hoc → design system; rename during U2)

| ad-hoc (today) | canonical | notes |
|---|---|---|
| `card` | `card` | 16px radius, 1px line, max 1 subtle shadow (plan §8) |
| `sub` | `muted` | secondary text |
| `field` / `field-label` | `field` / `field-label` / `field-error` | field = 8px radius, 15px text |
| `primary` / `secondary` / `danger` | `btn btn-primary` / `btn btn-secondary` / `btn btn-danger` | all `.btn` min-height 44px |
| `link` / `link.danger` | `btn btn-ghost` / `btn btn-ghost-danger` | padding keeps 44px hit area |
| `chip` / `chip.active` | `chip` / `chip chip-on` | selected = accent fill; ≥44px |
| `exp-row` | `row` | add left severity dot variant `.row[data-sev]` for deadlines |
| `exp-amount` | `amount` | 24px, tabular-nums |
| `exp-cats` | `chip-row` | flex wrap, 8px gap |
| `tab` / `tab.active` | `tab-bar .tab` / `.tab.on` | 24px inline SVG icon above 12px label; active = accent; bar fixed bottom + `env(safe-area-inset-bottom)` |
| `plate-badge` | `plate` | mono, letter-spacing 1px |
| `banner` | `banner banner-warn` | sync-failed / unconfigured states |
| `confirm-bar` | `sheet` | bottom sheet, safe-area, radius-top 16px (plan §8: deletes confirm via sheet, never `confirm()`) |
| `empty` | `empty-state` | pt-BR placeholder + primary CTA (plan §8) |
| `hint` / `error` / `info` | `field-hint` / `field-error` / `field-ok` | 13px, muted/danger/ok |
| `divider` | `divider` | keep; 1px line + 12px label |
| `exp-day` `exp-title` `exp-odo` `exp-del` | `row .row-day` `.row-title` `.row-odo` `.icon-btn` | row anatomy: day · title · odo · amount · icon-btn |

New components to extract as Dioxus components (rsx-only, ≤150 lines each, rules.md §4): `Card`, `Row`, `Chip`, `Sheet`, `EmptyState`, `StatusChip` (Válido / Expira em breve / Vencido), `SeverityDot`, `Skeleton`. Business logic stays in `core` (rules.md §4). **D14 constraint: never instantiate a component with props inside an `rsx!` match arm** — map screen-per-state through plain `fn -> Element` helpers.

## Cross-target rules (non-negotiable, "works for all targets")

1. No hover-only affordances — pair `:hover` with `:focus-visible` and `:active` (touch).
2. Safe areas: header `padding-top: env(safe-area-inset-top)`; tab bar `padding-bottom: calc(8px + env(safe-area-inset-bottom))`; `main` gets matching content padding (old css already does `padding: 16px 16px 88px` — generalize with tokens).
3. Fluid type only for H1/H2 via `clamp(rem, rem+vw, rem)` — always `rem`-anchored so iOS Dynamic Type and Android font scale scale the app (rules.md §7).
4. Web-only enhancement under `@media (min-width: 48em)`: content max-width 720px centered; home cards 1-col → 2-col. Tab bar stays bottom on all targets (brand = mobile app); no desktop sidebar in MVP.
5. Every interactive element ≥ 44px (rules.md §7) — verify with `getBoundingClientRect` on web, screenshots on devices.
6. Inline SVG only; no icon fonts, no image assets, no animation beyond a subtle toast fade (rules.md §7; keeps the .app near the 26MB spike baseline).
7. All new user-facing strings → `app/src/i18n.rs` (D12, pt-BR only).

## Verification (Definition of Done, per UI change)

```sh
cd /Users/bruno/git/das-auto
set -a && . app/.env && set +a        # option_env! reads compile-time; see README

cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings   # app-crate warnings: see D17 note
cargo test --all-targets
cargo check -p dasauto-core -p dasauto-net --target wasm32-unknown-unknown

# 1) WEB — dx build --web, serve target/dx/das-auto/debug/web/public, CDP:
#    a <style> element with our css exists; getComputedStyle(body).backgroundColor == --bg;
#    index.html has NO root main.css link; console: zero 404s/errors.
# 2) IOS — dx build --ios (NO --device; D9 pitfall) → simctl install/launch → screenshot styled (assets/ stays empty — bytes are embedded, do not expect assets/main*.css).
# 3) ANDROID — D16 three-step flow → emulator screenshot styled.

dx build --web    # CI smoke (already in ci.yml)
```

Four-state rule (rules.md §7): every screen implements **loading (skeleton) / empty (pt-BR + CTA) / error / success** — the QA matrix (screens × states × 3 targets) lands in `progress.md`. New gate proposal for the repo: a `tests/ui_tokens.rs`-style unit test asserting the css file contains every token in §8 and every class name in the class map exists in some rsx file (cheap, catches the ad-hoc-class rot that produced this plan).

## Pitfalls

- **Unstyled mobile build** = the actual original bug: the injection was `#[cfg(target_arch = "wasm32")]` (compiled out of the native iOS binary) AND spawned-async (dropped before first await). If styling silently vanishes from iOS/Android after a refactor, check the canonical `document::Style` component in the root rsx survived (do NOT hand-roll a `web_sys` port or re-add an `asset!` const — see D20). Do NOT "fix" by adding Tailwind/npm (rejected, see plan §8); do NOT rely on `Dioxus.toml style =` (web-only source, 404s in built output).
- **Two diverged main.css files** (`app/assets/` vs `app/src/assets/`) after the 2026-11-29 revert — if both exist, delete the wrong one in the same PR; the `asset!` path decides which lives.
- **0.8.0-alpha.3 rsx macros** (D14): props-in-match-arms and `Component{..}` outside rsx! fail on wasm32 only — the host build looks fine, so the wasm32 check is the real gate.
- **dx 0.7.10 vs dioxus 0.8.0-alpha.3 mismatch** (D18): version-mismatch warnings are cosmetic; builds pass. Don't "fix" by upgrading.
- **`-D warnings` on the app crate** (D17): ~94 UI warnings pre-exist (unused consts in test modules, `clone` on Copy, `too_many_arguments`). Gate for UI tasks = `clippy -p dasauto-core -p dasauto-net --all-targets -- -D warnings` + app builds; don't burn a task on app-crate warning cleanup unless explicitly asked.
- **Unit tests: `Signal::new`/`rsx!`/`spawn` all panic outside a running Dioxus runtime** (0.8-alpha: `Runtime::current()` panics "Must be called from inside a Dioxus runtime"). The 0.8-alpha `Element` also has no `Display`. So tests of UI-ish helpers must avoid signals: extract a plain pure fn (e.g. `actions::confirm_bar_text`) and test that, not the rsx wrapper.
- **Refactor gotcha (U2, 2026-12-01):** moving code out of `main.rs` into new modules silently drops `#[cfg(target_arch = "wasm32")]` gates — `web_sys` is a wasm32-only dep in the app crate (`wasm-bindgen`/`js-sys` were removed 2026-12-08), so host-target `cargo check` (and `dx serve`) fail on any unguarded use (E0432/E0433). Also watch `use dasauto_core::money;` (a *module* import) vs `Money::` (a *struct* import) at call sites — `money::parse_input` is E0425 even if `Money::parse_input` exists. After any app-crate move, verify BOTH the host `cargo check` and the wasm32 check. Do NOT add `target_arch = "wasm32"` gates to code that must run on the native mobile build — use renderer-aware `document::Style`/`document()` instead.
- **Google Fonts `@import`** in dx's generated `index.html` is a runtime network dependency; offline users still get the fallback stack — acceptable for MVP, decision noted.
- **Don't touch** `app/src/screen/app.rs` boot-effect structure (synchronous session restore — the comment explains the 0.8-alpha drop-task hang; changing it re-breaks boot). Same rule for any style-injection code: keep it synchronous; the `spawn`-drop bug applies to it too.

## Task index (full briefs in `plan/ui-implementation.md` §5)

- **U1** mechanism proof — **web + iOS DONE (2026-12-08, decision D20)**: file move, `Dioxus.toml` fix, canonical `document::Style` injection with embedded bytes (`include_bytes!`); **web verified** (CDP: `<style>` present, `body` bg = `--bg`, no banner — `plan/assets/u1-web-styled.png`); **iOS verified** (styled screenshot — `plan/assets/u1-ios-styled.png`); D19 superseded by D20. **Remaining:** Android leg (D16 three-step flow → `unzip -l` APK → emulator screenshot).
- **U2** design system (rewrite `main.css` to the §8 token/component sheet; class renames in rsx; one component per repeating section; split `main.rs`).
- **U3** four-state QA matrix across 3 targets.
- **U4** store polish (dark tokens if trivial, perf, TAILWIND.md cleanup).
