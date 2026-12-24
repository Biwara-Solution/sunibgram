<script lang="ts">
  import { DAYS } from '#lib/components/search/searchFilters.ts';
  import { useFaculties } from '#lib/hooks/useSearch.svelte.ts';
  import type { PostFilters } from '#lib/services/explore.ts';

  let { filters, onClear }: { filters: PostFilters; onClear: () => void } = $props();
  const query = useFaculties();
  const faculties = $derived(query.data);
  const faculty = $derived(
    filters.faculty &&
      (faculties?.find((f) => String(f.faculty_id) === filters.faculty)?.faculty_name ?? 'one faculty'),
  );
  const parts = $derived(
    [faculty, filters.days && DAYS[filters.days], filters.from && `from ${filters.from}`].filter(Boolean),
  );
</script>

<p class="search-active">
  <span>{parts.join(', ')}</span>
  <button type="button" class="button is-plain is-small" onclick={onClear}> Clear filters</button>
</p>
