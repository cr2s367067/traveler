import {
	dayColour,
	formatCost,
	formatDates,
	formatDuration,
	numberStops,
} from "./format";

test("formatDuration", () => {
	expect(formatDuration("PT6H30M")).toBe("6 h 30 min");
	expect(formatDuration("PT45M")).toBe("45 min");
	expect(formatDuration("PT2H")).toBe("2 h");
	expect(formatDuration("P1DT2H")).toBe("26 h");
	expect(formatDuration("P2D")).toBe("2 days");
	expect(formatDuration("nonsense")).toBe("nonsense");
});

test("formatCost uses the currency code", () => {
	expect(formatCost(42000, "TWD")).toMatch(/42,000/);
	expect(formatCost(42000, "TWD")).toMatch(/TWD|NT\$/);
	expect(formatCost(12.5, "USD")).toMatch(/12\.50/);
});

test("formatDates", () => {
	expect(formatDates("2026-11-01", "2026-11-03")).toBe(
		"1 Nov 2026 – 3 Nov 2026",
	);
	expect(formatDates("2026-11-01", null)).toBe("from 1 Nov 2026");
	expect(formatDates(undefined, undefined)).toBe("Dates not given");
});

test("dayColour cycles 6 colours", () => {
	expect(dayColour(0)).toBe("var(--day-1)");
	expect(dayColour(5)).toBe("var(--day-6)");
	expect(dayColour(6)).toBe("var(--day-1)");
});

test("numberStops numbers globally across days in order", () => {
	const s = (name: string) => ({
		name,
		type: "other" as const,
		lat: 0,
		lng: 0,
	});
	const numbered = numberStops([
		{ index: 1, stops: [s("a"), s("b")] },
		{ index: 2, stops: [] },
		{ index: 3, stops: [s("c")] },
	]);
	expect(numbered.map((d) => d.map((x) => [x.name, x.number, x.day]))).toEqual([
		[
			["a", 1, 1],
			["b", 2, 1],
		],
		[],
		[["c", 3, 3]],
	]);
});
