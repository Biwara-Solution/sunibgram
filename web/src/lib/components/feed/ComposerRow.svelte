<script lang="ts">
  import Avatar from '#lib/components/shared/Avatar.svelte';
  import { useMyProfile } from '#lib/hooks/useMyProfile.svelte.ts';
  import { auth } from '#lib/stores/auth.svelte.ts';
  import { compose } from '#lib/stores/compose.svelte.ts';

  /** Looks like a field, opens the window for a new post. */
  const username = $derived(auth.user?.username ?? '');
  const myProfileResult = useMyProfile();
  const { data: profile } = $derived(myProfileResult);
</script>

<button type="button" class="composer-row" onclick={() => compose.open()}>
  <Avatar {username} avatarUrl={profile?.avatar} size={36} />
  <span>What is happening on campus?</span>
  <span aria-hidden="true" class="button is-small">Post</span>
</button>
