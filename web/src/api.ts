import type { Plan, PlanPage } from "./types";

export class NotFoundError extends Error {}

async function getJson<T>(path: string): Promise<T> {
	const res = await fetch(path);
	if (res.status === 404) throw new NotFoundError(path);
	if (!res.ok) throw new Error(`HTTP ${res.status}`);
	return res.json() as Promise<T>;
}

export const fetchPlan = (id: string) =>
	getJson<Plan>(`/api/plans/${encodeURIComponent(id)}`);

export const fetchPlans = (cursor?: string) =>
	getJson<PlanPage>(
		`/api/plans?limit=20${cursor ? `&cursor=${encodeURIComponent(cursor)}` : ""}`,
	);
