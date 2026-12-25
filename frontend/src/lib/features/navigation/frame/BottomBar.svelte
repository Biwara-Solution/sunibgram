<script lang="ts">
  import Icon from '#lib/ui/icon/Icon.svelte';
  import { compose } from '#lib/features/posts/create-post/compose.svelte.ts';
  import NavLink from '#lib/features/navigation/NavLink.svelte';
  import { ACTIVITY, HOME, MESSAGES, PROFILE } from '#lib/features/navigation/navItems.ts';
</script>

<nav aria-label="Main" class="bottom-bar">
  <NavLink item={{ ...HOME, label: 'Home' }} size={25} />
  <NavLink item={MESSAGES} size={25} />
  <button type="button" aria-label="New post" class="is-new" onclick={() => compose.open()}>
    <Icon name="Plus" size={25} />
  </button>
  <NavLink item={ACTIVITY} size={25} />
  <NavLink item={PROFILE} size={25} />
</nav>
