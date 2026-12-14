import type { Day, Stop } from "./types";

const DURATION = /^P(?:(\d+)D)?(?:T(?:(\d+)H)?(?:(\d+)M)?)?$/;

/** ISO 8601 duration → "6 h 30 min". Unusual forms (weeks, seconds) are shown as given. */
export function formatDuration(iso: string): string {
	const m = DURATION.exec(iso);
	if (!m || iso === "P" || iso.endsWith("T")) return iso;
	const [days, hours, minutes] = [m[1], m[2], m[3]].map((x) => Number(x ?? 0));
	if (!iso.includes("T")) return days === 1 ? "1 day" : `${days} days`;
	const h = days * 24 + hours;
	return (
		[h ? `${h} h` : "", minutes ? `${minutes} min` : ""]
			.filter(Boolean)
			.join(" ") || "0 min"
	);
}

export function formatCost(amount: number, currency: string): string {
	return new Intl.NumberFormat("en", {
		style: "currency",
		currency,
		currencyDisplay: "code",
	}).format(amount);
}

const DATE = new Intl.DateTimeFormat("en-GB", {
	day: "numeric",
	month: "short",
	year: "numeric",
	timeZone: "UTC",
});
const day = (iso: string) => DATE.format(new Date(`${iso}T00:00:00Z`));

export function formatDates(
	start?: string | null,
	end?: string | null,
): string {
	if (start && end) return `${day(start)} – ${day(end)}`;
	if (start) return `from ${day(start)}`;
	if (end) return `until ${day(end)}`;
	return "Dates not given";
}

const RELATIVE = new Intl.RelativeTimeFormat("en", { numeric: "auto" });
const STEPS: [Intl.RelativeTimeFormatUnit, number][] = [
	["day", 86_400_000],
	["hour", 3_600_000],
	["minute", 60_000],
];

export function formatAgo(iso: string, now = Date.now()): string {
	const diff = new Date(iso).getTime() - now;
	for (const [unit, ms] of STEPS) {
		if (Math.abs(diff) >= ms)
			return RELATIVE.format(Math.round(diff / ms), unit);
	}
	return "just now";
}

/** Six colour-blind-safe day colours (design tokens); day 7+ wraps (and the map dashes it). */
export function dayColour(dayPosition: number): string {
	return `var(--day-${(dayPosition % 6) + 1})`;
}

export interface NumberedStop extends Stop {
	number: number;
	day: number;
}

/** Numbers stops 1..n across the whole plan, so a number means the same stop on map and timeline. */
export function numberStops(days: Day[]): NumberedStop[][] {
	let n = 0;
	return days.map((d) =>
		d.stops.map((s) => ({ ...s, number: ++n, day: d.index })),
	);
}
