<script lang="ts">
  import Avatar from '#lib/components/shared/Avatar.svelte';
  import FacultyTag from '#lib/components/shared/FacultyTag.svelte';
  import Icon from '#lib/components/ui/Icon.svelte';

  // Pictures of the app, made with its own styles. Nothing in them can be pressed, so they are read as one picture.
  interface SamplePostProps {
    name: string;
    faculty: string;
    community?: string;
    time: string;
    text: string;
  }
  let { name, faculty, community, time, text }: SamplePostProps = $props();
</script>

<div class="post">
  <div class="post-row">
    <Avatar username={name} size={36} />
    <div>
      <div class="post-head">
        <span class="post-name">{name}</span>
        <FacultyTag name={faculty} />
        {#if community}
          <span class="post-community">
            <Icon name="ChevronRight" size={13} />
            <span class="truncate">{community}</span>
          </span>
        {/if}
        <span class="post-time">{time}</span>
      </div>
      <p class="post-text">{text}</p>
      <div class="sample-actions">
        <Icon name="Heart" size={20} />
        <Icon name="MessageCircle" size={20} />
        <Icon name="Repeat2" size={20} />
        <Icon name="Send" size={20} />
        <Icon name="Bookmark" size={20} />
      </div>
    </div>
  </div>
</div>
