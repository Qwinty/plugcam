<script lang="ts">
  import * as api from "./api";
  import { parse, type Inline } from "./markdown";

  let { source, repo }: { source: string; repo?: string } = $props();
  const blocks = $derived(parse(source, repo));
</script>

{#snippet spans(parts: Inline[])}
  {#each parts as part}
    {#if part.kind === "strong"}<strong>{@render spans(part.inline)}</strong>
    {:else if part.kind === "em"}<em>{@render spans(part.inline)}</em>
    {:else if part.kind === "code"}<code>{part.text}</code>
    {:else if part.kind === "link"}<a
        href={part.href}
        onclick={(e) => {
          e.preventDefault();
          api.openUrl(part.href);
        }}>{part.text}</a>
    {:else}{part.text}{/if}
  {/each}
{/snippet}

<div class="md">
  {#each blocks as block}
    {#if block.kind === "h"}
      <h3>{@render spans(block.inline)}</h3>
    {:else if block.kind === "p"}
      <p>{@render spans(block.inline)}</p>
    {:else if block.kind === "ul"}
      <ul>
        {#each block.items as item}<li>{@render spans(item)}</li>{/each}
      </ul>
    {:else}
      <ol>
        {#each block.items as item}<li>{@render spans(item)}</li>{/each}
      </ol>
    {/if}
  {/each}
</div>

<style>
  .md {
    font-size: 13px;
    line-height: 1.5;
    text-wrap: pretty;
  }
  .md > :first-child {
    margin-top: 0;
  }
  .md > :last-child {
    margin-bottom: 0;
  }
  h3 {
    margin: 14px 0 4px;
    font-size: 13px;
    font-weight: 600;
  }
  p {
    margin: 6px 0;
  }
  ul,
  ol {
    margin: 6px 0;
    padding-inline-start: 20px;
  }
  li + li {
    margin-top: 3px;
  }
  code {
    font-family: "Cascadia Mono", Consolas, monospace;
    font-size: 12px;
    padding: 1px 4px;
    border-radius: 4px;
    background: var(--control-hover);
  }
  a {
    color: var(--accent-text);
  }
</style>
