<script lang="ts">
  import Names from '#lib/features/admin/names/Names.svelte';
  import { FACULTIES } from '#lib/features/admin/names/api.ts';
</script>

<Names
  title="Faculties"
  text="The name students see beside their own."
  id="faculties"
  list={FACULTIES}
  name={['faculty', 'faculties']}
  search="Search faculties"
  about={{ title: 'Students', width: 28, text: (faculty) => (faculty.count ?? 0).toLocaleString('en') }}
  add={{ text: 'Students can pick it after you save.', example: 'Faculty of Economics' }}
  inUse="Students still belong to it."
/>
