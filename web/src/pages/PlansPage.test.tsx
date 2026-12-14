import { screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { renderAt, stubApi } from "../testing";
import type { PlanSummary } from "../types";

const item = (i: number): PlanSummary => ({
	id: `p${i}`,
	title: `Plan ${i}`,
	origin: "TW",
	start_date: "2026-11-01",
	end_date: null,
	updated_at: "2026-12-14T11:00:00Z",
});

test("lists plans newest first with links, and Load more appends then hides", async () => {
	stubApi({
		"/api/plans?limit=20": [
			200,
			{ items: [item(3), item(2)], next_cursor: "c1" },
		],
		"/api/plans?limit=20&cursor=c1": [
			200,
			{ items: [item(1)], next_cursor: null },
		],
	});
	renderAt("/");
	expect(
		await screen.findByRole("heading", { level: 1, name: "My plans" }),
	).toBeInTheDocument();
	const list = await screen.findByRole("list", { name: "Plans" });
	expect(
		within(list)
			.getAllByRole("link")
			.map((a) => a.getAttribute("href")),
	).toEqual(["/plans/p3", "/plans/p2"]);
	expect(within(list).getAllByRole("listitem")[0]).toHaveTextContent(
		/Plan 3.*TW.*from 1 Nov 2026/,
	);

	await userEvent.click(screen.getByRole("button", { name: "Load more" }));
	expect(await within(list).findByText("Plan 1")).toBeInTheDocument();
	expect(within(list).getAllByRole("link")).toHaveLength(3);
	expect(
		screen.queryByRole("button", { name: "Load more" }),
	).not.toBeInTheDocument();
});

test("empty state", async () => {
	stubApi({ "/api/plans?limit=20": [200, { items: [], next_cursor: null }] });
	renderAt("/");
	expect(await screen.findByText(/No plans yet/)).toBeInTheDocument();
});

test("list error offers retry", async () => {
	stubApi({});
	renderAt("/");
	expect(
		await screen.findByRole("button", { name: "Try again" }),
	).toBeInTheDocument();
});
