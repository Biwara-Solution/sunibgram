<script lang="ts" module>
  import Head from '#lib/features/admin/Head.svelte';
  import Label from '#lib/features/admin/Label.svelte';
  import List from '#lib/features/admin/List.svelte';
  import { exactTime, FEEDBACK_STATUS, statusTexts } from '#lib/features/admin/parts.ts';
  import { useAdminList } from '#lib/features/admin/useAdmin.svelte.ts';
  import { getFeedback, type Feedback } from '#lib/features/admin/feedback/api.ts';
  import { timeAgo } from '#lib/platform/time/time.ts';
  import FeedbackSheet from '#lib/features/admin/feedback/FeedbackSheet.svelte';

  const KIND = { bug: 'Bug', feature_request: 'Idea' };
</script>

<script lang="ts">
  const list = useAdminList('feedback', getFeedback);
  let open = $state<Feedback>();
</script>

{#snippet messageCell(f: Feedback)}
  <button type="button" class="adm-open is-cut" onclick={() => (open = f)}>
    {f.body.trim().split('\n')[0]}
  </button>
  <small class="is-phone">
    {KIND[f.type]}, {f.author.username}
  </small>
{/snippet}

{#snippet whenCell(f: Feedback)}
  <time title={exactTime(f.created_at)}>{timeAgo(f.created_at)}</time>
{/snippet}

{#snippet statusCell(f: Feedback)}
  <Label {...FEEDBACK_STATUS[f.status]} />
{/snippet}

<Head title="Feedback" />
<List
  {list}
  name={['message', 'messages']}
  search="Search feedback"
  filter={{ label: 'Status', options: statusTexts(FEEDBACK_STATUS) }}
  rowKey={(f) => f.id}
  empty="What students send from Settings shows here."
  columns={[
    {
      title: 'Message',
      width: 42,
      cell: messageCell,
    },
    { title: 'Kind', width: 12, wide: true, text: (f) => KIND[f.type] },
    { title: 'From', width: 14, wide: true, text: (f) => f.author.username },
    { title: 'When', width: 14, wide: true, cell: whenCell },
    { title: 'Status', width: 18, cell: statusCell },
  ]}
/>
{#if open}
  <FeedbackSheet item={open} onClose={() => (open = undefined)} />
{/if}
