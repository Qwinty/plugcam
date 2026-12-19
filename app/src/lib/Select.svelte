<script lang="ts">
  // WinUI 3 ComboBox popover with an optional leading icon and full keyboard/typeahead support.
  import { tick, type Snippet } from "svelte";
  import { ChevronDown } from "@lucide/svelte";
  import {
    computeListboxPosition,
    nextListboxIndex,
    openListboxIndex,
    typeaheadMatch,
    type ListboxPlacement,
    type TypeaheadState,
  } from "./listbox";

  let {
    value,
    options,
    label,
    icon,
    onchange,
  }: {
    value: string;
    options: { value: string; label: string }[];
    label: string;
    icon?: Snippet;
    onchange: (v: string) => void;
  } = $props();

  const uid = $props.id();
  const listId = `${uid}-list`;
  const optionId = (index: number) => `${uid}-opt-${index}`;

  let open = $state(false);
  let activeIndex = $state(-1);
  let placement = $state<ListboxPlacement | null>(null);
  let triggerEl = $state<HTMLButtonElement>();
  let listEl = $state<HTMLDivElement>();
  let typeahead: TypeaheadState = { query: "", lastAt: 0 };

  const selectedIndex = $derived(options.findIndex((o) => o.value === value));
  const selectedLabel = $derived(selectedIndex >= 0 ? options[selectedIndex].label : "");
  const optionsMeta = $derived(JSON.stringify(options.map((o) => ({ value: o.value, label: o.label }))));

  function scrollActiveIntoView(index: number) {
    const item = listEl?.children[index] as HTMLElement | undefined;
    item?.scrollIntoView({ block: "nearest" });
  }

  async function openList(index: number) {
    if (!triggerEl || options.length === 0) return;
    placement = computeListboxPosition(
      triggerEl.getBoundingClientRect(),
      { width: window.innerWidth, height: window.innerHeight },
      options.length,
    );
    activeIndex = Math.max(0, Math.min(index, options.length - 1));
    typeahead = { query: "", lastAt: 0 };
    open = true;
    await tick();
    scrollActiveIntoView(activeIndex);
  }

  function close(restoreFocus = false) {
    if (!open) return;
    open = false;
    activeIndex = -1;
    typeahead = { query: "", lastAt: 0 };
    if (restoreFocus) triggerEl?.focus();
  }

  function commit(index: number, restoreFocus = true) {
    const opt = options[index];
    close(restoreFocus);
    if (opt && opt.value !== value) onchange(opt.value);
  }

  function toggle() {
    if (open) close(true);
    else openList(selectedIndex >= 0 ? selectedIndex : 0);
  }

  function onTriggerKeyDown(e: KeyboardEvent) {
    if (e.ctrlKey || e.metaKey) return;
    if (!open) {
      if (e.altKey) {
        if (e.key === "ArrowDown") {
          e.preventDefault();
          openList(selectedIndex >= 0 ? selectedIndex : 0);
        }
        return;
      }
      const target = openListboxIndex(e.key, selectedIndex, options.length);
      if (target !== null) {
        e.preventDefault();
        openList(target);
      }
      return;
    }

    if (e.altKey) {
      if (e.key === "ArrowUp") {
        e.preventDefault();
        close(true);
      }
      return;
    }
    if (e.key === "Escape") {
      e.preventDefault();
      e.stopPropagation();
      close(true);
      return;
    }
    if (e.key === "Tab") {
      close(false);
      return;
    }
    if (e.key === "Enter" || e.key === " ") {
      e.preventDefault();
      if (activeIndex >= 0) commit(activeIndex, true);
      else close(true);
      return;
    }
    const next = nextListboxIndex(e.key, activeIndex, options.length);
    if (next !== null) {
      e.preventDefault();
      activeIndex = next;
      scrollActiveIntoView(next);
      return;
    }
    if (e.key.length === 1) {
      e.preventDefault();
      const result = typeaheadMatch(
        options.map((o) => o.label),
        activeIndex,
        typeahead,
        e.key,
        performance.now(),
      );
      typeahead = result.state;
      if (result.index !== null) {
        activeIndex = result.index;
        scrollActiveIntoView(result.index);
      }
    }
  }

  $effect(() => {
    if (!open) return;
    if (options.length === 0) close(false);
    else if (activeIndex >= options.length) activeIndex = options.length - 1;
  });

  $effect(() => {
    if (!open) return;
    const onPointerDown = (e: PointerEvent) => {
      const target = e.target as Node | null;
      if (!target) return;
      if (triggerEl?.contains(target) || listEl?.contains(target)) return;
      close(false);
    };
    const onScroll = (e: Event) => {
      const target = e.target as Node | null;
      if (target && listEl && (target === listEl || listEl.contains(target))) return;
      close(false);
    };
    const onDismiss = () => close(false);

    window.addEventListener("pointerdown", onPointerDown, true);
    window.addEventListener("scroll", onScroll, true);
    window.addEventListener("resize", onDismiss);
    window.addEventListener("blur", onDismiss);
    return () => {
      window.removeEventListener("pointerdown", onPointerDown, true);
      window.removeEventListener("scroll", onScroll, true);
      window.removeEventListener("resize", onDismiss);
      window.removeEventListener("blur", onDismiss);
    };
  });
