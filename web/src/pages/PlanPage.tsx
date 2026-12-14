import { useMemo, useState } from "react";
import { useParams } from "react-router";
import { fetchPlan } from "../api";
import { DayChips } from "../components/DayChips";
import { PlanMap } from "../components/PlanMap";
import { LoadError, Loading, NotFound } from "../components/States";
import { SummaryCards } from "../components/SummaryCards";
import { Timeline } from "../components/Timeline";
import { dayColour, formatDates, numberStops } from "../format";
import { useLoad } from "../hooks";
import type { Plan } from "../types";

export function PlanPage() {
	const id = useParams().id ?? "";
	const [state, retry] = useLoad(id, () => fetchPlan(id));
	if (state.status === "loading") return <Loading what="plan" />;
	if (state.status === "not-found") return <NotFound />;
	if (state.status === "error")
		return <LoadError what="this plan" onRetry={retry} />;
	return <PlanView plan={state.data} />;
}

function PlanView({ plan }: { plan: Plan }) {
	const [selected, setSelected] = useState<number | null>(null);
	const days = useMemo(() => {
		const numbered = numberStops(plan.days);
		return plan.days.map((day, i) => ({
			day,
			colour: dayColour(i),
			dashed: i >= 6,
			stops: numbered[i],
		}));
	}, [plan.days]);
	const shown =
		selected === null ? days : days.filter((d) => d.day.index === selected);
	return (
		<article className="plan">
			<header className="plan-header">
				<h1>{plan.title}</h1>
				<p className="meta muted">
					<span>{formatDates(plan.start_date, plan.end_date)}</span>
					<span>
						{plan.travelers} {plan.travelers === 1 ? "traveler" : "travelers"}
					</span>
					<span>from {plan.origin}</span>
				</p>
			</header>
			<SummaryCards summary={plan.summary} />
			{plan.days.length > 0 && (
				<DayChips days={plan.days} selected={selected} onSelect={setSelected} />
			)}
			<div className="plan-main">
				<div className="map-wrap">
					<PlanMap
						days={shown.map(({ day, colour, dashed, stops }) => ({
							index: day.index,
							colour,
							dashed,
							stops,
						}))}
					/>
				</div>
				<Timeline days={shown} />
			</div>
		</article>
	);
}
