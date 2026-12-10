<script lang="ts">
  import type { IllustratedOrnamentStyle } from '../appearance';

  let { style }: { style: IllustratedOrnamentStyle } = $props();
</script>

{#snippet paw()}
  <path d="M-8 4 C-10 1-6-2-4-4 Q0-10 4-4 C7-2 10 1 8 4 C6 7 3 4 0 4 C-3 4-6 7-8 4Z" />
  <ellipse cx="-9" cy="-7" rx="2.5" ry="3.7" transform="rotate(-28 -9 -7)" />
  <ellipse cx="-3.5" cy="-11" rx="2.5" ry="3.8" />
  <ellipse cx="3.5" cy="-11" rx="2.5" ry="3.8" />
  <ellipse cx="9" cy="-7" rx="2.5" ry="3.7" transform="rotate(28 9 -7)" />
{/snippet}

{#snippet heart()}
  <path d="M0 10 C-19-2-11-16-3-9 Q-1-8 0-6 Q1-8 3-9 C11-16 19-2 0 10Z" />
{/snippet}

{#snippet sparkle()}
  <path d="M-5 0 Q0-1 0-6 Q1-1 6 0 Q1 1 0 6 Q-1 1-5 0Z" />
{/snippet}

{#snippet blossom()}
  <path d="M0 0 C-11 0-9-8-3-6 C-3-13 6-11 5-6 C12-8 13 1 5 1 C9 8 0 10 0 3 C-6 9-11 2 0 0Z" />
  <circle cx="1" cy="-1" r="1.7" />
{/snippet}

<g class="motif" data-motif={style}>
  {#if style === 'paw-trails'}
    <path class="trail" d="M6 61 C16 21 53 72 66 32 Q73 13 92 13" />
    <g class="print" transform="translate(15 53) rotate(26) scale(.82)">{@render paw()}</g>
    <g class="print" transform="translate(38 47) rotate(63) scale(.7)">{@render paw()}</g>
    <g class="print" transform="translate(61 37) rotate(43) scale(.82)">{@render paw()}</g>
    <g class="print" transform="translate(82 19) rotate(35) scale(.67)">{@render paw()}</g>
  {:else if style === 'paws-and-hearts'}
    <path class="ribbon" d="M8 32 Q11 8 39 12 M88 42 Q84 65 58 62" />
    <g class="heart" transform="translate(47 34) scale(1.6)">{@render heart()}</g>
    <g class="print" transform="translate(19 49) rotate(-24) scale(.77)">{@render paw()}</g>
    <g class="print" transform="translate(77 27) rotate(26) scale(.77)">{@render paw()}</g>
    <g class="heart" transform="translate(63 57) rotate(20) scale(.43)">{@render heart()}</g>
    <g class="heart" transform="translate(33 15) rotate(-20) scale(.4)">{@render heart()}</g>
  {:else if style === 'kitten-garden'}
    <path class="garden" d="M7 63 Q26 56 42 63 T90 60 M14 61 V48m0 8q-7-9-10-6m82 12v-9m0 6 6-5" />
    <g class="flower" transform="translate(13 43) scale(.65)">{@render blossom()}</g>
    <g class="flower" transform="translate(85 48) scale(.52)">{@render blossom()}</g>
    <path class="outline" d="M49 58 C66 64 77 46 66 39 C61 37 59 42 62 45 C69 48 62 54 55 51" />
    <path class="cat" d="M28 54 Q24 48 31 39 L30 23 41 30 Q47 27 53 30 L62 21 61 38 Q69 53 53 55 L54 61 H30 Q26 60 28 54Z" />
    <path class="outline" d="M34 33 L34 29 39 33 M55 32 59 27 V34 M35 43q2-3 5 0m11-1q2-3 5 0 M43 46l3 2 3-2m-3 2v3m-10-3-12-3m12 6-12 2m31-6 12-4m-12 7 13 1m-32 8v-4m8 4v-3" />
    <circle class="yarn" cx="73" cy="58" r="8" />
    <path class="outline" d="M67 54q5-1 11 7m-9-10q5 1 10 7m-13-1q4 0 8 8m1 0q-5 5-12 3" />
  {:else if style === 'unicorn-dreams'}
    <path class="mane" d="M37 26 Q38 16 51 17 C70 12 83 26 78 39 C87 49 74 52 81 58 Q70 62 64 54 Q62 70 47 64 Q54 58 48 52Z" />
    <path class="unicorn" d="M31 59 Q38 51 36 44 L22 47 Q17 46 18 40 L28 34 34 24 39 23 46 14 49 25 Q61 29 57 41 Q53 51 59 61 Q45 68 31 59Z" />
    <path class="horn" d="M31 29 25 8 40 24Z" />
    <path class="outline" d="M29 17l5 1m-3 5 7-1m0 14q3 2 7-1m-24 7 3-1 M53 24 Q75 23 69 41 Q65 50 72 55 M57 20 Q82 21 75 39" />
    <g class="star" transform="translate(78 13)">{@render sparkle()}</g>
    <g class="star" transform="translate(14 25) scale(.63)">{@render sparkle()}</g>
    <g class="heart" transform="translate(16 57) scale(.54)">{@render heart()}</g>
    <g class="heart" transform="translate(86 35) scale(.38)">{@render heart()}</g>
  {:else}
    <path class="rainbow pink" d="M14 52 A30 30 0 0 1 74 52" />
    <path class="rainbow gold" d="M20 52 A24 24 0 0 1 68 52" />
    <path class="rainbow mint" d="M26 52 A18 18 0 0 1 62 52" />
    <path class="rainbow blue" d="M32 52 A12 12 0 0 1 56 52" />
    <path class="cloud" d="M7 63 Q0 59 5 53 Q8 50 13 52 Q16 43 24 48 Q28 48 29 53 Q37 52 36 59 Q35 63 30 63Z M62 64 Q55 61 59 55 Q62 51 67 53 C71 42 83 47 83 53 Q93 52 92 59 Q92 64 86 64Z" />
    <path class="moon" d="M76 9 A11 11 0 1 0 88 25 A10 10 0 0 1 76 9Z" />
    <g class="star" transform="translate(16 21)">{@render sparkle()}</g>
    <g class="star" transform="translate(47 10) scale(.69)">{@render sparkle()}</g>
    <g class="star" transform="translate(86 38) scale(.58)">{@render sparkle()}</g>
  {/if}
</g>

<style>
  .motif { fill: none; stroke: currentColor; stroke-width: 1.7; stroke-linecap: round; stroke-linejoin: round; }
  .trail { stroke-dasharray: 2 4; }
  .print { fill: #c6acd9; }
  [data-motif="paw-trails"] .print:nth-of-type(2n) { fill: #a4d9cf; }
  .ribbon, .garden { stroke: #79a796; }
  .heart, .flower { fill: #eaa9c6; }
  .cat { fill: #e9c99e; }
  .yarn { fill: #b9bedf; }
  .mane { fill: #c99dd9; }
  .unicorn { fill: #f0e2ef; }
  .horn, .star, .moon { fill: #f0d787; }
  .outline { stroke: #634964; }
  .rainbow { stroke-width: 5; }
  .pink { stroke: #efafc8; }
  .gold { stroke: #ebd28f; }
  .mint { stroke: #a7d9c2; }
  .blue { stroke: #afc5eb; }
  .cloud { fill: #dae3f7; stroke: #7580a0; }
</style>
