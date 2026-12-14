import * as maplibregl from "maplibre-gl";
import workerUrl from "maplibre-gl/dist/maplibre-gl-worker.mjs?worker&url";
import { useEffect, useRef, useState } from "react";
import type { NumberedStop } from "../format";

export interface MapDay {
	index: number;
	/** CSS colour, may be a `var(--day-n)` token */
	colour: string;
	/** Day 7+ reuse a colour, so their line is dashed */
	dashed: boolean;
	stops: NumberedStop[];
}

export interface PlanMapProps {
	days: MapDay[];
}

// Bundlers must point MapLibre at its worker (maplibre-gl v6 install docs, Vite).
maplibregl.setWorkerUrl(workerUrl);

// Free OpenFreeMap tiles, no key needed (research.md R2).
const STYLE = "https://tiles.openfreemap.org/styles/liberty";

/** MapLibre paints can't read CSS variables, so resolve `var(--x)` to its value. */
function resolve(colour: string): string {
	const name = /^var\((--[\w-]+)\)$/.exec(colour)?.[1];
	return name
		? getComputedStyle(document.documentElement)
				.getPropertyValue(name)
				.trim() || "#0072b2"
		: colour;
}

export function PlanMap({ days }: PlanMapProps) {
	const container = useRef<HTMLElement>(null);
	const map = useRef<maplibregl.Map | null>(null);
	const [ready, setReady] = useState(false);
	const [failed, setFailed] = useState(false);

	useEffect(() => {
		if (!container.current) return;
		const m = new maplibregl.Map({
			container: container.current,
			style: STYLE,
			center: [0, 20],
			zoom: 1,
		});
		m.addControl(new maplibregl.NavigationControl({ showCompass: false }));
		m.on("load", () => setReady(true));
		m.on("error", () => {
			if (!m.isStyleLoaded()) setFailed(true);
		});
		map.current = m;
		return () => {
			m.remove();
			map.current = null;
		};
	}, []);

	useEffect(() => {
		const m = map.current;
		if (!m || !ready) return;
		const markers: maplibregl.Marker[] = [];
		const ids: string[] = [];
		const bounds = new maplibregl.LngLatBounds();
		for (const day of days) {
			const coords = day.stops.map((s) => [s.lng, s.lat] as [number, number]);
			for (const c of coords) bounds.extend(c);
			if (coords.length > 1) {
				const id = `day-${day.index}`;
				m.addSource(id, {
					type: "geojson",
					data: {
						type: "Feature",
						properties: {},
						geometry: { type: "LineString", coordinates: coords },
					},
				});
				const layout = { "line-join": "round", "line-cap": "round" } as const;
				m.addLayer({
					id: `${id}-casing`,
					type: "line",
					source: id,
					layout,
					paint: { "line-color": "#ffffff", "line-width": 6 },
				});
				m.addLayer({
					id: `${id}-line`,
					type: "line",
					source: id,
					layout,
					paint: {
						"line-color": resolve(day.colour),
						"line-width": 4,
						...(day.dashed ? { "line-dasharray": [2, 2] } : {}),
					},
				});
				ids.push(id);
			}
			for (const s of day.stops) {
				const el = document.createElement("div");
				el.className = "marker";
				el.style.background = day.colour;
				el.textContent = String(s.number);
				el.setAttribute("role", "img");
				el.setAttribute("aria-label", `Stop ${s.number}: ${s.name}`);
				markers.push(
					new maplibregl.Marker({ element: el })
						.setLngLat([s.lng, s.lat])
						.addTo(m),
				);
			}
		}
		if (!bounds.isEmpty())
			m.fitBounds(bounds, { padding: 48, maxZoom: 14, duration: 0 });
		return () => {
			for (const mk of markers) mk.remove();
			for (const id of ids) {
				m.removeLayer(`${id}-line`);
				m.removeLayer(`${id}-casing`);
				m.removeSource(id);
			}
		};
	}, [days, ready]);

	return (
		<section className="map" ref={container} aria-label="Map of the stops">
			{failed && (
				<p className="map-message" role="note">
					The map could not load (no internet?). Every stop is listed in the
					timeline.
				</p>
			)}
		</section>
	);
}
