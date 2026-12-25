<script lang="ts">
  import Names from '#lib/features/admin/names/Names.svelte';
  import { REPORT_TYPES } from '#lib/features/admin/names/api.ts';
</script>

<Names
  title="Report types"
  text="The choices a student gets after pressing Report."
  id="report-types"
  list={REPORT_TYPES}
  name={['type', 'types']}
  search="Search report types"
  about={{ title: 'Shown to students as', width: 46, text: (type) => type.text }}
  add={{ text: 'Students can pick it after you save.', example: 'Scam' }}
  inUse="Reports still point to it."
  textLabel="Shown to students as"
/>
