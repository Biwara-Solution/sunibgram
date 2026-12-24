<script lang="ts">
  import type { Snippet } from 'svelte';
  import Problem from '#lib/ui/state/Problem.svelte';
  import { offWhile } from '#lib/ui/form/offWhile.ts';
  import DialogShell from './DialogShell.svelte';

  interface Props {
    title: string;
    text?: string | Snippet;
    /** Repeats the action, for example "Delete post". */
    ok: string;
    danger?: boolean;
    /** A second answer, between Cancel and the action. */
    other?: { label: string; onClick: () => void };
    /** In place of "Cancel". */
    no?: string;
    busy?: boolean;
    error?: string;
    /** The reader has to type this first. Only for actions that delete a lot. */
    typeToConfirm?: string;
    /** Fields that belong to the question. */
    children?: Snippet;
    onOk: () => void;
    onClose: () => void;
  }
  /** A question before an action that is hard to undo. */
  let { title, text, ok, danger, other, no = 'Cancel', busy = false, error, typeToConfirm, children, onOk, onClose }: Props = $props();
  const id = $props.id();
  let typed = $state('');
</script>

<DialogShell labelledBy={id} width={420} {onClose}>
  <form
    class="ask"
    onsubmit={(e) => {
      e.preventDefault();
      onOk();
    }}
  >
    <h2 {id}>{title}</h2>
    {#if text}
      <p>{#if typeof text === 'string'}{text}{:else}{@render text()}{/if}</p>
    {/if}
    {@render children?.()}
    {#if typeToConfirm}
      <label class="field">
        <span>Type <b>{typeToConfirm}</b> to confirm</span>
        <input bind:value={typed} autocomplete="off" />
      </label>
    {/if}
    {#if error}<Problem>{error}</Problem>{/if}
    <div class="ask-buttons">
      <button type="button" class="button" onclick={onClose}>{no}</button>
      {#if other}<button type="button" class="button" onclick={other.onClick}>{other.label}</button>{/if}
      <button
        type="submit"
        class={['button', danger ? 'is-danger' : 'is-solid']}
        {...offWhile(busy || (!!typeToConfirm && typed.trim() !== typeToConfirm))}
      >
        {ok}
      </button>
    </div>
  </form>
</DialogShell>
