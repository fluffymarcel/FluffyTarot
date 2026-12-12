<script lang="ts">
  import {
    yumikoStyles, type SpriteAtlas, type YumikoAnimationState, type YumikoDirection, type YumikoStyle, type YumikoStyleDefinition,
  } from '../yumiko-animation';

  let { style, state = 'idle', direction = 'right' }: {
    style: YumikoStyle;
    state?: YumikoAnimationState;
    direction?: YumikoDirection;
  } = $props();
  let definition: YumikoStyleDefinition = $derived(yumikoStyles[style]);
  let { atlas, idle, walk, running } = $derived(definition);
  let track = $derived((state === 'running' ? running?.[direction] : state === 'walk' ? walk : idle) ?? idle);
  let sprite = $state<HTMLSpanElement>();

  function position(column: number, row: number, { columns, rows }: SpriteAtlas): string {
    // Background-position percentages are relative to the image's overflow.
    return `${100 * column / Math.max(1, columns - 1)}% ${100 * row / Math.max(1, rows - 1)}%`;
  }

  $effect(() => {
    const element = sprite;
    const frames = track.frames;
    if (!element || frames.length < 2 || typeof element.animate !== 'function') return;

    const duration = frames.reduce((total, frame) => total + frame.durationMs, 0);
    let elapsed = 0;
    const keyframes: Keyframe[] = frames.map(({ column, durationMs }) => {
      const offset = elapsed / duration;
      elapsed += durationMs;
      return { offset, backgroundPosition: position(column, track.row, atlas), easing: 'steps(1, end)' };
    });
    keyframes.push({ offset: 1, backgroundPosition: keyframes[0].backgroundPosition });

    const motion = window.matchMedia('(prefers-reduced-motion: reduce)');
    let animation: Animation | undefined;

    function updateMotion(): void {
      animation?.cancel();
      animation = motion.matches ? undefined : element?.animate(keyframes, { duration, iterations: Infinity });
    }

    updateMotion();
    motion.addEventListener('change', updateMotion);
    return () => {
      motion.removeEventListener('change', updateMotion);
      animation?.cancel();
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
