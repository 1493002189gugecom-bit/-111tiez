import { ClipboardList } from "lucide-react";

function App() {
  return (
    <main className="app-shell">
      <section className="workspace">
        <div className="app-title">
          <ClipboardList aria-hidden="true" size={28} />
          <h1>Clipboard Tool</h1>
        </div>
        <p className="app-subtitle">Windows clipboard history MVP scaffold.</p>
      </section>
    </main>
  );
}

export default App;
