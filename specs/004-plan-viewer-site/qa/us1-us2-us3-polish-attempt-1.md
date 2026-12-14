## QA fail report
Unit: US1 + US2 + US3 + Polish | Feature: specs/004-plan-viewer-site | Attempt: 1 (retries left: 3)

### 1. FR-009 / S3 (US1) / T008
- Expected: WCAG AA contrast (4.5:1 for normal text); stop numbers shown with colour.
- Actual: Stop numbers are white 13px bold on the day colour. Day 2 `--day-2: #d55e00` gives 3.87:1 (other light-mode days 4.8–7.4; dark mode ≥ 7.0). 13px bold is not "large text", so AA needs 4.5:1.
- Adjust at: web/src/styles.css (`--day-2` in `:root`), specs/004-plan-viewer-site/design.md (day palette)
- Fix: Darken light-mode day 2 to an orange that reaches ≥ 4.5:1 against white (e.g. #b84f00), keeping it distinct from the other days. Update design.md to match.

Revision notes: 1) styles.css :root --day-2 #d55e00 → a darker orange with ≥ 4.5:1 against white (e.g. #b84f00), and the same in design.md (FR-009).
