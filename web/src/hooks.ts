import { useCallback, useEffect, useState } from "react";
import { NotFoundError } from "./api";

export type Load<T> =
	| { status: "loading" }
	| { status: "ok"; data: T }
	| { status: "not-found" }
	| { status: "error" };

/** Runs `fetcher` when `key` changes; `retry` runs it again. */
export function useLoad<T>(
	key: string,
	fetcher: () => Promise<T>,
): [Load<T>, () => void] {
	const [state, setState] = useState<Load<T>>({ status: "loading" });
	const [attempt, setAttempt] = useState(0);
	// biome-ignore lint/correctness/useExhaustiveDependencies: fetcher is re-created each render; key + attempt drive reloads
	useEffect(() => {
		let live = true;
		setState({ status: "loading" });
		fetcher().then(
			(data) => live && setState({ status: "ok", data }),
			(e) =>
				live &&
				setState({
					status: e instanceof NotFoundError ? "not-found" : "error",
				}),
		);
		return () => {
			live = false;
		};
	}, [key, attempt]);
	return [state, useCallback(() => setAttempt((a) => a + 1), [])];
}
