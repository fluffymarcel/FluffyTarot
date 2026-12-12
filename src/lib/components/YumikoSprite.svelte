<script lang="ts">
  import {
    spriteTrackDuration, yumikoStyles, type SpriteAtlas, type YumikoAnimationState, type YumikoDirection, type YumikoStyle, type YumikoStyleDefinition,
  } from '../yumiko-animation';

  let { style, state = 'idle', direction = 'right' }: {
    style: YumikoStyle;
    state?: YumikoAnimationState;
    direction?: YumikoDirection;
  } = $props();
  let definition: YumikoStyleDefinition = $derived(yumikoStyles[style]);
  let { atlas, idle, walk, running, jump } = $derived(definition);
  let jumpConsumed = $state(false);
  let jumping = $derived(state === 'jump' && !jumpConsumed && jump !== undefined);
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
    const oneShot = jumping;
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
      backgroundPosition: keyframes[oneShot ? keyframes.length - 1 : 0].backgroundPosition,
    });

    const motion = window.matchMedia('(prefers-reduced-motion: reduce)');
    let animation: Animation | undefined;

    function updateMotion(): void {
      animation?.cancel();
      animation = undefined;
      if (motion.matches) {
        if (oneShot) jumpConsumed = true;
        return;
      }

      const playback = element?.animate(keyframes, {
        duration,
        iterations: oneShot ? 1 : Infinity,
        fill: oneShot ? 'forwards' : 'none',
      });
      animation = playback;
      if (oneShot && playback) {
        playback.onfinish = () => {
          if (animation === playback) jumpConsumed = true;
        };
      }
    }

    updateMotion();
    motion.addEventListener('change', updateMotion);
    return () => {
      motion.removeEventListener('change', updateMotion);
      animation?.cancel();
      animation = undefined;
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
