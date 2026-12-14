# Design: Plan Viewer Site

Source: visual-designer, 2026-12-14. Mock (layout reference only): `design/plan-viewer-mock.png`. Ignore the mock's nav bar, Share/Edit buttons, hero photo and legend: the site is read-only.

- Tokens: implemented as CSS custom properties in `web/src/styles.css` (light + `prefers-color-scheme: dark`). Day palette is Okabe-Ito based (6 colours); day 7+ wraps and draws a dashed line. Numbers always accompany colour.
- Viewer ≥ 900 px: header (h1 + meta row), 3 summary cards in a row, day chips (`aria-pressed`), main grid `3fr | minmax(320px, 2fr)` with a sticky map and the timeline beside it.
- < 900 px: cards stack (2-up amount/time, notes full width), map on top (55vh, min 300px), timeline below, chips scroll horizontally; touch targets ≥ 44 px.
- My plans: single column max 720 px, card links (title, "Origin · dates", `<time>` updated), outlined "Load more" with `aria-busy`, centred empty state.
- States: centred block max 420 px; skeletons with `role="status"`, no pulse under `prefers-reduced-motion`.
- Markers: 28 px circle in the day colour, 2 px white ring, white numeral 13 px/700 (dark numeral in dark mode); route line 4 px over a 6 px white casing.
- Timeline: day heading band with a 4 px day-colour left border; `<ol>` of stops with number badge, name, type tag (always as text), muted notes.
- Print (feature 005): light tokens, hide chips/Load more, one column, map ~80 mm, `break-inside: avoid`.
