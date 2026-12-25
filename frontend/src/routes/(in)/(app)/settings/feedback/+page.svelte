<script lang="ts" module>
  import { createMutation } from '@tanstack/svelte-query';
  import { toast } from 'svelte-sonner';
  import Attachments from '#lib/features/posts/create-post/Attachments.svelte';
  import { MAX_FILES, prepareFiles, type Attachment } from '#lib/features/posts/create-post/parts.ts';
  import Page from '#lib/features/navigation/page/Page.svelte';
  import Empty from '#lib/ui/state/Empty.svelte';
  import Icon from '#lib/ui/icon/Icon.svelte';
  import { errorText } from '#lib/platform/errors/errorText.ts';
  import { offWhile } from '#lib/ui/form/offWhile.ts';
  import { FEEDBACK_MAX, sendFeedback, type FeedbackType } from '#lib/features/feedback/send-feedback/feedback.ts';
  import { sendOnce } from '#lib/platform/api/sendOnce.ts';
  import { auth } from '#lib/platform/session/auth.svelte.ts';

  const MAX_MB = 5;
</script>

<script lang="ts">
  import Problem from '#lib/ui/state/Problem.svelte';
  let input = $state<HTMLInputElement>();
  let type = $state<FeedbackType>('bug');
  let text = $state('');
  let files = $state<Attachment[]>([]);
  let preparing = $state(false);
  const once = sendOnce();
  const send = createMutation(() => ({
    mutationFn: () => {
      const chosen = files.map((f) => f.file);
      return once([type, text, chosen], (key) => sendFeedback(type, text, chosen, auth.token!, key));
    },
    onSuccess: () => {
      files.forEach((f) => URL.revokeObjectURL(f.url));
      text = '';
      files = [];
    },
  }));
  const addFiles = async (chosen: File[]) => {
    preparing = true;
    const ready = await prepareFiles(chosen, MAX_MB).finally(() => (preparing = false));
    if (files.length + ready.length > MAX_FILES) toast(`Up to ${MAX_FILES} pictures.`);
    files = [...files, ...ready].slice(0, MAX_FILES);
  };
</script>

{#if send.isSuccess}
  <Page title="Send feedback" back="/settings">
    <div role="status">
      <Empty icon="Check" title="Sent. Thank you" text="An admin will read it.">
        <button type="button" class="button" onclick={() => send.reset()}> Send another</button>
      </Empty>
    </div>
  </Page>
{:else}
  <Page title="Send feedback" back="/settings">
    <form
      class="edit-profile"
      onsubmit={(e) => {
        e.preventDefault();
        send.mutate();
      }}
    >
      <label class="field">
        What is it about?<select value={type} onchange={(e) => (type = e.currentTarget.value as FeedbackType)}>
          <option value="bug">Something is broken</option>
          <option value="feature_request">An idea for the app</option>
        </select>
      </label>
      <label class="field">
        {type === 'bug' ? 'What happened?' : 'What is your idea?'}
        <textarea
          rows={5}
          maxlength={FEEDBACK_MAX}
          value={text}
          placeholder={type === 'bug' ? 'What did you do, and what did you expect?' : 'What would it help you do?'}
          oninput={(e) => (text = e.currentTarget.value)}></textarea>
      </label>
      {#if files.length > 0}
        <Attachments
          {files}
          onRemove={(id) => {
            URL.revokeObjectURL(files.find((f) => f.id === id)!.url);
            files = files.filter((f) => f.id !== id);
          }}
        />
      {/if}
      <div>
        <button
          type="button"
          class="button"
          {...offWhile(preparing || files.length >= MAX_FILES)}
          onclick={() => input?.click()}
        >
          <Icon name="ImagePlus" size={18} />Add a screenshot
        </button>
        <input
          bind:this={input}
          type="file"
          hidden
          multiple
          accept="image/jpeg,image/png,image/webp"
          onchange={(e) => {
            void addFiles([...(e.currentTarget.files ?? [])]);
            e.currentTarget.value = '';
          }}
        />
        <small>Up to {MAX_FILES} pictures.</small>
      </div>
      {#if send.isError}
        <Problem>
          {errorText(send.error, 'Not sent. Your text is still here. Try again.')}
        </Problem>
      {/if}
      <button
        type="submit"
        class="button is-solid"
        {...offWhile(!text.trim() || files.some((f) => f.problem) || preparing || send.isPending)}
      >
        Send feedback
      </button>
    </form>
  </Page>
{/if}
