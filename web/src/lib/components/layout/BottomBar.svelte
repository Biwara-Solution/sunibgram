<script lang="ts">
  import Icon from '#lib/components/ui/Icon.svelte';
  import { compose } from '#lib/stores/compose.svelte.ts';
  import NavLink from './NavLink.svelte';
  import { ACTIVITY, HOME, MESSAGES, PROFILE } from './navItems.ts';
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
