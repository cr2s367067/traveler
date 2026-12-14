import { formatCost, formatDuration } from "../format";
import type { Summary } from "../types";

const NotGiven = () => <p className="muted">Not given</p>;

export function SummaryCards({ summary }: { summary?: Summary }) {
	const cost = summary?.cost_estimate;
	const notes = summary?.notes ?? [];
	return (
		<section aria-label="Summary" className="cards">
			<div className="card">
				<h2 className="card-label">Cost estimate</h2>
				{cost ? (
					<p className="stat">{formatCost(cost.amount, cost.currency)}</p>
				) : (
					<NotGiven />
				)}
			</div>
			<div className="card">
				<h2 className="card-label">Travel time</h2>
				{summary?.travel_time ? (
					<p className="stat">{formatDuration(summary.travel_time)}</p>
				) : (
					<NotGiven />
				)}
			</div>
			<div className="card card-notes">
				<h2 className="card-label">Notes</h2>
				{notes.length ? (
					<ul>
						{notes.map((n) => (
							<li key={n}>{n}</li>
						))}
					</ul>
				) : (
					<NotGiven />
				)}
			</div>
		</section>
	);
}
