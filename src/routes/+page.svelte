<script lang="ts">
  import { goto } from "$app/navigation";
</script>

<div class="landing-page">
  <div class="logo-box">
    <h1 class="logo glow">TEZ</h1>
    <span class="mono text-amber subtitle">NEPSE TRADING TERMINAL</span>
  </div>

  <p class="text-secondary desc">
    A high-performance, institutional-grade application for executing and
    managing trades.
  </p>

  <div class="actions">
    <button
      class="btn-modern primary"
      onclick={() => goto("/login")}
      style="padding: 12px 32px; font-size: 14px;">INITIALIZE TERMINAL</button
    >
  </div>

  <div class="footer mono text-muted text-xs">
    VERSION: 0.1.0-ALPHA • SECURE CONNECTION REQUIRED
  </div>
</div>

<style>
  .landing-page {
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    height: 100%;
    color: var(--text-primary);
    background-color: var(--bg-app);
    background-image: radial-gradient(
      circle at center,
      rgba(247, 166, 0, 0.05) 0%,
      transparent 60%
    );
  }

  .logo-box {
    text-align: center;
    margin-bottom: 2rem;
  }

  .logo {
    font-size: 64px;
    margin: 0;
    letter-spacing: 4px;
    color: var(--accent-amber);
    line-height: 1;
  }

  .glow {
    text-shadow: 0 0 40px rgba(247, 166, 0, 0.6);
  }

  .subtitle {
    font-size: 12px;
    letter-spacing: 3px;
    font-weight: 600;
    opacity: 0.8;
  }

  .desc {
    max-width: 400px;
    text-align: center;
    margin-bottom: 3rem;
  }

  .actions {
    margin-bottom: 4rem;
  }

  .text-xs {
    font-size: 10px;
    letter-spacing: 1px;
  }
</style>
