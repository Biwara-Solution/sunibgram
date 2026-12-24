<script lang="ts">
  import { toast } from 'svelte-sonner';
  import Card from '#lib/features/admin/Card.svelte';
  import Sheet from '#lib/features/admin/Sheet.svelte';
  import { exactTime, FEEDBACK_STATUS } from '#lib/features/admin/parts.ts';
  import DialogShell from '#lib/ui/dialog/DialogShell.svelte';
  import Icon from '#lib/ui/icon/Icon.svelte';
  import Menu from '#lib/ui/menu/Menu.svelte';
  import MenuItem from '#lib/ui/menu/MenuItem.svelte';
  import PhotoStage from '#lib/ui/photo/PhotoStage.svelte';
  import Problem from '#lib/ui/state/Problem.svelte';
  import { errorText } from '#lib/platform/errors/errorText.ts';
  import { useAdminAction } from '#lib/features/admin/useAdmin.svelte.ts';
  import { offWhile } from '#lib/ui/form/offWhile.ts';
  import { setFeedbackStatus, type Feedback, type FeedbackStatus } from './api.ts';

  let { item, onClose }: { item: Feedback; onClose: () => void } = $props();
  let photo = $state<number>();
  const change = useAdminAction(
    (status: FeedbackStatus, token) => setFeedbackStatus(item.id, status, token),
    { quiet: true },
  );
  const images = $derived(item.images ?? []);
</script>

{#snippet fromCell()}
  <a href={`/profile/${item.author.user_id}`} class="adm-open">{item.author.username}</a>
{/snippet}

<Sheet title={item.type === 'bug' ? 'Bug' : 'Idea'} text="Opened from the list" {onClose}>
  {#snippet footer()}
    {#if change.isError}
      <Problem>
        {errorText(change.error, "Couldn't save. Try again.")}
      </Problem>
    {/if}
    <Menu label="Status" width={200}>
      {#snippet trigger(props)}
        <button {...props} class="button" {...offWhile(change.isPending)}>
          Change status<Icon name="ChevronDown" size={16} />
        </button>
      {/snippet}
      {#each Object.keys(FEEDBACK_STATUS) as FeedbackStatus[] as status (status)}
        <MenuItem
          checked={item.status === status}
          onSelect={() =>
            change.mutate(status, {
              onSuccess: () => {
                onClose();
                toast(`Status is now ${FEEDBACK_STATUS[status].text}`);
              },
            })}
        >
          {FEEDBACK_STATUS[status].text}
        </MenuItem>
      {/each}
    </Menu>
  {/snippet}
  <Card title="Message">
    <p class="adm-quote">{item.body}</p>
    {#if images.length > 0}
      <div class="adm-photos">
        {#each images as url, i (url)}
          <button type="button" aria-label={`Open picture ${i + 1} of ${images.length}`} onclick={() => (photo = i)}>
            <img src={url} alt="" width={120} height={120} loading="lazy" />
          </button>
        {/each}
      </div>
    {/if}
  </Card>
  <Card
    title="Details"
    facts={[
      ['From', fromCell],
      ['Sent', exactTime(item.created_at)],
      ['Status', FEEDBACK_STATUS[item.status].text],
    ]}
  />
  {#if photo !== undefined}
    <DialogShell label="Picture" class="viewer" onClose={() => (photo = undefined)}>
      <PhotoStage
        photos={images.map((url) => ({ url, alt: `Picture from ${item.author.username}` }))}
        start={photo}
        onClose={() => (photo = undefined)}
      />
    </DialogShell>
  {/if}
</Sheet>
