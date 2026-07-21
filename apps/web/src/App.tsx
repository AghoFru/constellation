import { For, Show, createSignal } from "solid-js";

type AgentMode = "resting" | "exploring" | "returned";

const beliefs = [
  { label: "You want something lasting", source: "You told me", confidence: "certain" },
  { label: "Quiet adventures energize you", source: "Sunday reflection", confidence: "likely" },
  { label: "Warm, frequent check-ins matter", source: "Tradeoff choices", confidence: "likely" },
];

export function App() {
  const [mode, setMode] = createSignal<AgentMode>("resting");
  const [showMatch, setShowMatch] = createSignal(false);
  const [interested, setInterested] = createSignal(false);

  function explore() {
    setMode("exploring");
    window.setTimeout(() => {
      setMode("returned");
      setShowMatch(true);
    }, 900);
  }

  return (
    <main>
      <nav class="nav shell">
        <a class="brand" href="#home" aria-label="AgenticMatch home">
          <span class="brand-mark">AM</span>
          AgenticMatch
        </a>
        <a class="activity-link" href="#understanding">What Pip knows</a>
      </nav>

      <section id="home" class="hero shell">
        <div class="intro">
          <p class="eyebrow">YOUR LITTLE MATCHMAKER</p>
          <h1>Someone small is looking out for you.</h1>
          <p class="lede">
            Teach Pip who you are. Pip quietly meets other user-owned agents and only comes
            home when there is something worth talking about.
          </p>
          <div class="promise">
            <span class="lock">●</span>
            Your private traits stay home. Every real step requires your approval.
          </div>
        </div>

        <div class="habitat" aria-label={`Pip is ${mode()}`}>
          <div class="moon" />
          <div class="window"><span /><span /><span /><span /></div>
          <div class="plant"><i /><i /><b /></div>
          <div classList={{ pal: true, walking: mode() === "exploring" }}>
            <div class="pal-ear left" />
            <div class="pal-ear right" />
            <div class="pal-face"><i /><i /><b /></div>
            <div class="pal-body" />
          </div>
          <div class="rug" />
          <div class="speech">
            <Show when={mode() === "resting"}>I am ready when you are.</Show>
            <Show when={mode() === "exploring"}>I will have a quiet look around...</Show>
            <Show when={mode() === "returned"}>I met someone interesting.</Show>
          </div>
          <button class="primary" onClick={explore} disabled={mode() === "exploring"}>
            {mode() === "exploring" ? "Pip is exploring" : "Visit North Harbor"}
          </button>
        </div>
      </section>

      <Show when={showMatch()}>
        <section class="match shell" aria-live="polite">
          <div class="match-scene">
            <div class="mini-pal warm">P</div>
            <div class="table">☕</div>
            <div class="mini-pal cool">R</div>
          </div>
          <div class="match-copy">
            <p class="eyebrow">PIP BROUGHT SOMETHING HOME</p>
            <h2>There may be something here with Rowan.</h2>
            <p>
              Both agents confirmed your major boundaries. You share curiosity, kindness,
              small concerts, and an appetite for unhurried weekends.
            </p>
            <div class="tension">
              <strong>Worth talking about</strong>
              Rowan prefers more independent communication than you usually do.
            </div>
            <div class="actions">
              <button class="primary" onClick={() => setInterested(true)}>
                {interested() ? "Interest saved privately" : "I am interested"}
              </button>
              <button class="secondary">Ask Pip why</button>
            </div>
            <Show when={interested()}>
              <p class="private-note">Rowan will not know unless they independently agree.</p>
            </Show>
          </div>
        </section>
      </Show>

      <section id="understanding" class="understanding shell">
        <p class="eyebrow">PIP'S NOTEBOOK</p>
        <h2>How your agent understands you</h2>
        <div class="belief-grid">
          <For each={beliefs}>
            {(belief) => (
              <article class="belief">
                <span class={`confidence ${belief.confidence}`}>{belief.confidence}</span>
                <h3>{belief.label}</h3>
                <p>{belief.source}</p>
                <div>
                  <button>Correct</button>
                  <button>Keep private</button>
                </div>
              </article>
            )}
          </For>
        </div>
      </section>

      <footer class="shell">
        <p>Built for human relationships, not infinite engagement.</p>
        <a href="https://github.com/AghoFru/agentic-match">Source</a>
      </footer>
    </main>
  );
}
