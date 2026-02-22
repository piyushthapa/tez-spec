<script lang="ts">
  import "../app.css";
  import { onMount, onDestroy } from "svelte";
  import { goto } from "$app/navigation";
  import { page } from "$app/stores";

  let { children } = $props();

  // --- Ticker data (scrolling top bar) ---
  const tickerStocks = [
    { sym: "NABIL", ltp: 1245.0, chg: 25.0, pchg: 2.05 },
    { sym: "NICA", ltp: 824.0, chg: 12.4, pchg: 1.53 },
    { sym: "SCB", ltp: 678.0, chg: -8.2, pchg: -1.19 },
    { sym: "NTC", ltp: 1120.0, chg: 5.6, pchg: 0.5 },
    { sym: "NLIC", ltp: 1456.0, chg: -18.3, pchg: -1.24 },
    { sym: "UPPER", ltp: 432.0, chg: 38.0, pchg: 9.64 },
    { sym: "GBIME", ltp: 298.0, chg: 6.2, pchg: 2.12 },
    { sym: "SBI", ltp: 456.0, chg: -3.4, pchg: -0.74 },
    { sym: "ADBL", ltp: 382.0, chg: 8.9, pchg: 2.39 },
    { sym: "EBL", ltp: 510.0, chg: -12.6, pchg: -2.41 },
    { sym: "PRVU", ltp: 265.0, chg: 4.3, pchg: 1.65 },
    { sym: "API", ltp: 625.0, chg: 15.4, pchg: 2.53 },
    { sym: "SHIVM", ltp: 543.0, chg: -7.6, pchg: -1.38 },
    { sym: "NHPC", ltp: 87.0, chg: 7.8, pchg: 9.85 },
  ];

  // --- Multi-Account ---
  const mockAccounts = [
    { id: "1", name: "Naasa Securities (Broker 58)", isActive: true },
    { id: "2", name: "Personal (Broker 21)", isActive: false },
  ];
  let dropdownOpen = $state(false);
  let activeAccount = $derived(
    mockAccounts.find((a) => a.isActive)?.name || "",
  );

  // --- Search Modal ---
  let searchOpen = $state(false);
  let searchQuery = $state("");
  let searchInputRef: HTMLInputElement;
  const allStocks = [
    "NABIL",
    "NICA",
    "CIT",
    "SHIVM",
    "HDL",
    "HRL",
    "SCB",
    "EBL",
    "GBIME",
    "PCAL",
    "NTC",
    "NLIC",
    "UPPER",
    "SBI",
    "ADBL",
    "PRVU",
    "API",
    "NHPC",
  ];
  let filteredStocks = $derived(
    searchQuery
      ? allStocks.filter((s) =>
          s.toLowerCase().includes(searchQuery.toLowerCase()),
        )
      : allStocks.slice(0, 8),
  );

  // --- Active nav tab ---
  let currentPath = $derived($page.url.pathname);

  function handleKeydown(e: KeyboardEvent) {
    if (e.ctrlKey && e.shiftKey && e.key.toLowerCase() === "u") {
      e.preventDefault();
      dropdownOpen = true;
      searchOpen = false;
    }
    if (e.key === "/") {
      const t = document.activeElement?.tagName;
      if (t !== "INPUT" && t !== "TEXTAREA") {
        e.preventDefault();
        searchOpen = true;
        dropdownOpen = false;
        setTimeout(() => searchInputRef?.focus(), 10);
      }
    }
    if (e.key === "Escape") {
      dropdownOpen = false;
      searchOpen = false;
    }
  }

  function handleClick(e: MouseEvent) {
    const t = e.target as Element;
    if (!t.closest(".acct-switcher")) dropdownOpen = false;
    if (searchOpen && t.classList.contains("search-backdrop"))
      searchOpen = false;
  }

  function selectStock(sym: string) {
    searchOpen = false;
    searchQuery = "";
    goto(`/dashboard?add=${sym}`);
  }

  onMount(() => {
    window.addEventListener("keydown", handleKeydown);
    window.addEventListener("click", handleClick);
  });
  onDestroy(() => {
    if (typeof window !== "undefined") {
      window.removeEventListener("keydown", handleKeydown);
      window.removeEventListener("click", handleClick);
    }
  });
</script>

