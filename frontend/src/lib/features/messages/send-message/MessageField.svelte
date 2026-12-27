<script lang="ts">
  import { onDestroy, tick, untrack } from 'svelte';
  import Attachments from '#lib/features/posts/create-post/Attachments.svelte';
  import EmojiPanel from '#lib/features/posts/create-post/EmojiPanel.svelte';
  import { MAX_FILES, newId, prepareFiles, type Attachment } from '#lib/features/posts/create-post/parts.ts';
  import Icon from '#lib/ui/icon/Icon.svelte';
  import { errorText } from '#lib/platform/errors/errorText.ts';
  import { useEditMessage } from '#lib/features/messages/edit-message/useEditMessage.svelte.ts';
  import { canRecord, useRecorder } from '#lib/features/messages/voice-note/useRecorder.svelte.ts';
  import { sendTyping } from '#lib/platform/live/liveSocket.ts';
  import { offWhile } from '#lib/ui/form/offWhile.ts';
  import { nameOf } from '#lib/ui/text/names.ts';
  import { quoteText } from '#lib/features/messages/conversation/message.ts';
  import { addFitting, TOGETHER_MB, type Working } from './messageField.ts';
  import { minutes } from '#lib/features/messages/voice-note/voiceNote.ts';

  const MAX_LENGTH = 5000;

  const MAX_MB = 20;

  interface MessageFieldProps {
    roomId: number;
    name: string;
    working?: Working;
    onStopWorking: () => void;
    onSend: (draft: { text?: string; files?: Attachment[]; gif?: string }) => void;
  }
  let { roomId, name, working, onStopWorking, onSend }: MessageFieldProps = $props();
  let field = $state<HTMLTextAreaElement>();
  let input = $state<HTMLInputElement>();
  let recordButton = $state<HTMLButtonElement>();
  const noteId = $props.id();
  let text = $state('');
  let files = $state<Attachment[]>([]);
  let showEmoji = $state(false);
  let note = $state('');
  /** Files still being made ready. The message waits for them. */
  let preparing = $state(0);
  // This component is made again for each room.
  const id = untrack(() => roomId);
  const edit = useEditMessage(() => id);
  const voice = useRecorder((value) => (note = value));
  const editing = $derived(working?.on === 'edit' ? working.message : undefined);
  // Editing takes the field over. What was being written comes back afterwards.
  let draft = '';
  let editedId: number | undefined;
  $effect.pre(() => {
    const chatId = editing?.chat_id;
    untrack(() => {
      if (chatId === editedId) return;
      if (!editedId) draft = text;
      editedId = chatId;
      text = editing ? (editing.message ?? '') : draft;
    });
  });
  $effect(() => {
    void text;
    void voice.seconds;
    const box = field;
    if (!box) return;
    box.style.height = 'auto';
    box.style.height = `${box.scrollHeight + 2}px`;
  });
  // On a phone the keyboard only opens when the reader asks for it.
  $effect(() => {
    if (working || window.matchMedia('(min-width: 1000px) and (hover: hover)').matches) untrack(() => field)?.focus();
  });
  let typing: ReturnType<typeof setTimeout> | undefined;
  const stopTyping = () => {
    if (!typing) return;
    clearTimeout(typing);
    typing = undefined;
    sendTyping(id, false);
  };
  let toldAt = 0;
  const isTyping = () => {
    // Said again while it goes on, because the readers forget it after 6 seconds.
    if (!typing || Date.now() - toldAt > 3000) {
      sendTyping(id, true);
      toldAt = Date.now();
    }
    clearTimeout(typing);
    typing = setTimeout(stopTyping, 2000);
  };
  onDestroy(() => {
    if (typing) sendTyping(id, false);
    clearTimeout(typing);
  });
  const words = $derived(text.trim());
  const tooLong = $derived([...words].length - MAX_LENGTH);
  const broken = $derived(files.some((f) => f.problem));
  const isEmpty = $derived(!words && files.length === 0 && preparing === 0);
  const canSend = $derived(!isEmpty && tooLong <= 0 && !broken && !edit.isPending && (!!editing || preparing === 0));
  const send = () => {
    if (!canSend) return;
    stopTyping();
    note = '';
    showEmoji = false;
    if (!editing) {
      onSend({ text: words || undefined, files });
      text = '';
      files = [];
      return;
    }
    if (words === editing.message) return onStopWorking();
    edit.mutate(
      { chatId: editing.chat_id, message: words },
      {
        onSuccess: onStopWorking,
        onError: (error) => (note = errorText(error, "Couldn't save the change. Try again.")),
      },
    );
  };
  const addFiles = async (chosen: File[]) => {
    const room = MAX_FILES - files.length - preparing;
    const tooMany = chosen.length > room ? `Up to ${MAX_FILES} photos or videos.` : '';
    if (chosen.length === 0) return;
    note = tooMany;
    if (room <= 0) return;
    const taken = chosen.slice(0, room);
    preparing = preparing + taken.length;
    try {
      const ready = await prepareFiles(taken, MAX_MB);
      const all = addFitting(files, ready);
      if (all.length < files.length + ready.length) {
        note = `All files of a message together can be ${TOGETHER_MB} MB.`;
        ready.filter((f) => !all.includes(f)).forEach((f) => URL.revokeObjectURL(f.url));
      }
      files = all;
    } finally {
      preparing = preparing - taken.length;
    }
    field?.focus();
  };
  /** The row of the recording goes away with its buttons, so the keyboard goes back to the one that started it. */
  const stopRecording = async (onFile?: (file: File) => void) => {
    voice.stop(onFile);
    await tick();
    recordButton?.focus();
  };
  const insert = (emoji: string) => {
    const { selectionStart: from, selectionEnd: to } = field!;
    text = text.slice(0, from) + emoji + text.slice(to);
    requestAnimationFrame(() => field?.setSelectionRange(from + emoji.length, from + emoji.length));
  };
