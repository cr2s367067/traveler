import type { NumberedStop } from "../format";
import type { Day } from "../types";

export interface TimelineDay {
	day: Day;
	colour: string;
	stops: NumberedStop[];
}

export function Timeline({ days }: { days: TimelineDay[] }) {
	return (
		<section aria-label="Timeline" className="timeline">
			{days.length === 0 && (
				<p className="muted">
					No days yet: the assistant saved this plan without a day plan.
				</p>
			)}
			{days.map(({ day, colour, stops }) => (
				<div
					key={day.index}
					className="day"
					style={{ "--day": colour } as React.CSSProperties}
				>
					<h2 className="day-heading">
						Day {day.index}
						{day.title ? ` — ${day.title}` : ""}
					</h2>
					{stops.length === 0 ? (
						<p className="muted">No stops.</p>
					) : (
						<ol className="stops">
							{stops.map((s) => (
								<li key={s.number} className="stop">
									<span className="badge">{s.number}</span>
									<div>
										<span className="stop-name">{s.name}</span>{" "}
										<span className={`tag tag-${s.type}`}>{s.type}</span>
										{s.notes && <p className="muted stop-notes">{s.notes}</p>}
									</div>
								</li>
							))}
						</ol>
					)}
				</div>
			))}
		</section>
	);
}
