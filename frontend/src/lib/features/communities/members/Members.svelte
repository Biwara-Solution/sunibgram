<script lang="ts" module>
  import { page } from '$app/state';
  import { ApiError } from '#lib/platform/api/api.ts';
  import BannedPeople from '#lib/features/communities/ban/BannedPeople.svelte';
  import Page from '#lib/features/navigation/page/Page.svelte';
  import EndlessList from '#lib/ui/list/EndlessList.svelte';
  import Empty from '#lib/ui/state/Empty.svelte';
  import Icon from '#lib/ui/icon/Icon.svelte';
  import { useCommunity } from '#lib/features/communities/show-community/useCommunity.svelte.ts';
  import { useCommunityPeople } from './useCommunityPeople.svelte.ts';
  import { useDebouncedValue } from '#lib/platform/lists/debounced.svelte.ts';
  import type { CommunityRole } from '#lib/features/communities/community.ts';
  import Member from './Member.svelte';

  const TABS: { id: string; label: string; role?: CommunityRole }[] = [
    { id: 'everyone', label: 'Everyone' },
    { id: 'members', label: 'Members', role: 'MEMBER' },
    { id: 'admins', label: 'Admins', role: 'ADMIN' },
  ];

  const BANNED = { id: 'banned', label: 'Banned', role: undefined };
</script>

<script lang="ts">
  const id = $derived(Number(page.params.id));
  const asked = $derived(page.url.searchParams.get('tab'));
  let text = $state('');
  const q = useDebouncedValue(
    () => text.trim(),
    () => 250,
  );
  const communityQuery = useCommunity(() => id);
  const community = $derived(communityQuery.data);
  const isAdmin = $derived(community?.role === 'ADMIN');
  // Until the community is there, a link to the banned people keeps its tab.
  const tabs = $derived(isAdmin || (!community && asked === BANNED.id) ? [...TABS, BANNED] : TABS);
  const tab = $derived(tabs.find((other) => other.id === asked) ?? TABS[0]);
  const query = useCommunityPeople(
    () => id,
    () => tab.role,
    () => q.current,
  );
  const path = $derived(`/communities/${id}/members`);
  const isClosed = $derived(query.error instanceof ApiError && query.error.status === 403);
</script>

{#if query.error instanceof ApiError && [403, 404].includes(query.error.status)}
  <Page title="Members" back={`/communities/${id}`}>
    <Empty
      icon={isClosed ? 'Lock' : undefined}
      title={isClosed ? 'Members only' : 'No community here'}
      text={isClosed ? 'Only members see who is in a private community.' : 'The link is wrong, or an admin deleted it.'}
    >
      <a href={isClosed ? `/communities/${id}` : '/communities'} class="button is-solid">
        {isClosed ? 'See the community' : 'See all communities'}
      </a>
    </Empty>
  </Page>
{:else}
  <Page title="Members" back={`/communities/${id}`}>
    <nav class="tabs" aria-label="Members">
      {#each tabs as other (other.id)}
        <a
          data-sveltekit-replacestate
          data-sveltekit-noscroll
          href={other === TABS[0] ? path : `${path}?tab=${other.id}`}
          aria-current={tab === other ? 'page' : undefined}
        >
          {other.label}
        </a>
      {/each}
    </nav>
    {#if tab === BANNED}
      <BannedPeople communityId={id} enabled={isAdmin} />
    {:else}
      <div class="search-form">
        <label class="search-field">
          <Icon name="Search" size={20} />
          <input
            value={text}
            inputmode="search"
            aria-label="Search members"
            placeholder="Search by name or username"
            autocomplete="off"
            autocapitalize="none"
            maxlength={50}
            oninput={(e) => (text = e.currentTarget.value)}
          />
        </label>
      </div>
      <EndlessList {query} class="people" id={(person) => person.user_id}>
        {#snippet row(person)}
          <Member {person} communityId={id} communityName={community?.name ?? 'the community'} />
        {/snippet}{#snippet empty()}
          {#if q.current}
            <Empty title={`Nobody found for "${q.current}"`} text="Check the spelling, or try a shorter name." />
          {:else}
            <Empty
              title={tab.role === 'MEMBER' ? 'Only admins so far' : 'Nobody here'}
              text="New members show here when they join."
            />
          {/if}
        {/snippet}
      </EndlessList>
    {/if}
  </Page>
{/if}
