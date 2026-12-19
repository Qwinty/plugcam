<script lang="ts" generics="T extends string | number">
  // A row of mutually exclusive options (radio group).
  import { rovingTarget } from "./roving";

  let {
    options,
    value,
    label,
    onchange,
  }: {
    options: { value: T; label: string; title?: string; disabled?: boolean }[];
    value: T;
    label: string;
    onchange: (v: T) => void;
  } = $props();

  const buttons: (HTMLButtonElement | undefined)[] = [];
  const activeTab = $derived.by(() => {
    const selected = options.findIndex((o) => o.value === value && !o.disabled);
    return selected !== -1 ? selected : options.findIndex((o) => !o.disabled);
  });

  function onKey(e: KeyboardEvent, index: number) {
    if (e.ctrlKey || e.altKey || e.metaKey) return;
    const next = rovingTarget(
      e.key,
      index,
      options.map((o) => !o.disabled),
      "horizontal",
    );
    if (next === null) return;
    e.preventDefault();
    buttons[next]?.focus();
    const opt = options[next];
    if (opt && opt.value !== value) onchange(opt.value);
  }
</script>

<div class="seg" role="radiogroup" aria-label={label}>
  {#each options as o, i (o.value)}
    <button
      type="button"
      role="radio"
      bind:this={buttons[i]}
      aria-checked={o.value === value}
      tabindex={i === activeTab ? 0 : -1}
      class:on={o.value === value}
      disabled={o.disabled}
      title={o.title}
      onkeydown={(e) => onKey(e, i)}
      onclick={() => o.value !== value && onchange(o.value)}>{o.label}</button>
  {/each}
</div>

<style>
  /* Outer radius 8 = inner 6 + 2 padding. */
  .seg {
    display: flex;
    padding: 2px;
    gap: 2px;
    border-radius: 8px;
    background: var(--control);
    border: 1px solid var(--stroke);
  }
  button {
    position: relative;
    flex: 1 1 auto;
    min-width: 0;
    min-height: 30px;
    padding: 2px 6px 4px;
    border: 1px solid transparent;
    border-radius: 6px;
    background: transparent;
    color: var(--text);
    font: inherit;
    overflow-wrap: anywhere;
    text-wrap: balance;
    cursor: pointer;
    transition:
      scale 160ms var(--ease-out),
      background-color var(--dur-fast) var(--ease-out),
      border-color var(--dur-fast) var(--ease-out),
      box-shadow var(--dur-fast) var(--ease-out);
  }
  @media (hover: hover) {
    button:hover:not(:disabled):not(.on) {
      background: var(--control-hover);
    }
  }
  button:not(:disabled):active {
    scale: var(--press-scale);
  }
  button.on {
    background: var(--seg-active);
    border-color: var(--control-border);
    border-top-color: var(--control-border-top);
    border-bottom-color: var(--control-border-bottom);
    box-shadow: 0 1px 2px var(--shadow);
    font-weight: 600;
  }
  button.on::after {
    content: "";
    position: absolute;
    inset-inline: 0;
    margin-inline: auto;
    bottom: 2px;
    width: 16px;
    height: 2px;
    border-radius: 999px;
    background: var(--accent);
    opacity: 0.9;
    pointer-events: none;
  }
  button.on:disabled::after {
    opacity: 0.4;
  }
  button:disabled {
    color: var(--text-3);
    cursor: default;
  }
  button:focus-visible {
    outline: 2px solid var(--focus-ring);
    outline-offset: -2px;
  }
  @media (forced-colors: active) {
    button.on {
      forced-color-adjust: none;
      border-color: Highlight;
      background: Highlight;
      color: HighlightText;
    }
    button.on::after {
      background: HighlightText;
    }
    button.on:focus-visible {
      outline-color: CanvasText;
    }
  }
</style>
