<script lang="ts">
  import Page from '#lib/features/navigation/page/Page.svelte';
  import Icon from '#lib/ui/icon/Icon.svelte';
  import type { UserProfile } from '#lib/features/people/profile.ts';
  import Head from './Head.svelte';
  import Posts from './Posts.svelte';
  import { shareProfile } from './profileView.ts';

  let { user }: { user: UserProfile } = $props();
  let editing = $state(false);
</script>

{#snippet insights()}<a href="/insights" aria-label="Insights" class="icon-button">
    <Icon name="BarChart3" size={22} />
  </a>{/snippet}

{#snippet links()}
  {@render insights()}
  <a href="/settings" aria-label="Settings" class="icon-button">
    <Icon name="Settings" size={22} />
  </a>
{/snippet}

<!-- The phone bar has room for one button. Settings is in the phone menu. -->
<Page title={user.username} extra={links} phoneExtra={insights}>
  <Head {user} canOpenPeople>
    <button type="button" class="button" onclick={() => (editing = true)}> Edit profile</button>
    <button type="button" class="button" onclick={() => void shareProfile(user.id)}> Share profile</button>
  </Head>
  {#if !user.avatar}
    <section class="profile-todo">
      <h2>One thing left to set up</h2>
      <button type="button" onclick={() => (editing = true)}>
        <Icon name="Camera" size={22} />
        <span>
          <b>Add a photo</b>
          <span>People recognise you faster in class</span>
        </span>
        <Icon name="ChevronRight" size={18} />
      </button>
    </section>
  {/if}
  <Posts {user} isOwn />
  {#if editing}
    {#await import('#lib/features/people/edit-profile/EditProfile.svelte') then { default: EditProfile }}
      <EditProfile profile={user} onClose={() => (editing = false)} />
    {/await}
  {/if}
</Page>
