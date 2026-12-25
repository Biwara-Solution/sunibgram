<script lang="ts">
  import Page from '#lib/features/navigation/page/Page.svelte';
  import { useMyProfile } from '#lib/features/people/my-profile/useMyProfile.svelte.ts';
  import AccountForm from '#lib/features/people/edit-profile/AccountForm.svelte';
  import DeleteAccount from '#lib/features/auth/delete-account/DeleteAccount.svelte';
  import Loaded from './Loaded.svelte';

  const profile = useMyProfile();
</script>

<Page title="Account" back="/settings">
  <Loaded query={profile}>
    {#snippet children(me)}
      <AccountForm profile={me} />
    {/snippet}
  </Loaded>
  <DeleteAccount />
</Page>
