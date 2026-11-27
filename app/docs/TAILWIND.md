# Tailwind CSS - Mobile-First for iPhone

Minimal Tailwind setup optimized for small devices (iPhone). All styles are applied via Tailwind utilities in your Dioxus components.

## Usage Examples

### Card component

```rust
rsx! {
  div { class: "card",
    h1 { "Title" }
    p { class: "sub", "Subtitle text" }
  }
}
```

### Button (iOS-friendly)

```rust
button { class: "tab", onclick: handle_click,
  "Button text"
}
```

### Responsive text

- Use `clamp()` sizes in main.css for fluid typography
- iOS handles `-webkit-text-size-adjust: 100%` automatically

## Available Utilities

All standard Tailwind CSS v4 utilities are available via CDN or build. For inline usage in Dioxus, add the class attribute to your rsx! blocks.

## Build Commands

```bash
cd app
npm install
npm run build      # Production build
npm run dev        # Development with hot reload
```
