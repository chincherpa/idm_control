import { AppHeader } from "./components/AppHeader";
import { ConnectionDialog } from "./components/ConnectionDialog";
import { LiveOverview } from "./components/LiveOverview";
import { ImportSection } from "./components/config/ImportSection";
import { HistoryPanel } from "./components/history/HistoryPanel";

export default function App() {
  return (
    <div className="app">
      <AppHeader />
      <LiveOverview />
      <HistoryPanel />
      <ConnectionDialog extra={<ImportSection />} />
    </div>
  );
}
