import { Link } from "react-router";

export function Loading({ what }: { what: string }) {
	return (
		<div className="state" aria-busy="true">
			<p role="status" className="muted">
				Loading {what}…
			</p>
			<div className="skeleton skeleton-line" />
			<div className="skeleton skeleton-block" />
		</div>
	);
}

export function NotFound() {
	return (
		<div className="state">
			<h1>Plan not found</h1>
			<p className="muted">
				The link may be mistyped, or the plan is not on this computer.
			</p>
			<Link to="/">Back to my plans</Link>
		</div>
	);
}

export function LoadError({
	what,
	onRetry,
}: {
	what: string;
	onRetry: () => void;
}) {
	return (
		<div className="state">
			<p role="alert">Could not load {what}. Is Traveler running?</p>
			<button type="button" className="button" onClick={onRetry}>
				Try again
			</button>
		</div>
	);
}
