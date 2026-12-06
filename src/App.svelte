<script lang="ts">
  let activeSection = $state('The Archive');

  const sections = ['The Archive', 'Card Cabinet', 'Reading Journal', 'Settings'];
</script>

<svelte:head>
  <title>FURRY ARCANA · The Twilight Archive</title>
  <meta name="color-scheme" content="dark light" />
</svelte:head>

<div class="app-shell">
  <aside class="rail" aria-label="Main navigation">
    <a class="wordmark" href="#archive" aria-label="FURRY ARCANA home">
      <span class="seal" aria-hidden="true">✦</span>
      <span class="wordmark-text">FURRY<br />ARCANA</span>
    </a>

    <div class="rail-rule"></div>

    <nav>
      {#each sections as section, index}
        <button
          class:active={activeSection === section}
          class="nav-item"
          aria-current={activeSection === section ? 'page' : undefined}
          onclick={() => (activeSection = section)}
        >
          <span class="nav-index">0{index + 1}</span>
          <span>{section}</span>
        </button>
      {/each}
    </nav>

    <div class="rail-footer">
      <span class="status-dot"></span>
      <span>LOCAL · OFFLINE READY</span>
    </div>
  </aside>

  <main id="archive" class="main-panel">
    <header class="topline">
      <div class="breadcrumb">THE TWILIGHT ARCHIVE <span>/</span> {activeSection.toUpperCase()}</div>
      <div class="date-mark"><span class="moon-mark" aria-hidden="true">☾</span> A QUIET PLACE TO REFLECT</div>
    </header>

    {#if activeSection === 'The Archive'}
      <section class="welcome" aria-labelledby="welcome-heading">
        <p class="eyebrow">A TAROT COMPANION FOR THE IN-BETWEEN HOURS</p>
        <h1 id="welcome-heading">Some questions<br />deserve <em>quiet.</em></h1>
        <p class="intro">
          Welcome to the Archive. Take a breath, gather your thoughts, and let the cards help you look at them from another angle.
        </p>

        <div class="welcome-rule"><span>✦</span></div>

        <article class="note-card">
          <div class="note-icon" aria-hidden="true">✧</div>
          <div>
            <p class="note-label">THE ARCHIVIST’S NOTE</p>
            <p class="note-copy">“A reading is a lantern, not a verdict. Bring a question when you’re ready; there is no need to hurry.”</p>
            <p class="note-signature">— YUMIKO</p>
          </div>
        </article>

        <p class="foundation-note">The reading room is being prepared. Card readings, history, and the card cabinet arrive in a later development phase.</p>
      </section>
    {:else}
      <section class="empty-room" aria-live="polite">
        <p class="eyebrow">THE ARCHIVE IS STILL BEING CATALOGUED</p>
        <h1>{activeSection}<br /><em>will open soon.</em></h1>
        <p class="intro">This section is part of the product plan; its features are not available in this foundation build.</p>
        <button class="back-link" onclick={() => (activeSection = 'The Archive')}>Return to the Archive <span aria-hidden="true">↗</span></button>
      </section>
    {/if}

    <footer class="page-footer">
      <span>ENGLISH EDITION · FOUNDATION BUILD</span>
      <span>THE TWILIGHT ARCHIVE <span class="footer-spark">✦</span></span>
    </footer>
  </main>

  <aside class="right-panel" aria-label="Archive details">
    <div class="ornament" aria-hidden="true"><span>✳</span></div>
    <p class="side-label">A PLACE BETWEEN<br />DUSK &amp; DREAM</p>
    <div class="side-rule"></div>
    <p class="side-copy">No account.<br />No signal required.<br />Just a little room<br />to listen inward.</p>
    <div class="side-index"><span>VOL.</span><strong>00</strong><span>FOUNDATIONS</span></div>
  </aside>
</div>
