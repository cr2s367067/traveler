import { useEffect, useState } from "react";
import { Link } from "react-router";
import { fetchPlans } from "../api";
import { LoadError, Loading } from "../components/States";
import { formatAgo, formatDates } from "../format";
import { useLoad } from "../hooks";
import type { PlanSummary } from "../types";

export function PlansPage() {
	const [first, retry] = useLoad("first", () => fetchPlans());
	const [items, setItems] = useState<PlanSummary[]>([]);
	const [cursor, setCursor] = useState<string | null>(null);
	const [busy, setBusy] = useState(false);
	const [moreFailed, setMoreFailed] = useState(false);

	useEffect(() => {
		if (first.status === "ok") {
			setItems(first.data.items);
			setCursor(first.data.next_cursor);
		}
	}, [first]);

	async function loadMore() {
		if (!cursor) return;
		setBusy(true);
		setMoreFailed(false);
		try {
			const page = await fetchPlans(cursor);
			setItems((prev) => [...prev, ...page.items]);
			setCursor(page.next_cursor);
		} catch {
			setMoreFailed(true);
		} finally {
			setBusy(false);
		}
	}

	return (
		<section className="plans">
			<h1>My plans</h1>
			{first.status === "loading" && <Loading what="plans" />}
			{(first.status === "error" || first.status === "not-found") && (
				<LoadError what="your plans" onRetry={retry} />
			)}
			{first.status === "ok" && items.length === 0 && (
				<div className="card empty">
					<p>No plans yet — ask your assistant to save one.</p>
				</div>
			)}
			{items.length > 0 && (
				<ul aria-label="Plans" className="plan-list">
					{items.map((p) => (
						<li key={p.id}>
							<Link to={`/plans/${p.id}`} className="card plan-card">
								<h2>{p.title}</h2>
								<p className="muted">
									{p.origin} · {formatDates(p.start_date, p.end_date)}
								</p>
								<time className="muted" dateTime={p.updated_at}>
									updated {formatAgo(p.updated_at)}
								</time>
							</Link>
						</li>
					))}
				</ul>
			)}
			{moreFailed && <p role="alert">Could not load more plans. Try again.</p>}
			{cursor && (
				<button
					type="button"
					className="button button-outline load-more"
					aria-busy={busy}
					disabled={busy}
					onClick={loadMore}
				>
					Load more
				</button>
			)}
		</section>
	);
}
