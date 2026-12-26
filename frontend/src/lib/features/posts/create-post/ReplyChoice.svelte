<script lang="ts">
  import { REPLY_CHOICES } from '#lib/features/posts/reply-permission/api.ts';
  import Icon from '#lib/ui/icon/Icon.svelte';
  import Menu from '#lib/ui/menu/Menu.svelte';
  import MenuItem from '#lib/ui/menu/MenuItem.svelte';

  let { value = $bindable() }: { value: string } = $props();
</script>

<Menu label="Who can reply" align="start" width={300}>
  {#snippet trigger(props)}
    <button {...props} class="button is-plain">
      {REPLY_CHOICES.find((r) => r.value === value)?.label}
      <Icon name="ChevronDown" size={17} />
    </button>
  {/snippet}
  {#each REPLY_CHOICES as choice (choice.value)}
    <MenuItem
      checked={value === choice.value}
      icon={value === choice.value ? 'Check' : undefined}
      iconSize={18}
      onSelect={() => (value = choice.value)}
    >
      {choice.label}
    </MenuItem>
  {/each}
</Menu>
