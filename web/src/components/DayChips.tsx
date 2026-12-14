import { dayColour } from "../format";
import type { Day } from "../types";

interface Props {
	days: Day[];
	selected: number | null;
	onSelect: (dayIndex: number | null) => void;
}

export function DayChips({ days, selected, onSelect }: Props) {
	return (
		<fieldset className="chips">
			<legend className="sr-only">Days</legend>
			<button
				type="button"
				className="chip"
				aria-pressed={selected === null}
				onClick={() => onSelect(null)}
			>
				All days
			</button>
			{days.map((d, i) => (
				<button
					type="button"
					key={d.index}
					className="chip"
					aria-pressed={selected === d.index}
					onClick={() => onSelect(d.index)}
				>
					<span
						className="dot"
						style={{ background: dayColour(i) }}
						aria-hidden="true"
					/>
					Day {d.index}
				</button>
			))}
		</fieldset>
	);
}
