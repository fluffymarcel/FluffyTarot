<script lang="ts">
  import {
    spriteTrackDuration, yumikoStyles, type YumikoAnimationState, type YumikoDirection, type YumikoReaction, type YumikoStyle, type YumikoStyleDefinition,
  } from '../yumiko-animation';

  let { style, state: animationState = 'idle', direction = 'right', runOnce = false, fitted = false, playbackKey, onPlaybackEnd }: {
    style: YumikoStyle;
    state?: YumikoAnimationState;
    direction?: YumikoDirection;
    runOnce?: boolean;
    fitted?: boolean;
    playbackKey?: string | number;
    onPlaybackEnd?: (state: 'running' | YumikoReaction, key?: string | number) => void;
  } = $props();
  let definition: YumikoStyleDefinition = $derived(yumikoStyles[style]);
  let { atlas, idle, walk, running, jump, waving, failed, waiting, working, review } = $derived(definition);
  let columns = $derived(atlas.columns);
  let rows = $derived(atlas.rows);
  let consumedReaction = $state.raw<{ state: YumikoReaction; key?: string | number }>();
  let reaction = $derived(
    (animationState !== consumedReaction?.state || playbackKey !== consumedReaction?.key) && (animationState === 'waving' || animationState === 'failed' || animationState === 'review' || (animationState === 'jump' && jump !== undefined))
      ? animationState : undefined,
  );
  let completingState = $derived<'running' | YumikoReaction | undefined>(
    reaction ?? (animationState === 'running' && runOnce && running?.[direction] ? 'running' : undefined),
  );
  let track = $derived.by(() => {
    if (reaction === 'jump') return jump ?? idle;
    if (reaction === 'waving') return waving;
    if (reaction === 'failed') return failed;
    if (reaction === 'review') return review;
    if (animationState === 'running') return running?.[direction] ?? idle;
    if (animationState === 'waiting') return waiting;
    if (animationState === 'working') return working;
    if (animationState === 'walk') return walk ?? idle;
    return idle;
  });
  let sprite = $state<HTMLSpanElement>();

  // A completed reaction stays idle until the caller leaves that state.
  $effect(() => {
    if (animationState !== consumedReaction?.state || playbackKey !== consumedReaction?.key) consumedReaction = undefined;
  });

  function position(column: number, row: number): string {
    // Background-position percentages are relative to the image's overflow.
    return `${100 * column / Math.max(1, columns - 1)}% ${100 * row / Math.max(1, rows - 1)}%`;
  }

  $effect(() => {
    const element = sprite;
    const frames = track.frames;
    const completing = completingState;
    const key = playbackKey;
    if (!element) return;

    const duration = spriteTrackDuration(track);
    let elapsed = 0;
    const keyframes: Keyframe[] = frames.map(({ column, durationMs }) => {
      const offset = elapsed / duration;
      elapsed += durationMs;
      return { offset, backgroundPosition: position(column, track.row), easing: 'steps(1, end)' };
    });
    keyframes.push({
      offset: 1,
      backgroundPosition: keyframes[completing ? keyframes.length - 1 : 0].backgroundPosition,
    });

    const motion = window.matchMedia('(prefers-reduced-motion: reduce)');
    let animation: Animation | undefined;

    function cancelPlayback(): void {
      const playback = animation;
      animation = undefined;
      playback?.cancel();
    }

    function complete(): void {
      if (!completing) return;
      if (completing !== 'running') consumedReaction = { state: completing, key };
      onPlaybackEnd?.(completing, key);
    }

    function updateMotion(): void {
      cancelPlayback();
      if (motion.matches || frames.length < 2 || typeof element?.animate !== 'function') {
        complete();
        return;
      }
      try {
        const playback = element.animate(keyframes, {
          duration,
          iterations: completing ? 1 : Infinity,
          fill: completing ? 'forwards' : 'none',
        });
        animation = playback;
        void playback.finished.then(ended, ended);
        function ended(): void {
          if (animation === playback) complete();
        }
      } catch {
        complete();
      }
    }

    updateMotion();
    motion.addEventListener('change', updateMotion);
    return () => {
      motion.removeEventListener('change', updateMotion);
      cancelPlayback();
    };
  });
</script>

<span
  class="sprite"
  class:fitted
  bind:this={sprite}
  style:aspect-ratio={`${atlas.cellWidth} / ${atlas.cellHeight}`}
  style:background-image={`url("${atlas.url}")`}
  style:background-size={`${atlas.columns * 100}% ${atlas.rows * 100}%`}
  style:--sprite-position={position(track.frames[0]?.column ?? 0, track.row)}
  style:--idle-position={position(idle.frames[0]?.column ?? 0, idle.row)}
  aria-hidden="true"
></span>

<style>
  .sprite {
    display: block;
    width: clamp(64px, 11vw, 96px);
    max-width: 100%;
    background-position: var(--sprite-position);
    background-repeat: no-repeat;
  }

  .fitted { width: 100%; }

  @media (prefers-reduced-motion: reduce) {
    .sprite { background-position: var(--idle-position) !important; }
  }
</style>
