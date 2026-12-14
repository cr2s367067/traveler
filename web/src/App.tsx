import { Link, Route, Routes } from "react-router";
import { NotFound } from "./components/States";
import { PlanPage } from "./pages/PlanPage";
import { PlansPage } from "./pages/PlansPage";

export function App() {
	return (
		<>
			<header className="site-header">
				<Link to="/" className="brand">
					Traveler
				</Link>
			</header>
			<main className="page">
				<Routes>
					<Route path="/" element={<PlansPage />} />
					<Route path="/plans/:id" element={<PlanPage />} />
					<Route path="*" element={<NotFound />} />
				</Routes>
			</main>
		</>
	);
}
