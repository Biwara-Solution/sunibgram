<script lang="ts">
  import { toast } from 'svelte-sonner';
  import Modal from '#lib/components/ui/Modal.svelte';
  import { useReportPost, useReportUser, useViolations } from '#lib/hooks/useReports.svelte.ts';
  import { offWhile } from '#lib/offWhile.ts';

  /** For a post or an account. */
  let { target, onClose }: { target: { post: number } | { user: number }; onClose: () => void } = $props();
  const reasons = useViolations();
  const reportPost = useReportPost();
  const reportUser = useReportUser();
  let reason = $state('');
  let note = $state('');
  const busy = $derived(reportPost.isPending || reportUser.isPending);
  const failed = $derived(reportPost.isError || reportUser.isError);
  const send = () => {
    const done = {
      onSuccess: () => {
        toast('Report sent');
        onClose();
      },
    };
    const shared = { violation_id: reason, explanation: note.trim() };
    if ('post' in target) reportPost.mutate({ ...shared, reported_post_id: target.post }, done);
    else reportUser.mutate({ ...shared, reported_user_id: target.user }, done);
  };
</script>

<Modal title="Report" width={460} {onClose}>
  {#snippet footer()}
    <button type="button" class="button is-solid" style:width="100%" {...offWhile(!reason || busy)} onclick={send}>
      Send report
    </button>
  {/snippet}
  <div style:padding="16px 20px">
    <fieldset class="choices">
      <legend>What is wrong with it?</legend>
      {#if reasons.isLoading}
        <span class="bone" style:height="220px"></span>
      {/if}
      {#if reasons.isError}
        <p role="alert" class="error-text">
          Couldn't load the list.
          <button type="button" class="link" onclick={() => void reasons.refetch()}>Try again</button>
        </p>
      {/if}
      {#each reasons.data?.data ?? [] as v (v.id)}
        <label class="choice">
          <input type="radio" name="reason" value={v.id} checked={reason === v.id} onchange={() => (reason = v.id)} />
          {v.name}
        </label>
      {/each}
    </fieldset>
    {#if reason}
      <label class="field" style:margin-top="8px">
        <span>Anything we should know? (optional)</span>
        <textarea rows={3} maxlength={2000} value={note} oninput={(e) => (note = e.currentTarget.value)}></textarea>
      </label>
    {/if}
    {#if failed}
      <p role="alert" class="error-text">Couldn't send the report. Try again.</p>
    {/if}
  </div>
</Modal>
