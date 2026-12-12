<script lang="ts">
  import { onMount } from 'svelte';
  import { spriteTrackDuration, yumikoStyles, type YumikoDirection, type YumikoStyle, type YumikoStyleDefinition } from '../yumiko-animation';
  import YumikoSprite from './YumikoSprite.svelte';

  let { style, label }: { style: YumikoStyle; label: string } = $props();
  let lane = $state<HTMLDivElement>();
  let position = $state(0);
  let reducedMotion = $state(true);
  let run = $state.raw<{ animation: Animation; from: number; to: number; direction: YumikoDirection }>();

  onMount(() => {
    const motion = window.matchMedia('(prefers-reduced-motion: reduce)');

    function updateMotion(): void {
      reducedMotion = motion.matches;
      if (reducedMotion && run) {
        const progress = run.animation.effect?.getComputedTiming().progress ?? 0;
        position = run.from + (run.to - run.from) * progress;
        run.animation.cancel();
        run = undefined;
      }
    }

    updateMotion();
    motion.addEventListener('change', updateMotion);
    return () => {
      motion.removeEventListener('change', updateMotion);
      run?.animation.cancel();
    };
  });

  function startRun({ currentTarget: button }: MouseEvent & { currentTarget: HTMLButtonElement }): void {
    if (run || reducedMotion || !lane || typeof button.animate !== 'function') return;
    if (lane.getBoundingClientRect().width - button.getBoundingClientRect().width < 1) return;

    const from = position;
    const to = from <= 0.5 ? 1 : 0;
    const direction: YumikoDirection = to > from ? 'right' : 'left';
    const definition: YumikoStyleDefinition = yumikoStyles[style];
    const track = definition.running?.[direction];
    if (!track) return;

    // Left offsets use lane width, while translations subtract the same fraction of sprite width.
    // Both remain responsive throughout the run even if the window is resized.
    const animation = button.animate(
      [
        { left: `${from * 100}%`, transform: `translateX(${-from * 100}%)` },
        { left: `${to * 100}%`, transform: `translateX(${-to * 100}%)` },
      ],
      { duration: spriteTrackDuration(track), fill: 'forwards', easing: 'linear' },
    );
    run = { animation, from, to, direction };
    animation.onfinish = () => {
      if (run?.animation !== animation) return;
      position = to;
      animation.cancel();
      run = undefined;
    };
  }
</script>

<div class="lane" bind:this={lane}>
  <button
    class="companion"
    type="button"
    aria-label={label}
    aria-disabled={reducedMotion}
    onclick={startRun}
    style:left={`${position * 100}%`}
    style:transform={`translateX(${-position * 100}%)`}
  >
    <YumikoSprite {style} state={run ? 'running' : 'idle'} direction={run?.direction} />
  </button>
</div>

<style>
  .lane { overflow: hidden; }
  .companion {
    position: relative;
    display: block;
    width: max-content;
    max-width: 100%;
    padding: 0;
    border: 0;
    border-radius: 8px;
    background: transparent;
    cursor: pointer;
  }
  .companion:focus-visible { outline-offset: -3px; }
  .companion[aria-disabled="true"] { cursor: default; }
</style>
