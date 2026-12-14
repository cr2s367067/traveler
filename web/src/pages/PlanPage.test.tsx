import { screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { vi } from "vitest";
import type { PlanMapProps } from "../components/PlanMap";
import { plan, renderAt, stubApi } from "../testing";

// No WebGL in jsdom: record what the map is asked to draw instead.
const mapCalls: PlanMapProps[] = [];
vi.mock("../components/PlanMap", () => ({
	PlanMap: (props: PlanMapProps) => {
		mapCalls.push(props);
		return <div data-testid="map" />;
	},
}));

const lastMap = () => mapCalls[mapCalls.length - 1];
const mapStopNames = () =>
	lastMap().days.flatMap((d) => d.stops.map((s) => `${s.number} ${s.name}`));

// US1
test("shows header facts, summary cards and the full timeline", async () => {
	stubApi({ "/api/plans/p1": [200, plan] });
	renderAt("/plans/p1");
	expect(
		await screen.findByRole("heading", { level: 1, name: "Kyoto in autumn" }),
	).toBeInTheDocument();
	expect(screen.getByText(/1 Nov 2026 – 2 Nov 2026/)).toBeInTheDocument();
	expect(screen.getByText(/2 travelers/)).toBeInTheDocument();
	expect(screen.getByText(/from TW/)).toBeInTheDocument();

	const cards = screen.getByRole("region", { name: "Summary" });
	expect(within(cards).getByText(/42,000/)).toBeInTheDocument();
	expect(within(cards).getByText("6 h 30 min")).toBeInTheDocument();
	expect(within(cards).getByText("Carry cash")).toBeInTheDocument();

	const timeline = screen.getByRole("region", { name: "Timeline" });
	expect(
		within(timeline).getByRole("heading", { name: /Day 1 — Arrive/ }),
	).toBeInTheDocument();
	const stops = within(timeline).getAllByRole("listitem");
	expect(stops.map((li) => li.textContent)).toEqual([
		expect.stringMatching(/^1.*Kansai Airport.*transport/),
		expect.stringMatching(/^2.*Nishiki Market.*food.*Lunch/),
		expect.stringMatching(/^3.*Fushimi Inari.*sightseeing/),
	]);
	// SC-002: every stop is on the map too.
	expect(mapStopNames()).toEqual([
		"1 Kansai Airport",
		"2 Nishiki Market",
		"3 Fushimi Inari",
	]);
});

test("day chips filter the timeline and the map", async () => {
	stubApi({ "/api/plans/p1": [200, plan] });
	renderAt("/plans/p1");
	await screen.findByRole("heading", { level: 1 });
	const chips = screen.getByRole("group", { name: "Days" });
	expect(
		within(chips).getByRole("button", { name: /All days/ }),
	).toHaveAttribute("aria-pressed", "true");

	await userEvent.click(within(chips).getByRole("button", { name: /Day 2/ }));
	expect(within(chips).getByRole("button", { name: /Day 2/ })).toHaveAttribute(
		"aria-pressed",
		"true",
	);
	const timeline = screen.getByRole("region", { name: "Timeline" });
	expect(within(timeline).getAllByRole("listitem")).toHaveLength(1);
	expect(within(timeline).getByText("Fushimi Inari")).toBeInTheDocument();
	expect(mapStopNames()).toEqual(["3 Fushimi Inari"]);

	await userEvent.click(
		within(chips).getByRole("button", { name: /All days/ }),
	);
	expect(within(timeline).getAllByRole("listitem")).toHaveLength(3);
});

// US2
test("unknown plan shows not found with a link home", async () => {
	stubApi({
		"/api/plans/nope": [
			404,
			{ error: "not_found", message: 'No plan with id "nope".' },
		],
	});
	renderAt("/plans/nope");
	expect(
		await screen.findByRole("heading", { name: "Plan not found" }),
	).toBeInTheDocument();
	expect(screen.getByRole("link", { name: /my plans/i })).toHaveAttribute(
		"href",
		"/",
	);
});

test("plan without summary or days renders with gaps marked", async () => {
	const bare = {
		...plan,
		summary: undefined,
		days: [],
		start_date: undefined,
		end_date: undefined,
	};
	stubApi({ "/api/plans/p1": [200, bare] });
	renderAt("/plans/p1");
	await screen.findByRole("heading", { level: 1 });
	const cards = screen.getByRole("region", { name: "Summary" });
	expect(within(cards).getAllByText("Not given")).toHaveLength(3);
	expect(screen.getByText("Dates not given")).toBeInTheDocument();
	expect(screen.getByText(/no days yet/i)).toBeInTheDocument();
});

test("network error offers retry that refetches", async () => {
	const fetchMock = stubApi({});
	renderAt("/plans/p1");
	const retry = await screen.findByRole("button", { name: "Try again" });
	expect(screen.getByRole("alert")).toHaveTextContent(/could not load/i);
	stubApi({ "/api/plans/p1": [200, plan] });
	await userEvent.click(retry);
	expect(
		await screen.findByRole("heading", { level: 1, name: "Kyoto in autumn" }),
	).toBeInTheDocument();
	expect(fetchMock).toHaveBeenCalled();
});

test("loading state is announced", async () => {
	stubApi({ "/api/plans/p1": [200, plan] });
	renderAt("/plans/p1");
	expect(screen.getByRole("status")).toHaveTextContent(/loading/i);
	await waitFor(() =>
		expect(screen.queryByRole("status")).not.toBeInTheDocument(),
	);
});