</script>

<button
  bind:this={triggerEl}
  type="button"
  class="select"
  class:has-icon={!!icon}
  role="combobox"
  aria-label={label}
  aria-haspopup="listbox"
  aria-expanded={open}
  aria-controls={open ? listId : undefined}
  aria-activedescendant={open && activeIndex >= 0 ? optionId(activeIndex) : undefined}
  title={label}
  data-value={value}
  data-options={optionsMeta}
  onclick={toggle}
  onkeydown={onTriggerKeyDown}>
  {#if icon}<span class="lead" aria-hidden="true">{@render icon()}</span>{/if}
  <span class="label">{selectedLabel}</span>
  <ChevronDown size={16} class="chevron" aria-hidden="true" />
</button>

{#if open && placement}
  <div
    bind:this={listEl}
    id={listId}
    class="listbox"
    class:above={placement.placement === "above"}
    role="listbox"
    aria-label={label}
    style:left="{placement.left}px"
    style:top={placement.top !== null ? `${placement.top}px` : undefined}
    style:bottom={placement.bottom !== null ? `${placement.bottom}px` : undefined}
    style:width="{placement.width}px"
    style:max-height="{placement.maxHeight}px">
    {#each options as o, i (o.value)}
      <button
        type="button"
        id={optionId(i)}
        role="option"
        tabindex="-1"
        class="option"
        class:active={i === activeIndex}
        aria-selected={o.value === value}
        onpointerenter={() => (activeIndex = i)}
        onmousedown={(e) => e.preventDefault()}
        onclick={() => commit(i, true)}>
        <span class="opt-label">{o.label}</span>
      </button>
    {/each}
  </div>
{/if}

<style>
  .select {
    display: flex;
    align-items: center;
    gap: 8px;
    width: 100%;
    min-width: 0;
    height: 32px;
    padding-inline: 12px 10px;
    border-radius: 6px;
    border: 1px solid var(--control-border);
    border-top-color: var(--control-border-top);
    border-bottom-color: var(--control-border-bottom);
    background: var(--control);
    color: var(--text);
    font: inherit;
    text-align: start;
    cursor: pointer;
    transition: background-color var(--dur-fast) var(--ease-out);
  }
  .select.has-icon {
    padding-inline-start: 10px;
    gap: 10px;
  }
  @media (hover: hover) {
    .select:hover {
      background: var(--control-hover);
    }
  }
  .select:active {
    background: var(--control-pressed);
  }
  .select:focus-visible {
    outline: 2px solid var(--focus-ring);
    outline-offset: 1px;
  }
  .lead {
    flex: none;
    display: grid;
    color: var(--text-2);
    pointer-events: none;
  }
  .label {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    white-space: nowrap;
    text-overflow: ellipsis;
  }
  .select :global(.chevron) {
    flex: none;
    color: var(--text-2);
    pointer-events: none;
    transition: rotate var(--dur-fast) var(--ease-out);
  }
  .select[aria-expanded="true"] :global(.chevron) {
    rotate: 180deg;
  }

  .listbox {
    position: fixed;
    z-index: 50;
    box-sizing: border-box;
    padding: 4px;
    overflow-y: auto;
    overscroll-behavior: contain;
    border-radius: 8px;
    border: 1px solid var(--flyout-border);
    background: var(--flyout-bg);
    box-shadow: var(--flyout-shadow);
    opacity: 1;
    translate: 0 0;
    transition:
      opacity var(--dur-fast) var(--ease-out),
      translate var(--dur-fast) var(--ease-out);
  }
  @starting-style {
    .listbox {
      opacity: 0;
      translate: 0 -4px;
    }
    .listbox.above {
      translate: 0 4px;
    }
  }

  .option {
    position: relative;
    display: flex;
    align-items: center;
    width: 100%;
    min-height: 32px;
    padding: 5px 10px 5px 12px;
    border: 0;
    border-radius: 4px;
    background: transparent;
    color: var(--text);
    font: inherit;
    text-align: start;
    cursor: pointer;
    transition: background-color var(--dur-fast) var(--ease-out);
  }
  .option + .option {
    margin-top: 2px;
  }
  .opt-label {
    min-width: 0;
    overflow: hidden;
    white-space: nowrap;
    text-overflow: ellipsis;
  }
  .option[aria-selected="true"] {
    background: color-mix(in srgb, var(--text) 5%, transparent);
    font-weight: 500;
  }
  .option[aria-selected="true"]::before {
    content: "";
    position: absolute;
    inset-inline-start: 2px;
    top: 50%;
    translate: 0 -50%;
    width: 3px;
    height: 16px;
    border-radius: 999px;
    background: var(--accent);
  }
  .option.active {
    background: color-mix(in srgb, var(--text) 7%, transparent);
  }
  .option[aria-selected="true"].active {
    background: color-mix(in srgb, var(--text) 9%, transparent);
  }

  @media (forced-colors: active) {
    .select {
      border-color: ButtonBorder;
    }
    .listbox {
      border-color: CanvasText;
      background: Canvas;
    }
    .option[aria-selected="true"],
    .option.active {
      forced-color-adjust: none;
      background: Highlight;
      color: HighlightText;
    }
    .option[aria-selected="true"]::before {
      background: HighlightText;
    }
  }
</style>
