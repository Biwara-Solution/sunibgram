<script lang="ts">
  import { untrack } from 'svelte';
  import Modal from '#lib/ui/dialog/Modal.svelte';
  import { useFaculties } from '#lib/features/people/faculty/useFaculties.svelte.ts';
  import type { PostFilters } from './api.ts';
  import { DAYS } from './searchFilters.ts';

  interface SearchFiltersProps {
    filters: PostFilters;
    onChange: (filters: PostFilters) => void;
    onClose: () => void;
  }
  let { filters, onChange, onClose }: SearchFiltersProps = $props();
  const faculties = useFaculties();
  let faculty = $state(untrack(() => filters.faculty ?? ''));
</script>

<Modal title="Filters" width={420} {onClose}>
  <form
    class="search-filters"
    onsubmit={(e) => {
      e.preventDefault();
      const chosen = Object.fromEntries(new FormData(e.currentTarget)) as Record<keyof PostFilters, string>;
      onChange({ ...chosen, from: chosen.from.trim().replace(/^@/, '') });
    }}
  >
    <label class="field">
      <b>Faculty</b>
      <select name="faculty" value={faculty} onchange={(e) => (faculty = e.currentTarget.value)} data-autofocus>
        <option value="">Any faculty</option>
        {#each faculties.data ?? [] as { faculty_id, faculty_name } (faculty_id)}
          <option value={String(faculty_id)}>
            {faculty_name}
          </option>
        {/each}
      </select>
      {#if faculties.isError}
        <small class="error-text">
          Couldn't load faculties.
          <button type="button" class="link" onclick={() => void faculties.refetch()}> Try again</button>
        </small>
      {/if}
    </label>
    <label class="field">
      <b>Posted</b>
      <select name="days" value={filters.days ?? ''}>
        <option value="">Any time</option>
        {#each Object.entries(DAYS) as [days, label] (days)}
          <option value={days}>
            {label}
          </option>
        {/each}
      </select>
    </label>
    <label class="field">
      <b>From</b>
      <input
        name="from"
        value={filters.from}
        placeholder="Username"
        autocomplete="off"
        autocapitalize="none"
        maxlength={50}
      />
    </label>
    <div>
      <button type="submit" class="button is-solid"> Show results</button>
      <button type="button" class="button" onclick={() => onChange({})}> Clear filters</button>
    </div>
  </form>
</Modal>
