import { render } from "@testing-library/react";
import { MemoryRouter, Route, Routes } from "react-router";
import { vi } from "vitest";
import { App } from "./App";
import type { Plan } from "./types";

/** Stubs fetch: path → [status, body]. Unknown paths reject (network error). */
export function stubApi(routes: Record<string, [number, unknown]>) {
	const fetchMock = vi.fn(async (input: RequestInfo | URL) => {
		const url = String(input);
		const hit = routes[url];
		if (!hit) throw new TypeError(`network error: ${url}`);
		return new Response(JSON.stringify(hit[1]), {
			status: hit[0],
			headers: { "content-type": "application/json" },
		});
	});
	vi.stubGlobal("fetch", fetchMock);
	return fetchMock;
}

export function renderAt(path: string) {
	return render(
		<MemoryRouter initialEntries={[path]}>
			<Routes>
				<Route path="*" element={<App />} />
			</Routes>
		</MemoryRouter>,
	);
}

export const plan: Plan = {
	id: "p1",
	schema_version: 1,
	title: "Kyoto in autumn",
	travelers: 2,
	origin: "TW",
	language: "zh-TW",
	start_date: "2026-11-01",
	end_date: "2026-11-02",
	summary: {
		cost_estimate: { amount: 42000, currency: "TWD" },
		travel_time: "PT6H30M",
		notes: ["Book temples early", "Carry cash"],
	},
	days: [
		{
			index: 1,
			title: "Arrive",
			stops: [
				{ name: "Kansai Airport", type: "transport", lat: 34.43, lng: 135.23 },
				{
					name: "Nishiki Market",
					type: "food",
					lat: 35.005,
					lng: 135.764,
					notes: "Lunch",
				},
			],
		},
		{
			index: 2,
			stops: [
				{
					name: "Fushimi Inari",
					type: "sightseeing",
					lat: 34.967,
					lng: 135.772,
				},
			],
		},
	],
	created_at: "2026-12-14T10:00:00Z",
	updated_at: "2026-12-14T11:00:00Z",
};
