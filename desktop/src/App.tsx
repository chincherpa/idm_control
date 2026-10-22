import { AppHeader } from "./components/AppHeader";
import { ConnectionDialog } from "./components/ConnectionDialog";
import { LiveOverview } from "./components/LiveOverview";

export default function App() {
  return (
    <div className="app">
      <AppHeader />
      <LiveOverview />
      <ConnectionDialog />
    </div>
  );
}