</script>

{#if voice.seconds !== null}
  <div class="message-field is-recording">
    <p role="timer">Recording, {minutes(voice.seconds)}</p>
    <button type="button" class="button" onclick={() => stopRecording()}> Delete</button>
    <button
      type="button"
      class="button is-solid"
      {@attach (button: HTMLButtonElement) => button.focus()}
      onclick={() =>
        stopRecording((file) =>
          onSend({ files: [{ id: newId(), file, url: URL.createObjectURL(file), isVideo: false }] }),
        )}
    >
      Send
    </button>
  </div>
{:else}
  <div class="message-field">
    {#if working}
      <div class="message-working">
        <p class="truncate">
          {editing
            ? 'Editing your message'
            : `Replying to ${nameOf(working.message.sender.username)}: ${quoteText(working.message)}`}
        </p>
        <button
          type="button"
          class="icon-button"
          aria-label={editing ? 'Stop editing' : 'Stop replying'}
          onclick={onStopWorking}
        >
          <Icon name="X" size={20} />
        </button>
      </div>
    {/if}
    {#if showEmoji}
      <EmojiPanel
        onEmoji={insert}
        onGif={editing
          ? undefined
          : ({ url }) => {
              showEmoji = false;
              onSend({ gif: url });
            }}
      />
    {/if}
    <Attachments
      files={editing ? [] : files}
      onRemove={(id) => {
        URL.revokeObjectURL(files.find((f) => f.id === id)!.url);
        files = files.filter((f) => f.id !== id);
      }}
    />
    {#if note || preparing > 0 || tooLong > 0}
      <p id={noteId} role="status" class={tooLong > 0 ? 'error-text' : 'part-note'}>
        {tooLong > 0 ? `${tooLong} over the limit` : preparing > 0 ? 'Preparing photos' : note}
      </p>
    {/if}
    <form
      onsubmit={(e) => {
        e.preventDefault();
        send();
      }}
    >
      {#if !editing}
        <button
          type="button"
          class="icon-button"
          aria-label="Add photos or video"
          title="Add photos or video"
          onclick={() => input!.click()}
        >
          <Icon name="ImagePlus" size={21} />
        </button>
      {/if}
      <input
        bind:this={input}
        type="file"
        hidden
        multiple
        accept="image/jpeg,image/png,image/webp,image/gif,video/mp4,video/quicktime"
        onchange={(e) => {
          void addFiles([...(e.currentTarget.files ?? [])]);
          e.currentTarget.value = '';
        }}
      />
      <button
        type="button"
        class="icon-button"
        aria-label="Add a GIF or emoji"
        title="Add a GIF or emoji"
        aria-expanded={showEmoji}
        onclick={() => (showEmoji = !showEmoji)}
      >
        <Icon name="Smile" size={21} />
      </button>
      <textarea
        bind:this={field}
        rows={1}
        value={text}
        aria-label={`Message ${name}`}
        aria-describedby={note || preparing > 0 || tooLong > 0 ? noteId : undefined}
        placeholder={`Message ${name}`}
        enterkeyhint="send"
        oninput={(e) => {
          text = e.currentTarget.value;
          if (editing) return;
          if (e.currentTarget.value) isTyping();
          else stopTyping();
        }}
        onpaste={(e) => {
          const pasted = [...(e.clipboardData?.files ?? [])];
          if (pasted.length === 0 || editing) return;
          e.preventDefault();
          void addFiles(pasted);
        }}
        onkeydown={(e) => {
          // Enter also ends a word in Japanese and Chinese keyboards.
          if (e.key === 'Enter' && !e.shiftKey && !e.isComposing) {
            e.preventDefault();
            send();
          }
          if (e.key === 'Escape') {
            if (showEmoji) showEmoji = false;
            else if (working) onStopWorking();
          }
        }}></textarea>
      {#if isEmpty && !editing && canRecord()}
        <button
          bind:this={recordButton}
          type="button"
          class="icon-button"
          aria-label="Record a voice note"
          title="Record a voice note"
          {...offWhile(voice.asking)}
          onclick={() => {
            note = '';
            showEmoji = false;
            void voice.start();
          }}
        >
          <Icon name="Mic" size={21} />
        </button>
      {:else}
        <button
          type="submit"
          class="icon-button is-send"
          aria-label={editing ? 'Save' : 'Send'}
          title={editing ? 'Save' : 'Send'}
          {...offWhile(!canSend)}
        >
          {#if editing}
            <Icon name="Check" size={22} />
          {:else}
            <Icon name="Send" size={21} />
          {/if}
        </button>
      {/if}
    </form>
  </div>
{/if}
