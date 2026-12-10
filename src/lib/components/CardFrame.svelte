<script lang="ts">
  import type { CyberpunkCardSkin } from '../appearance';
  import type { Snippet } from 'svelte';
  import type { CardFrameId } from '../visual-assets';

  let { frame, children, skin = null, class: className = '' }: { frame: CardFrameId; children: Snippet; skin?: CyberpunkCardSkin | null; class?: string } = $props();
</script>

<span class={`card-frame ${skin ? `skin-${skin}` : frame} ${className}`}>
  <span class="card-frame-content">{@render children()}</span>
  {#if !skin}
    <svg class="frame-ornament" viewBox="0 0 100 150" preserveAspectRatio="none" aria-hidden="true" focusable="false">
      {#if frame === 'classic-antique'}
        <rect class="rail" x="1.5" y="1.5" width="97" height="147" rx="3" />
        <path class="detail" d="M3 8V4q0-1 1-1h5M97 8V4q0-1-1-1h-5M3 142v4q0 1 1 1h5m87-5v4q0 1-1 1h-5" />
        <path class="leaf" d="M3 5q3-3 5-1-2 3-5 1m89-1q2-2 5 1-3 2-5-1M3 145q3-3 5-1-2 3-5 1m89-1q2-2 5 1-3 2-5-1" />
        <circle class="dot" cx="4" cy="4" r=".6"/><circle class="dot" cx="96" cy="4" r=".6"/><circle class="dot" cx="4" cy="146" r=".6"/><circle class="dot" cx="96" cy="146" r=".6"/>
      {:else if frame === 'romantic-hearts'}
        <rect class="rail" x="1.5" y="1.5" width="97" height="147" rx="8" />
        <path class="detail" d="M3 8q2-5 5-3m84 0q3-2 5 3M3 142q2 5 5 3m84 0q3 2 5-3" />
        <path class="heart" d="M3 5c-1-1-1-3 1-3q1 0 2 1 1-1 2 0 2 2-3 5Zm89 0c-1-1-1-3 1-3q1 0 2 1 1-1 2 0 2 2-3 5ZM3 145c-1-1-1-3 1-3q1 0 2 1 1-1 2 0 2 2-3 5Zm89 0c-1-1-1-3 1-3q1 0 2 1 1-1 2 0 2 2-3 5Z" />
      {:else if frame === 'victorian-ornamental'}
        <rect class="rail" x="1.5" y="1.5" width="97" height="147" />
        <path class="detail" d="M3 8V3h5q0 3-2 3-2 0-2-2m93 4V3h-5q0 3 2 3 2 0 2-2M3 142v5h5q0-3-2-3-2 0-2 2m93-4v5h-5q0-3 2-3 2 0 2 2" />
        <path class="inner" d="M3 10h5m84 0h5M3 140h5m84 0h5" />
        <circle class="dot" cx="5" cy="5" r=".6"/><circle class="dot" cx="95" cy="5" r=".6"/><circle class="dot" cx="5" cy="145" r=".6"/><circle class="dot" cx="95" cy="145" r=".6"/>
      {:else if frame === 'celestial'}
        <rect class="rail" x="1.5" y="1.5" width="97" height="147" rx="5" />
        <path class="orbit" d="M3 8a4 4 0 1 0 4-5 3 3 0 1 1-4 5Zm90 134a4 4 0 1 0 4-5 3 3 0 1 1-4 5Z" />
        <path class="star" d="m6 10 .6 1.4 1.4.6-1.4.6L6 14l-.6-1.4L4 12l1.4-.6Zm88-6 .5 1.2 1.2.5-1.2.5L94 7.5l-.5-1.3-1.2-.5 1.2-.5ZM6 136l.6 1.4 1.4.6-1.4.6L6 140l-.6-1.4L4 138l1.4-.6Zm88 4 .5 1.2 1.2.5-1.2.5L94 143.5l-.5-1.3-1.2-.5 1.2-.5Z" />
      {:else}
        <rect class="rail" x="1.5" y="1.5" width="97" height="147" rx="5" />
        <path class="neon-inner" d="M3 8V3h6m88 5V3h-6M3 142v5h6m88-5v5h-6" />
        <path class="neon-cut" d="M3 11h5m84 0h5M3 139h5m84 0h5" />
      {/if}
    </svg>
  {/if}
</span>

<style>
  /* The frame shares the artwork's exact box. Paint containment keeps SVG strokes and glow
     inside the image while captions and attribution remain outside this component. */
  .card-frame { position:relative; isolation:isolate; display:block; width:100%; box-sizing:border-box; overflow:hidden; contain:paint; background:#e8ddc3; color:#967746; }
  .card-frame-content { position:relative; z-index:0; display:block; width:100%; }
  .frame-ornament { position:absolute; z-index:1; inset:0; width:100%; height:100%; overflow:hidden; clip-path:inset(0); contain:paint; fill:none; stroke:currentColor; stroke-width:.8; stroke-linecap:round; stroke-linejoin:round; pointer-events:none; }
  .rail { stroke-width:1.5; }
  .inner { stroke-width:.55; opacity:.85; }
  .detail { stroke-width:1.1; }
  .leaf { fill:#a5a078; stroke:#806d48; stroke-width:.65; }
  .dot { fill:#c6a35c; stroke:#7e663a; stroke-width:.5; }
  .classic-antique { background:linear-gradient(135deg,#f1e5c8,#d9c59c 48%,#efe2c2); color:#927346; }
  .romantic-hearts { border-radius:7px; background:linear-gradient(135deg,#f1e0dc,#d8b5ba 48%,#f2e4d8); color:#9c6570; }
  .romantic-hearts .detail { stroke-width:1.15; }
  .heart { fill:#b77482; stroke:#82505c; stroke-width:.55; }
  .victorian-ornamental { background:linear-gradient(135deg,#ded2b5,#b9a27a 50%,#e7dbbd); color:#65543d; }
  .victorian-ornamental .rail { stroke-width:1.9; }
  .victorian-ornamental .inner { stroke-width:.7; }
  .celestial { background:linear-gradient(140deg,#e6e1d3,#c7c4bf 48%,#eee5d2); color:#6b6a7f; }
  .orbit { stroke:#a58d59; stroke-width:1.2; }
  .star { fill:#d8bd76; stroke:#9b8046; stroke-width:.45; }
  .neon-cyberpunk { border-radius:8px; background:linear-gradient(145deg,#11172d,#30203d); color:#5cf6eb; box-shadow:inset 0 0 0 1px #e64ed0,inset 0 0 9px #22d9d377; }
  .neon-cyberpunk .rail { stroke:#5cf6eb; stroke-width:1.6; filter:drop-shadow(0 0 1px #5cf6eb); }
  .neon-inner { stroke:#f07adf; stroke-width:1.1; }
  .neon-cut { stroke:#5cf6eb; stroke-width:2.2; }
  .skin-original, .skin-night-city-neon { padding: 4px; border: 1px solid; }
  .skin-original .card-frame-content, .skin-night-city-neon .card-frame-content { height: 100%; }
  .skin-original {
    border-color: #929399;
    background: repeating-linear-gradient(135deg, #25262a 0 2px, #45474b 2px 4px);
    box-shadow: inset 0 0 0 1px #101114;
  }
  .skin-night-city-neon {
    border-color: #ff003c;
    background:
      linear-gradient(135deg,#72eaf8 4px,transparent 4px) top left,
      linear-gradient(225deg,#f3e600 4px,transparent 4px) top right,
      linear-gradient(45deg,#47d58b 4px,transparent 4px) bottom left,
      linear-gradient(315deg,#72eaf8 4px,transparent 4px) bottom right,
      linear-gradient(145deg,#09070b,#39091c);
    color: #e2e0e5;
    box-shadow: inset 0 0 4px #ff003c77, 0 0 5px #ff003c43;
  }
</style>
