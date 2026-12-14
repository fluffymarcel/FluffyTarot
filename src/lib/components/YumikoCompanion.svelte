<script lang="ts">
  import { onMount } from 'svelte';
  import {
    spriteTrackDuration, yumikoStyles, type YumikoAnimationState, type YumikoDirection, type YumikoReaction, type YumikoStyle,
    type YumikoStyleDefinition,
  } from '../yumiko-animation';
  import YumikoSprite from './YumikoSprite.svelte';

  let { style, label, resetLabel, waiting = false, working = false, failedRequest, reviewReadingId }: {
    style: YumikoStyle;
    label: string;
    resetLabel: string;
    waiting?: boolean;
    working?: boolean;
    failedRequest?: number;
    reviewReadingId?: string;
  } = $props();
  let lane = $state<HTMLDivElement>();
  const scaleKey = 'fluffytarrot.yumiko-scale.v1';
  let scale = $state(loadScale());
  const atlas = $derived(yumikoStyles[style].atlas);
  const positionKey = 'fluffytarrot.yumiko-position.v1';
  const [savedHorizontal, savedVertical] = loadPosition();
  let position = $state(savedHorizontal);
  let vertical = $state(savedVertical);
  let drag: { id: number; x: number; y: number; offsetX: number; offsetY: number; mode: 'press' | 'drag' | 'resize'; mouse: boolean } | undefined;
  let suppressClick = false;

  function clamp(value: number): number {
    return Math.max(0, Math.min(1, value));
  }

  function rememberPosition(): void {
    try { localStorage.setItem(positionKey, JSON.stringify([position, vertical])); }
    catch { /* Moving still works for this session. */ }
  }

  function place(button: HTMLButtonElement, left: number, top: number): void {
    if (!lane) return;
    const area = lane.getBoundingClientRect();
    const sprite = button.getBoundingClientRect();
    const width = area.width - sprite.width;
    const height = area.height - sprite.height;
    position = width > 0 ? clamp((left - area.left) / width) : 0;
    vertical = height > 0 ? clamp((top - area.top) / height) : 0;
  }

  function beginDrag(event: PointerEvent & { currentTarget: HTMLButtonElement }): void {
    if (!event.isPrimary || event.button !== 0) return;
    const button = event.currentTarget;
    const box = button.getBoundingClientRect();
    suppressClick = false;
    drag = { id: event.pointerId, x: event.clientX, y: event.clientY,
      offsetX: event.clientX - box.left, offsetY: event.clientY - box.top, mode: 'press', mouse: event.pointerType === 'mouse' };
    button.setPointerCapture(event.pointerId);
  }

  function moveDrag(event: PointerEvent & { currentTarget: HTMLButtonElement }): void {
    if (!drag || drag.id !== event.pointerId || drag.mode === 'resize') return;
    if (drag.mode === 'press') {
      if (Math.hypot(event.clientX - drag.x, event.clientY - drag.y) < 5) return;
      stopSequence();
      drag.mode = 'drag';
      suppressClick = true;
    }
    place(event.currentTarget, event.clientX - drag.offsetX, event.clientY - drag.offsetY);
  }

  function finishDrag(event: PointerEvent): void {
    if (drag?.id !== event.pointerId) return;
    if (drag.mode === 'drag') rememberPosition();
    drag = undefined;
  }

  function loadScale(): number {
    try {
      const saved = localStorage.getItem(scaleKey);
      const value = saved === null ? 1 : Number(saved);
      return Number.isFinite(value) ? Math.max(.65, Math.min(2.25, value)) : 1;
    } catch { return 1; }
  }

  function resizeWithWheel(event: WheelEvent): void {
    if (!drag?.mouse || drag.mode === 'drag' || !(event.buttons & 1) || !event.deltaY || event.ctrlKey) return;
    event.preventDefault();
    if (drag.mode === 'press') stopSequence();
    drag.mode = 'resize';
    suppressClick = true;
    scale = Math.max(.65, Math.min(2.25, Math.round((scale - Math.sign(event.deltaY) * .1) * 100) / 100));
    try { localStorage.setItem(scaleKey, String(scale)); } catch { /* Apply in memory. */ }
  }

  function moveByKey(event: KeyboardEvent & { currentTarget: HTMLButtonElement }): void {
    const direction: Record<string, [number, number]> = {
      ArrowLeft: [-16, 0], ArrowRight: [16, 0], ArrowUp: [0, -16], ArrowDown: [0, 16],
    };
    const offset = Object.hasOwn(direction, event.key) ? direction[event.key] : undefined;
    if (!offset || event.altKey || event.ctrlKey || event.metaKey || drag || !lane) return;
    event.preventDefault();
    stopSequence();
    const area = lane.getBoundingClientRect();
    const sprite = event.currentTarget.getBoundingClientRect();
    const width = area.width - sprite.width;
    const height = area.height - sprite.height;
    if (width > 0) position = clamp(position + offset[0] / width);
    if (height > 0) vertical = clamp(vertical + offset[1] / height);
    rememberPosition();
  }

  function resetPosition(): void {
    stopSequence();
    position = 0;
    vertical = 0;
    rememberPosition();
  }
  let reducedMotion = $state(true);
  let canAnimate = $state(false);
  let run = $state.raw<{
    animation: Animation;
    from: number;
    direction: YumikoDirection;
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
  const reactionKey = $derived(spriteState === 'review' ? reviewReadingId : spriteState === 'failed' ? failedRequest : undefined);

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

    const progress = current.animation.effect?.getComputedTiming().progress ?? 0;
    const destination = current.direction === 'right' ? 1 : 0;
    position = current.from + (destination - current.from) * progress;
    current.animation.cancel();
  }

  function loadPosition(): [number, number] {
    try {
      const saved: unknown = JSON.parse(localStorage.getItem(positionKey) ?? 'null');
      if (Array.isArray(saved) && saved.length === 2 && saved.every(Number.isFinite)) {
        return [clamp(saved[0]), clamp(saved[1])];
      }
    } catch { /* A missing or invalid position uses the default. */ }
    return [0, 0];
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
    const element = lane;
    element?.addEventListener('wheel', resizeWithWheel, { passive: false });
    motion.addEventListener('change', updateMotion);
    return () => {
      element?.removeEventListener('wheel', resizeWithWheel);
      motion.removeEventListener('change', updateMotion);
      stopSequence();
    };
  });

  function handlePlaybackEnd(state: 'running' | YumikoReaction, key?: string | number): void {
    if (state !== spriteState || key !== reactionKey) return;
    if (state === 'jump') jumping = false;
    else if (state === 'waving') greeting = false;
    else if (state === 'failed') handledFailure = failedRequest;
    else if (state === 'review') handledReview = reviewReadingId;
  }

  function startRun(event: MouseEvent & { currentTarget: HTMLButtonElement }): void {
    if (suppressClick && event.detail !== 0) {
      suppressClick = false;
      return;
    }
    const button = event.currentTarget;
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
        { left: `${from * 100}%`, transform: `translate(${-from * 100}%, ${-vertical * 100}%)` },
        { left: `${to * 100}%`, transform: `translate(${-to * 100}%, ${-vertical * 100}%)` },
      ],
      { duration: spriteTrackDuration(track), fill: 'forwards', easing: 'linear' },
    );
    run = { animation, from, direction };
    void animation.finished.then(() => {
      if (run?.animation !== animation) return;
      run = undefined;
      position = to;
      animation.cancel();
      jumping = !reducedMotion && (yumikoStyles[style].jump?.frames.length ?? 0) > 1;
    }, () => {
      if (run?.animation === animation) stopSequence();
    });
  }
