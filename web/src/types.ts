// Mirrors the core plan schema (served as components.schemas in /api/openapi.json).
export type StopType =
	"transport" | "food" | "sightseeing" | "lodging" | "other";

export interface Stop {
	name: string;
	type: StopType;
	lat: number;
	lng: number;
	notes?: string;
}

export interface Day {
	index: number;
	title?: string;
	stops: Stop[];
}

export interface Summary {
	cost_estimate?: { amount: number; currency: string };
	travel_time?: string;
	notes: string[];
}

export interface Plan {
	id: string;
	schema_version: number;
	title: string;
	travelers: number;
	origin: string;
	language: string;
	start_date?: string;
	end_date?: string;
	summary?: Summary;
	days: Day[];
	created_at: string;
	updated_at: string;
}

export interface PlanSummary {
	id: string;
	title: string;
	origin: string;
	start_date?: string | null;
	end_date?: string | null;
	updated_at: string;
}

export interface PlanPage {
	items: PlanSummary[];
	next_cursor: string | null;
}
