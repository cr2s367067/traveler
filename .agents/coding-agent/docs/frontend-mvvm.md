# frontend-mvvm

## Purpose
The MVVM rules and folder tree for everything under `web/`, so frontend code stays readable and scales by feature.

## Covers
SR6 (frontend MVVM), SR8 (clean folder structure, web part).

## When to use
Before creating or editing any file under `web/`.

## Input
The task line and the target path.

## Output
The correct path and layer for the code, following these rules:
- **Model:** API calls, TanStack Query hooks and keys, types and mappers; no UI.
- **ViewModel:** `use<Thing>ViewModel` hooks returning `{ state, actions }`; no JSX.
- **View:** presentational components that take props and return JSX; no fetching.

## Folder tree
`web/src/{app, api, features/<f>/{model,viewmodel,view,index.ts}, shared/{ui,lib}}`, with tests next to the code.

## Edge cases
- Task path conflicts with the tree: uses the tree and notes the mapping.
- Tiny component with no logic: View only.
- Need shared by two features: moves to `shared/`; features never import each other's internals.

## Location
`.agents/coding-agent/skills/frontend-mvvm/SKILL.md`

## Example
Plan list → `model/planQueries.ts` (`usePlansQuery`) → `viewmodel/usePlanListViewModel.ts` (filter state) → `view/PlanListView.tsx`.
