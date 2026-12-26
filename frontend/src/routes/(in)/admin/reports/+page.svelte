<script lang="ts" module>
  import Head from '#lib/features/admin/Head.svelte';
  import Label from '#lib/features/admin/Label.svelte';
  import List from '#lib/features/admin/List.svelte';
  import ReportSheet from '#lib/features/admin/reports/ReportSheet.svelte';
  import { exactTime, REPORT_STATUS, statusTexts } from '#lib/features/admin/parts.ts';
  import { useAdminList } from '#lib/features/admin/useAdmin.svelte.ts';
  import { getReports, type Report } from '#lib/features/admin/reports/api.ts';
  import { timeAgo } from '#lib/platform/time/time.ts';

  const KIND = { person: 'Account', post: 'Post', reply: 'Reply' };

  function nameOf({ about, person }: Report) {
    const who = person?.username ?? 'a deleted account';
    return about === 'person' ? `${KIND.person} ${who}` : `${KIND[about]} by ${who}`;
  }
</script>

<script lang="ts">
  const list = useAdminList('reports', getReports);
  let open = $state<Report>();
  const next = $derived(list.query.data?.data.find((r) => r.status === 'pending' && r.id !== open?.id));
</script>

{#snippet whatWasReportedCell(r: Report)}
  <button type="button" class="adm-open" onclick={() => (open = r)}>
    {nameOf(r)}
  </button>
  <span class="adm-line">{r.text || (r.has_media ? 'Only photos' : r.explanation)}</span>
  <small class="is-phone">
    {r.type}, by {r.reporter.username || 'a deleted account'}
  </small>
{/snippet}

{#snippet whenCell(r: Report)}
  <time title={exactTime(r.created_at)}>{timeAgo(r.created_at)}</time>
{/snippet}

{#snippet statusCell(r: Report)}
  <Label {...REPORT_STATUS[r.status]} />
{/snippet}

<Head title="Reports" />
<List
  {list}
  name={['report', 'reports']}
  search="Search reports"
  filter={{ label: 'Status', options: statusTexts(REPORT_STATUS) }}
  rowKey={(r) => r.id}
  empty="New ones show here, oldest first."
  columns={[
    {
      title: 'What was reported',
      width: 36,
      cell: whatWasReportedCell,
    },
    { title: 'Type', width: 15, wide: true, text: (r) => r.type },
    { title: 'Reported by', width: 18, wide: true, text: (r) => r.reporter.username || 'Deleted account' },
    { title: 'When', width: 13, wide: true, cell: whenCell },
    { title: 'Status', width: 18, cell: statusCell },
  ]}
/>
{#if open}
  {#key open.id}
    <ReportSheet report={open} onNext={next && (() => (open = next))} onClose={() => (open = undefined)} />
  {/key}
{/if}
