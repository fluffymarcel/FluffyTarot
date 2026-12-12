<script lang="ts">
  import {
    spriteTrackDuration, yumikoStyles, type SpriteAtlas, type YumikoAnimationState, type YumikoDirection, type YumikoStyle, type YumikoStyleDefinition,
  } from '../yumiko-animation';

  let { style, state = 'idle', direction = 'right', runOnce = false, onPlaybackEnd }: {
    style: YumikoStyle;
    state?: YumikoAnimationState;
    direction?: YumikoDirection;
    runOnce?: boolean;
    onPlaybackEnd?: (state: 'running' | 'jump', outcome: 'finished' | 'cancelled') => void;
  } = $props();
  let definition: YumikoStyleDefinition = $derived(yumikoStyles[style]);
  let { atlas, idle, walk, running, jump } = $derived(definition);
  let jumpConsumed = $state(false);
  let jumping = $derived(state === 'jump' && !jumpConsumed && jump !== undefined);
  let completingState = $derived(jumping ? 'jump' : state === 'running' && runOnce && running?.[direction] ? 'running' : undefined);
  let track = $derived.by(() => {
    if (jumping) return jump ?? idle;
    if (state === 'running') return running?.[direction] ?? idle;
    if (state === 'walk') return walk ?? idle;
    return idle;
  });
  let sprite = $state<HTMLSpanElement>();

  // A new jump is armed only after the caller leaves the jump state.
  $effect(() => {
    if (state !== 'jump') jumpConsumed = false;
  });

  function position(column: number, row: number, { columns, rows }: SpriteAtlas): string {
    // Background-position percentages are relative to the image's overflow.
    return `${100 * column / Math.max(1, columns - 1)}% ${100 * row / Math.max(1, rows - 1)}%`;
  }

  $effect(() => {
    const element = sprite;
    const frames = track.frames;
    const completing = completingState;
    if (!element || frames.length < 2 || typeof element.animate !== 'function') return;

    const duration = spriteTrackDuration(track);
    let elapsed = 0;
    const keyframes: Keyframe[] = frames.map(({ column, durationMs }) => {
      const offset = elapsed / duration;
      elapsed += durationMs;
      return { offset, backgroundPosition: position(column, track.row, atlas), easing: 'steps(1, end)' };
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

    function updateMotion(): void {
      cancelPlayback();
      if (motion.matches) {
        if (completing === 'jump') jumpConsumed = true;
        return;
      }

      const playback = element?.animate(keyframes, {
        duration,
        iterations: completing ? 1 : Infinity,
        fill: completing ? 'forwards' : 'none',
      });
      animation = playback;
      if (completing && playback) {
        playback.onfinish = () => {
          if (animation !== playback) return;
          if (completing === 'jump') jumpConsumed = true;
          onPlaybackEnd?.(completing, 'finished');
        };
        playback.oncancel = () => {
          if (animation !== playback) return;
          animation = undefined;
          if (completing === 'jump') jumpConsumed = true;
          onPlaybackEnd?.(completing, 'cancelled');
        };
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
  bind:this={sprite}
  style:aspect-ratio={`${atlas.cellWidth} / ${atlas.cellHeight}`}
  style:background-image={`url("${atlas.url}")`}
  style:background-size={`${atlas.columns * 100}% ${atlas.rows * 100}%`}
  style:background-position={position(track.frames[0]?.column ?? 0, track.row, atlas)}
  aria-hidden="true"
></span>

<style>
  .sprite {
    display: block;
    width: clamp(64px, 11vw, 96px);
    max-width: 100%;
    background-repeat: no-repeat;
  }
</style>
