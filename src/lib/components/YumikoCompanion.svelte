<script lang="ts">
  import { onMount } from 'svelte';
  import { spriteTrackDuration, yumikoStyles, type YumikoDirection, type YumikoStyle, type YumikoStyleDefinition } from '../yumiko-animation';
  import YumikoSprite from './YumikoSprite.svelte';

  let { style, label }: { style: YumikoStyle; label: string } = $props();
  let lane = $state<HTMLDivElement>();
  let position = $state(0);
  let reducedMotion = $state(true);
  let run = $state.raw<{
    animation: Animation;
    from: number;
    to: number;
    direction: YumikoDirection;
    movementFinished: boolean;
    spriteFinished: boolean;
  }>();
  let jumping = $state(false);

  function stopSequence(): void {
    const current = run;
    run = undefined;
    jumping = false;
    if (!current) return;

    if (!current.movementFinished) {
      const progress = current.animation.effect?.getComputedTiming().progress ?? 0;
      position = current.from + (current.to - current.from) * progress;
    }
    current.animation.cancel();
  }

  onMount(() => {
    const motion = window.matchMedia('(prefers-reduced-motion: reduce)');

    function updateMotion(): void {
      reducedMotion = motion.matches;
      if (reducedMotion) stopSequence();
    }

    updateMotion();
    motion.addEventListener('change', updateMotion);
    return () => {
      motion.removeEventListener('change', updateMotion);
      stopSequence();
    };
  });

  function advanceAfterRun(): void {
    if (!run?.movementFinished || !run.spriteFinished) return;

    const definition: YumikoStyleDefinition = yumikoStyles[style];
    run = undefined;
    jumping = !reducedMotion && (definition.jump?.frames.length ?? 0) > 1;
  }

  function handlePlaybackEnd(state: 'running' | 'jump', outcome: 'finished' | 'cancelled'): void {
    if (state === 'running' && run) {
      if (outcome === 'cancelled') {
        stopSequence();
        return;
      }
      run.spriteFinished = true;
      advanceAfterRun();
    } else if (state === 'jump') {
      jumping = false;
    }
  }

  function startRun({ currentTarget: button }: MouseEvent & { currentTarget: HTMLButtonElement }): void {
    if (run || jumping || reducedMotion || !lane || typeof button.animate !== 'function') return;
    if (lane.getBoundingClientRect().width - button.getBoundingClientRect().width < 1) return;

    const from = position;
    const to = from <= 0.5 ? 1 : 0;
    const direction: YumikoDirection = to > from ? 'right' : 'left';
    const definition: YumikoStyleDefinition = yumikoStyles[style];
    const track = definition.running?.[direction];
    if (!track || track.frames.length < 2) return;

    // Left offsets use lane width, while translations subtract the same fraction of sprite width.
    // Both remain responsive throughout the run even if the window is resized.
    const animation = button.animate(
      [
        { left: `${from * 100}%`, transform: `translateX(${-from * 100}%)` },
        { left: `${to * 100}%`, transform: `translateX(${-to * 100}%)` },
      ],
      { duration: spriteTrackDuration(track), fill: 'forwards', easing: 'linear' },
    );
    run = { animation, from, to, direction, movementFinished: false, spriteFinished: false };
    animation.onfinish = () => {
      if (run?.animation !== animation) return;
      position = to;
      run.movementFinished = true;
      animation.cancel();
      advanceAfterRun();
    };
    animation.oncancel = () => {
      if (run?.animation === animation && !run.movementFinished) stopSequence();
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
    <YumikoSprite
      {style}
      state={run ? 'running' : jumping ? 'jump' : 'idle'}
      direction={run?.direction}
      runOnce
      onPlaybackEnd={handlePlaybackEnd}
    />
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
