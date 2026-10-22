import { AppHeader } from "./components/AppHeader";
import { ConnectionDialog } from "./components/ConnectionDialog";
import { LiveOverview } from "./components/LiveOverview";
import { ImportSection } from "./components/config/ImportSection";
import { HistoryPanel } from "./components/history/HistoryPanel";
import { CommitResultsPanel, PendingPanel } from "./components/settings/PendingPanel";
import { SettingsPanel } from "./components/settings/SettingsPanel";

export default function App() {
  return (
    <div className="app">
      <AppHeader />
      <LiveOverview />
      <HistoryPanel />
      <SettingsPanel />
      <PendingPanel />
      <CommitResultsPanel />
      <ConnectionDialog extra={<ImportSection />} />
    </div>
  );
}
