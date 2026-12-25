<script lang="ts">
  import { page } from '$app/state';
  import Page from '#lib/features/navigation/page/Page.svelte';
  import PeopleList from './PeopleList.svelte';
  import { useProfile } from '#lib/features/people/show-profile/useProfile.svelte.ts';
  import { auth } from '#lib/platform/session/auth.svelte.ts';

  const userId = $derived(Number(page.params.userId));
  const kind = $derived(page.url.searchParams.get('tab') === 'following' ? 'following' : 'followers');
  const isOwn = $derived(auth.user?.id === userId);
  const profileResult = useProfile(() => userId);
  const { data: user } = $derived(profileResult);
  const path = $derived(`/profile/${userId}/followers`);
  const name = $derived(user?.username ?? 'They');
  const nobody = $derived(
    kind === 'followers'
      ? isOwn
        ? 'Nobody follows you yet'
        : `Nobody follows ${user?.username ?? 'them'} yet`
      : isOwn
        ? 'You follow nobody yet'
        : `${name} ${user ? 'follows' : 'follow'} nobody yet`,
  );
</script>

<Page
  title={user?.username ?? 'People'}
  tabTitle={`Followers of ${user?.username ?? 'this person'}`}
  back={`/profile/${userId}`}
>
  <nav class="tabs" aria-label="People">
    <a
      data-sveltekit-replacestate
      data-sveltekit-noscroll
      href={path}
      aria-current={kind === 'followers' ? 'page' : undefined}
    >
      Followers
    </a>
    <a
      data-sveltekit-replacestate
      data-sveltekit-noscroll
      href={`${path}?tab=following`}
      aria-current={kind === 'following' ? 'page' : undefined}
    >
      Following
    </a>
  </nav>
  {#key kind}
    <PeopleList {userId} {kind} empty={nobody} />
  {/key}
</Page>
