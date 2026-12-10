<script lang="ts" module>
  let sequence = 0;
</script>

<script lang="ts">
  // The microphone icon whose capsule fills from the bottom with the live voice level.
  let { size = 20, level, hot, stage = false }: {
    size?: number;
    /** 0..1, already smoothed. */
    level: number;
    /** Loud: the fill turns to the warning color. */
    hot: boolean;
    /** Sits on the always-dark stage rather than on the theme's surface. */
    stage?: boolean;
  } = $props();

  const clipId = `mic-glyph-${++sequence}`;
</script>

<svg
  class="lucide mic-glyph"
  class:hot
  class:stage
  width={size}
  height={size}
  viewBox="0 0 24 24"
  fill="none"
  stroke="currentColor"
  stroke-linecap="round"
  stroke-linejoin="round"
  aria-hidden="true">
  <defs><clipPath id={clipId}><rect x="9" y="2" width="6" height="13" rx="3" /></clipPath></defs>
  <rect class="base" x="9" y="2" width="6" height="13" rx="3" stroke="none" />
  <rect class="fill" x="9" y={15 - 13 * level} width="6" height={13 * level} clip-path="url(#{clipId})" stroke="none" />
  <path d="M12 19v3" />
  <path d="M19 10v2a7 7 0 0 1-14 0v-2" />
  <rect x="9" y="2" width="6" height="13" rx="3" />
</svg>

<style>
  .base {
    fill: currentColor;
    opacity: 0.16;
  }
  .fill {
    fill: currentColor;
    transition-property: fill;
    transition-duration: 120ms;
  }
  .stage .fill {
    fill: #60cdff;
  }
  .hot .fill {
    fill: var(--warn);
  }
  .stage.hot .fill {
    fill: #fce100;
  }
</style>
