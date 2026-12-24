<script lang="ts" module>
  import { goto } from '$app/navigation';
  import { toast } from 'svelte-sonner';
  import FieldProblem from '#lib/components/shared/FieldProblem.svelte';
  import { problemProps } from '#lib/components/shared/fieldProblem.ts';
  import { errorText } from '#lib/errorText.ts';
  import { useAdminAction } from '#lib/hooks/useAdmin.svelte.ts';
  import { offWhile } from '#lib/offWhile.ts';
  import { answerEvent, type EventAnswer, type EventToReview } from '#lib/services/admin.ts';

  const NOTE_MAX = 1000;

  const DONE = { approve: 'Event approved', decline: 'Event declined', revision: 'The organiser got your note' };
</script>

<script lang="ts">
  let { event }: { event: EventToReview } = $props();
  let field = $state<HTMLTextAreaElement>();
  let note = $state('');
  let problem = $state<string>();
  const answer = useAdminAction(
    (kind: EventAnswer, token) => answerEvent(event, kind, note.trim(), token),
    { quiet: true },
  );
  const isWaiting = $derived(event.status === 'pending');
  const send = (kind: EventAnswer) => {
    if (kind !== 'approve' && !note.trim()) {
      problem = 'Write a note first.';
      field?.focus();
      return;
    }
    answer.mutate(kind, {
      onSuccess: () => {
        toast(DONE[kind]);
        void goto('/admin/events');
      },
      onError: (error) => (problem = errorText(error, "Couldn't save. Try again.")),
    });
  };
</script>

{#if !isWaiting && event.status !== 'approved'}
  <p class="adm-quote">
    {event.status === 'revision'
      ? 'The organiser has to change the event first. Then it comes back here.'
      : 'Nothing to decide here any more.'}
  </p>
{:else}
  <div class="adm-decision">
    <label class="field">
      Note to the organiser<textarea
        bind:this={field}
        value={note}
        rows={4}
        maxlength={NOTE_MAX}
        placeholder={isWaiting
          ? 'Needed when you decline or ask for changes'
          : 'What has to change. Students cannot see the event until then.'}
        oninput={(e) => {
          note = e.currentTarget.value;
          problem = undefined;
        }}
        {...problemProps('note-problem', problem)}></textarea>
      <FieldProblem id="note-problem" text={problem} />
    </label>
    <div class="adm-buttons">
      {#if isWaiting}
        <button type="button" class="button is-danger" {...offWhile(answer.isPending)} onclick={() => send('decline')}>
          Decline
        </button>
      {/if}
      <button type="button" class="button" {...offWhile(answer.isPending)} onclick={() => send('revision')}>
        Ask for changes
      </button>
      {#if isWaiting}
        <button type="button" class="button is-solid" {...offWhile(answer.isPending)} onclick={() => send('approve')}>
          Approve
        </button>
      {/if}
    </div>
  </div>
{/if}
