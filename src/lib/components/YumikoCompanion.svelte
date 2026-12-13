<script lang="ts">
  import { onMount } from 'svelte';
  import {
    spriteTrackDuration, yumikoStyles, type YumikoAnimationState, type YumikoDirection, type YumikoReaction, type YumikoStyle,
    type YumikoStyleDefinition,
  } from '../yumiko-animation';
  import YumikoSprite from './YumikoSprite.svelte';

  let { style, label, waiting = false, working = false, failedRequest, reviewReadingId }: {
    style: YumikoStyle;
    label: string;
    waiting?: boolean;
    working?: boolean;
    failedRequest?: number;
    reviewReadingId?: string;
  } = $props();
  let lane = $state<HTMLDivElement>();
  let position = $state(0);
  let reducedMotion = $state(true);
  let canAnimate = $state(false);
  let run = $state.raw<{
    animation: Animation;
    from: number;
    to: number;
    direction: YumikoDirection;
    movementFinished: boolean;
    spriteFinished: boolean;
  }>();
  let greeting = $state(false);
  let jumping = $state(false);
  let handledFailure = $state<number>();
  let handledReview = $state<string>();
  let failurePending = $derived(
    canAnimate && !reducedMotion && failedRequest !== undefined && failedRequest !== handledFailure,
  );
  let reviewPending = $derived(
    canAnimate && !reducedMotion && reviewReadingId !== undefined && reviewReadingId !== handledReview,
  );
  let spriteState = $derived.by((): YumikoAnimationState => {
    if (greeting) return 'waving';
    if (run) return 'running';
    if (jumping) return 'jump';
    if (reviewPending) return 'review';
    if (failurePending) return 'failed';
    if (working) return 'working';
    return waiting ? 'waiting' : 'idle';
  });

  $effect(() => {
    if (canAnimate && reducedMotion) {
      handledFailure = failedRequest;
      handledReview = reviewReadingId;
    }
  });

  function stopSequence(): void {
    const current = run;
    run = undefined;
    greeting = false;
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
      if (reducedMotion) {
        handledFailure = failedRequest;
        handledReview = reviewReadingId;
        stopSequence();
      }
    }

    // A failure that predates this appearance should not be replayed.
    handledFailure = failedRequest;
    canAnimate = typeof Element.prototype.animate === 'function';
    updateMotion();
    greeting = !reducedMotion && canAnimate;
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

  function handlePlaybackEnd(state: 'running' | YumikoReaction, outcome: 'finished' | 'cancelled'): void {
    if (state === 'running' && run) {
      if (outcome === 'cancelled') {
        stopSequence();
        return;
      }
      run.spriteFinished = true;
      advanceAfterRun();
    } else if (state === 'jump') {
      jumping = false;
    } else if (state === 'waving') {
      greeting = false;
    } else if (state === 'failed') {
      handledFailure = failedRequest;
    } else if (state === 'review') {
      handledReview = reviewReadingId;
    }
  }

  function startRun({ currentTarget: button }: MouseEvent & { currentTarget: HTMLButtonElement }): void {
    if (greeting || run || jumping || failurePending || reviewPending || reducedMotion || !lane || typeof button.animate !== 'function') return;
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
    aria-disabled={reducedMotion || greeting || failurePending || reviewPending}
    onclick={startRun}
    style:left={`${position * 100}%`}
    style:transform={`translateX(${-position * 100}%)`}
  >
    <YumikoSprite
      {style}
      state={spriteState}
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
