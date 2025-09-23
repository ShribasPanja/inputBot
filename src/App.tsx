import "./App.css";

function App() {
  return (
    <main className="mono-container">
      <header>
        <h1>InputBot</h1>
        <p className="tagline">
          Lightweight desktop input recorder & automation runner.
        </p>
      </header>

      <section className="description">
        <h2>Description</h2>
        <p>
          InputBot records your keyboard, mouse movement, clicks and scroll
          actions as structured instructions.
        </p>
      </section>

      <section className="usage">
        <h2>How to Use</h2>
        <ol>
          <li>
            Start the app. A tray icon appears (right side of the taskbar on
            Windows).
          </li>
          <li>
            Right–click the tray icon and use the menu to choose “Start
            Recording”.
          </li>
          <li>
            Perform the actions you want to capture (mouse move, click, scroll,
            key presses).
          </li>
          <li>Select “Stop Recording” from the tray to stop capturing.</li>
          <li>
            Use “Import Instruction” to import instructions from a JSON file.
            (UI removed here).
          </li>
          <li>
            Choose “Trigger Automation” (placeholder) to run the recorded
            routine (future feature).
          </li>
          <li>
            Close the window or pick “Hide Window” — the app keeps running in
            the tray.
          </li>
          <li>Exit fully via the tray “Quit”.</li>
        </ol>
      </section>

      <footer>
        <small>© {new Date().getFullYear()} InputBot</small>
      </footer>
    </main>
  );
}

export default App;
