<script lang="ts">
  import { toast } from 'svelte-sonner';
  import Card from '#lib/components/admin/Card.svelte';
  import Sheet from '#lib/components/admin/Sheet.svelte';
  import { exactTime, FEEDBACK_STATUS } from '#lib/components/admin/parts.ts';
  import DialogShell from '#lib/components/ui/DialogShell.svelte';
  import Icon from '#lib/components/ui/Icon.svelte';
  import Menu from '#lib/components/ui/Menu.svelte';
  import MenuItem from '#lib/components/ui/MenuItem.svelte';
  import PhotoStage from '#lib/components/ui/PhotoStage.svelte';
  import Problem from '#lib/components/ui/Problem.svelte';
  import { errorText } from '#lib/errorText.ts';
  import { useAdminAction } from '#lib/hooks/useAdmin.svelte.ts';
  import { offWhile } from '#lib/offWhile.ts';
  import { setFeedbackStatus, type Feedback, type FeedbackStatus } from '#lib/services/admin.ts';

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
