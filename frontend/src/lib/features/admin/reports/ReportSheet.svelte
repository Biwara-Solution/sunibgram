<script lang="ts" module>
  import { toast } from 'svelte-sonner';
  import Ask from '#lib/ui/dialog/Ask.svelte';
  import { errorText } from '#lib/platform/errors/errorText.ts';
  import { useAdminAction, useAdminQuery } from '#lib/features/admin/useAdmin.svelte.ts';
  import { offWhile } from '#lib/ui/form/offWhile.ts';
  import { getReport, removeReportedPost, setReportStatus, type Report, type ReportStatus } from './api.ts';
  import { timeAgo } from '#lib/platform/time/time.ts';
  import Card from '#lib/features/admin/Card.svelte';
  import Failed from '#lib/features/admin/Failed.svelte';
  import Loading from '#lib/features/admin/Loading.svelte';
  import Reported from './Reported.svelte';
  import Sheet from '#lib/features/admin/Sheet.svelte';
  import { exactTime, REPORT_STATUS } from '#lib/features/admin/parts.ts';

  const TEXT = {
    person: 'The account that was reported',
    post: 'The post as students see it',
    reply: 'The reply with the post it answers',
  };
</script>

<script lang="ts">
  import Problem from '#lib/ui/state/Problem.svelte';
  interface ReportSheetProps {
    report: Report;
    /** Opens the next report that waits. Missing when there is none. */
    onNext?: () => void;
    onClose: () => void;
  }
  let { report: row, onNext, onClose }: ReportSheetProps = $props();
  const adminQueryResult = useAdminQuery(
    () => ['report', row.id],
    (token) => getReport(row.id, token),
  );
  const { data: report, error, isError, refetch } = $derived(adminQueryResult);
  let asking = $state(false);
  const undo = useAdminAction((id: string, token) => setReportStatus(id, 'pending', token));
  const close = useAdminAction(
    (status: ReportStatus, token) => setReportStatus(row.id, status, token),
    { quiet: true },
  );
  const remove = useAdminAction(
    (_: void, token) => removeReportedPost(row.id, token),
    { quiet: true },
  );
  const closeWith = (status: 'resolved' | 'rejected') => {
    // Read before the sheet closes: its props are gone after that.
    const { id, about } = row;
    close.mutate(status, {
      onSuccess: () => {
        onClose();
        toast(
          status === 'resolved'
            ? 'Report solved'
            : about === 'person'
              ? 'Report rejected'
              : `Report rejected, ${about} stays`,
          {
            action: { label: 'Undo', onClick: () => undo.mutate(id) },
          },
        );
      },
    });
  };
  const kind = $derived(row.about === 'reply' ? 'reply' : 'post');
  const problem = $derived(close.error && errorText(close.error, "Couldn't save. Try again."));
  const before = $derived(
    report && [
      [`Reports about ${report.person?.username ?? 'this account'}`, report.other_reports.toLocaleString('en')] as [
        string,
        string,
      ],
      ...(report.about === 'person'
        ? []
        : [[`Reports about this ${kind}`, report.same_post.toLocaleString('en')] as [string, string]]),
    ],
  );
</script>

<Sheet title="Check a report" text={TEXT[row.about]} {onClose}>
  {#snippet footer()}
    {#if report}
      {#if report.status === 'pending'}
        {#if problem}
          <Problem>
            {problem}
          </Problem>
        {/if}
        <button type="button" class="button" {...offWhile(close.isPending)} onclick={() => closeWith('rejected')}>
          Reject report
        </button>
        {#if report.post}
          <button type="button" class="button is-danger" {...offWhile(close.isPending)} onclick={() => (asking = true)}>
            Remove {kind}
          </button>
        {:else}
          <button
            type="button"
            class="button is-solid"
            {...offWhile(close.isPending)}
            onclick={() => closeWith('resolved')}
          >
            Mark solved
          </button>
        {/if}
      {:else}
        <p>
          {report.closed_by ?? 'An admin'}
          {close.isError || remove.isError ? 'already closed' : 'closed'} this report{report.closed_at
            ? ` ${timeAgo(report.closed_at)}`
            : ''}.
        </p>
        {#if onNext}
          <button type="button" class="button" onclick={onNext}> Next report</button>
        {/if}
      {/if}
    {/if}
  {/snippet}
  {#if isError && !report}
    <Failed title="Couldn't load the report" {error} retry={() => void refetch()} />
  {:else if !report}
    <Loading name="the report" />
  {:else}
    <Reported {report} />
    <Card
      title="Report"
      facts={[
        ['Type', report.type],
        ['Reported by', report.reporter.username || 'Deleted account'],
        ['Sent', exactTime(report.created_at)],
        ['Status', REPORT_STATUS[report.status].text],
      ]}
    >
      {#if report.explanation}
        <p class="adm-quote">{report.explanation}</p>
      {/if}
    </Card>
    <Card title="Before this" facts={before} />
  {/if}
  {#if asking}
    <Ask
      title={`Remove this ${kind}?`}
      text="The author gets a notice with the reason. This cannot be undone."
      ok={`Remove ${kind}`}
      danger
      busy={remove.isPending}
      error={remove.isError ? errorText(remove.error, `Couldn't remove the ${kind}. Try again.`) : undefined}
      onOk={() => {
        const done = `${kind === 'reply' ? 'Reply' : 'Post'} removed, report solved`;
        remove.mutate(undefined, {
          onSuccess: () => {
            onClose();
            toast(done);
          },
        });
      }}
      onClose={() => (asking = false)}
    />
  {/if}
</Sheet>
