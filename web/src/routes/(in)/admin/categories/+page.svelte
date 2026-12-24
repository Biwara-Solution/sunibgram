<script lang="ts">
  import Names from '#lib/components/admin/Names.svelte';
  import { CATEGORIES } from '#lib/services/admin.ts';
</script>

<Names
  title="Categories"
  text="Used to sort communities."
  id="categories"
  list={CATEGORIES}
  name={['category', 'categories']}
  search="Search categories"
  about={{ title: 'Communities', width: 28, text: (category) => (category.count ?? 0).toLocaleString('en') }}
  add={{ text: 'Communities can pick it after you save.', example: 'Photography' }}
  inUse="Communities still use it."
/>