<!-- SEARCH MODAL -->
{#if searchOpen}
  <div class="search-backdrop">
    <div class="search-modal">
      <div class="search-top">
        <span
          class="text-amber"
          style="font-weight:600; letter-spacing:1px; font-size:11px;"
          >SEARCH SYMBOL</span
        >
        <button class="close-btn" onclick={() => (searchOpen = false)}>✕</button
        >
      </div>
      <input
        bind:this={searchInputRef}
        bind:value={searchQuery}
        type="text"
        class="search-input mono"
        placeholder="Type ticker symbol..."
      />
      <div class="search-list mono">
        {#each filteredStocks as s}
          <button class="search-item" onclick={() => selectStock(s)}>
            <span class="text-primary" style="font-weight:500;">{s}</span>
            <span class="text-muted" style="font-size:10px;">EQUITY</span>
          </button>
        {/each}
        {#if filteredStocks.length === 0}
          <div
            class="text-muted"
            style="padding:16px; text-align:center; font-size:11px;"
          >
            NO RESULTS
          </div>
        {/if}
      </div>
    </div>
  </div>
{/if}

<div class="terminal">
  <!-- ═══ TOP TICKER BAR ═══ -->
  <div class="ticker-bar mono">
    <div class="ticker-scroll">
      {#each [...tickerStocks, ...tickerStocks] as t}
        <span class="ticker-item">
          <span class="text-amber" style="font-weight:600;">{t.sym}</span>
          <span class="text-bright">{t.ltp.toFixed(2)}</span>
          <span class={t.chg >= 0 ? "text-green" : "text-red"}>
            {t.chg > 0 ? "+" : ""}{t.chg.toFixed(2)} ({t.pchg > 0
              ? "+"
              : ""}{t.pchg.toFixed(2)}%)
          </span>
        </span>
      {/each}
    </div>
  </div>

  <!-- ═══ HEADER BAR ═══ -->
  <header class="header-bar">
    <div class="header-left mono">
      <span
        class="text-amber"
        style="font-weight:700; font-size:13px; letter-spacing:1px;">TEZ</span
      >
      <span class="text-muted" style="font-size:10px; margin-left:6px;"
        >TERMINAL</span
      >
      <span class="sep"></span>
      <span class="idx"
        >NEPSE <span class="text-bright">2,187.42</span>
        <span class="text-green">▲0.85%</span></span
      >
      <span class="sep"></span>
      <span class="idx"
        >SENS <span class="text-bright">418.92</span>
        <span class="text-green">▲0.77%</span></span
      >
      <span class="sep"></span>
      <span class="idx"
        >FLOAT <span class="text-bright">344.74</span>
        <span class="text-red">▼0.46%</span></span
      >
    </div>

    <nav class="header-nav">
      <a
        href="/dashboard"
        class="nav-tab {currentPath === '/dashboard' ? 'active' : ''}"
        >DASHBOARD</a
      >
      <a
        href="/markets"
        class="nav-tab {currentPath === '/markets' ? 'active' : ''}">MARKETS</a
      >
      <a
        href="/trades"
        class="nav-tab {currentPath === '/trades' ? 'active' : ''}">ORDERS</a
      >
      <a
        href="/portfolio"
        class="nav-tab {currentPath === '/portfolio' ? 'active' : ''}"
        >PORTFOLIO</a
      >
    </nav>

    <div class="header-right mono">
      <div class="acct-switcher">
        <button class="acct-btn" onclick={() => (dropdownOpen = !dropdownOpen)}>
          <span class="text-secondary">{activeAccount}</span>
          <span style="font-size:8px; margin-left:4px;">▼</span>
        </button>
        {#if dropdownOpen}
          <div class="acct-dropdown">
            <div class="acct-drop-title text-muted">ACCOUNTS</div>
            {#each mockAccounts as a}
              <button
                class="acct-drop-item {a.isActive ? 'active' : ''}"
                onclick={() => (dropdownOpen = false)}
              >
                {a.isActive ? "● " : "  "}{a.name}
              </button>
            {/each}
            <div class="acct-divider"></div>
            <a
              href="/login"
              class="acct-drop-item text-amber"
              onclick={() => (dropdownOpen = false)}>+ ADD ACCOUNT</a
            >
          </div>
        {/if}
      </div>
      <span class="sep"></span>
      <span class="text-green" style="font-size:10px;">● MARKET OPEN</span>
      <span class="sep"></span>
      <span class="text-secondary" style="font-size:11px;">15:11:33</span>
    </div>
  </header>

  <!-- ═══ MAIN CONTENT ═══ -->
  <main class="main-area">
    {@render children()}
  </main>
</div>

<style>
  .terminal {
    display: flex;
    flex-direction: column;
    height: 100vh;
    width: 100vw;
    background: var(--bg-app);
  }

  /* ── Ticker Bar ── */
  .ticker-bar {
    background: var(--bg-panel);
    border-bottom: 1px solid var(--border);
    overflow: hidden;
    white-space: nowrap;
    height: 22px;
    display: flex;
    align-items: center;
    font-size: 11px;
  }
  .ticker-scroll {
    display: flex;
    gap: 0;
    animation: ticker-scroll 60s linear infinite;
  }
  .ticker-item {
    display: inline-flex;
    gap: 6px;
    padding: 0 16px;
    border-right: 1px solid var(--border);
    align-items: center;
  }
  @keyframes ticker-scroll {
    from {
      transform: translateX(0);
    }
    to {
      transform: translateX(-50%);
    }
  }

  /* ── Header Bar ── */
  .header-bar {
    display: flex;
    align-items: center;
    justify-content: space-between;
    background: var(--bg-panel);
    border-bottom: 1px solid var(--border);
    padding: 0 12px;
    height: 32px;
    flex-shrink: 0;
  }
  .header-left,
  .header-right {
    display: flex;
    align-items: center;
    gap: 4px;
    font-size: 11px;
  }
  .sep {
    width: 1px;
    height: 14px;
    background: var(--border-bright);
    margin: 0 8px;
  }
  .idx {
    display: flex;
    gap: 4px;
    font-size: 11px;
    color: var(--text-secondary);
  }

  .header-nav {
    display: flex;
    gap: 0;
  }
  .nav-tab {
    padding: 6px 16px;
    font-size: 11px;
    font-weight: 600;
    letter-spacing: 0.8px;
    color: var(--text-secondary);
    text-decoration: none;
    border-bottom: 2px solid transparent;
    transition: all 0.15s;
  }
  .nav-tab:hover {
    color: var(--text-primary);
  }
  .nav-tab.active {
    color: var(--amber);
    border-bottom-color: var(--amber);
  }

  /* ── Account Switcher ── */
  .acct-switcher {
    position: relative;
  }
  .acct-btn {
    background: none;
    border: none;
    color: var(--text-secondary);
    cursor: pointer;
    font-family: var(--mono);
    font-size: 11px;
    display: flex;
    align-items: center;
  }
  .acct-btn:hover {
    color: var(--text-primary);
  }
  .acct-dropdown {
    position: absolute;
    top: 100%;
    right: 0;
    background: var(--bg-elevated);
    border: 1px solid var(--border-bright);
    min-width: 240px;
    z-index: 200;
    margin-top: 4px;
    box-shadow: 0 8px 24px rgba(0, 0, 0, 0.6);
  }
  .acct-drop-title {
    font-size: 9px;
    letter-spacing: 1px;
    padding: 6px 10px;
    border-bottom: 1px solid var(--border);
  }
  .acct-drop-item {
    display: block;
    width: 100%;
    text-align: left;
    background: none;
    border: none;
    padding: 8px 10px;
    font-size: 11px;
    font-family: var(--mono);
    color: var(--text-secondary);
    cursor: pointer;
    text-decoration: none;
  }
  .acct-drop-item:hover {
    background: var(--bg-hover);
    color: var(--text-primary);
  }
  .acct-drop-item.active {
    color: var(--amber);
  }
  .acct-divider {
    height: 1px;
    background: var(--border);
  }

  /* ── Main ── */
  .main-area {
    flex: 1;
    overflow: hidden;
    position: relative;
  }

  /* ── Search Modal ── */
  .search-backdrop {
    position: fixed;
    top: 0;
    left: 0;
    right: 0;
    bottom: 0;
    background: rgba(0, 0, 0, 0.75);
    z-index: 1000;
    display: flex;
    justify-content: center;
    padding-top: 12vh;
  }
  .search-modal {
    width: 460px;
    max-height: 400px;
    background: var(--bg-panel);
    border: 1px solid var(--amber-dim);
    box-shadow: 0 0 40px rgba(255, 152, 0, 0.1);
    display: flex;
    flex-direction: column;
  }
  .search-top {
    display: flex;
    justify-content: space-between;
    align-items: center;
    padding: 8px 12px;
    border-bottom: 1px solid var(--border);
  }
  .close-btn {
    background: none;
    border: none;
    color: var(--text-muted);
    cursor: pointer;
    font-size: 14px;
  }
  .close-btn:hover {
    color: var(--text-primary);
  }
  .search-input {
    background: var(--bg-input);
    border: none;
    border-bottom: 1px solid var(--border);
    color: var(--text-bright);
    padding: 12px;
    font-size: 15px;
    outline: none;
  }
  .search-input:focus {
    border-bottom-color: var(--amber);
  }
  .search-list {
    overflow-y: auto;
    flex: 1;
  }
  .search-item {
    display: flex;
    justify-content: space-between;
    align-items: center;
    background: none;
    border: none;
    border-bottom: 1px solid var(--border);
    padding: 10px 12px;
    cursor: pointer;
    width: 100%;
    font-size: 12px;
    text-align: left;
  }
  .search-item:hover {
    background: var(--bg-hover);
  }
</style>