</script>

<div class="lane" bind:this={lane}
  style:--yumiko-scale={scale} style:--yumiko-ratio={atlas.cellHeight / atlas.cellWidth}>
  <button
    class="companion"
    type="button"
    aria-label={label}
    aria-keyshortcuts="ArrowUp ArrowDown ArrowLeft ArrowRight"
    onclick={startRun}
    onkeydown={moveByKey}
    onpointerdown={beginDrag}
    onpointermove={moveDrag}
    onpointerup={finishDrag}
    onpointercancel={finishDrag}
    onlostpointercapture={finishDrag}
    style:left={`${position * 100}%`}
    style:top={`${vertical * 100}%`}
    style:transform={`translate(${-position * 100}%, ${-vertical * 100}%)`}
  >
    <YumikoSprite
      {style}
      fitted
      state={spriteState}
      direction={run?.direction}
      runOnce
      playbackKey={reactionKey}
      onPlaybackEnd={handlePlaybackEnd}
    />
  </button>
</div>
<button class="reset-position" type="button" onclick={resetPosition}>{resetLabel}</button>

<style>
  .lane {
    --yumiko-width: calc(clamp(64px, 11vw, 96px) * var(--yumiko-scale));
    position: relative;
    overflow: hidden;
    min-height: max(7.25rem, calc(var(--yumiko-width) * var(--yumiko-ratio) + 1.5rem));
  }
  .companion {
    position: absolute;
    display: block;
    width: var(--yumiko-width);
    max-width: 100%;
    padding: 0;
    border: 0;
    border-radius: 8px;
    background: transparent;
    cursor: grab;
    touch-action: none;
    user-select: none;
  }
  .companion:focus-visible { outline-offset: -3px; }
  .companion:active { cursor: grabbing; }
  .reset-position {
    display: block;
    margin-block-end: var(--space-2);
    padding: var(--space-1) var(--space-2);
    border: var(--border-width-default) solid var(--color-control-border);
    border-radius: var(--radius-small);
    background: var(--color-control-background);
    color: var(--color-control-text);
    cursor: pointer;
  }
</style>
