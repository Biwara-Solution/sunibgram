<script lang="ts">
  import type { Snippet } from 'svelte';

  /** A box with a title and rows of facts, or any other content. A fact without a value is still loading. */
  let { title, facts, children }: { title: string; facts?: [string, string | Snippet | undefined][]; children?: Snippet } =
    $props();
  const id = $props.id();
</script>

<section class="adm-card" aria-labelledby={id}>
  <h2 {id}>{title}</h2>
  {@render children?.()}
  {#if facts}
    <dl>
      {#each facts as [name, value] (name)}
        <div>
          <dt>{name}</dt>
          <dd>
            {#if value === undefined}
              <span class="bone" style:width="32px" style:height="16px"></span>
            {:else if typeof value === 'string'}
              {value}
            {:else}
              {@render value()}
            {/if}
          </dd>
        </div>
      {/each}
    </dl>
  {/if}
</section>
