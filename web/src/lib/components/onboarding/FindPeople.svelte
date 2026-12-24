<script lang="ts">
  import { aboutPerson } from '#lib/aboutPerson.ts';
  import AuthPage from '#lib/components/auth/AuthPage.svelte';
  import PeopleLoading from '#lib/components/shared/PeopleLoading.svelte';
  import PersonRow from '#lib/components/shared/PersonRow.svelte';
  import Empty from '#lib/components/ui/Empty.svelte';
  import Icon from '#lib/components/ui/Icon.svelte';
  import { errorText } from '#lib/errorText.ts';
  import { useCompleteOnboarding } from '#lib/hooks/useCompleteOnboarding.svelte.ts';
  import { useOnboardingPeople } from '#lib/hooks/useExplore.svelte.ts';
  import { useMyProfile } from '#lib/hooks/useMyProfile.svelte.ts';
  import { useOnboardingStatus } from '#lib/hooks/useOnboardingStatus.svelte.ts';
  import { useDebouncedValue } from '#lib/hooks/useSearchShareUsers.svelte.ts';
  import { offWhile } from '#lib/offWhile.ts';

  /** The first screen of a new account. The feed opens after a few follows, so it is not empty. */
  let text = $state('');
  const query = useDebouncedValue(
    () => text.trim(),
    () => 300,
  );
  const people = useOnboardingPeople(() => query.current);
  const status = useOnboardingStatus();
  const myProfileResult = useMyProfile();
  const { data: me } = $derived(myProfileResult);
  const complete = useCompleteOnboarding();
  const needed = $derived(status.data?.requiredFollows);
  const done = $derived(status.data?.followingCount ?? 0);
  const left = $derived(needed === undefined ? undefined : Math.max(0, needed - done));
</script>

{#snippet open(label: string)}
  {#if complete.isError}
    <p role="alert" class="error-text">
      {errorText(complete.error, "Couldn't open your feed. Try again.")}
    </p>
  {/if}
  <button
    type="button"
    class="button is-solid"
    {...offWhile(left !== 0 || complete.isPending || complete.isSuccess)}
    onclick={() => complete.mutate()}
  >
    {label}
  </button>
{/snippet}

{#if needed === 0}
  <AuthPage title="Find people to follow" text="Your feed shows what they post.">
    <Empty title="Nobody to suggest yet" text="You are one of the first here.">
      {@render open('Go to Home')}
    </Empty>
  </AuthPage>
{:else}
  <AuthPage
    title="Find people to follow"
    text={needed === undefined
      ? 'Follow a few people so your feed is not empty.'
      : `Follow ${needed} ${needed === 1 ? 'person' : 'people'} so your feed is not empty. ${
          left ? `${done} done, ${left} to go.` : 'Done.'
        }`}
  >
    <progress class="auth-progress" aria-label="People followed" max={needed ?? 1} value={Math.min(done, needed ?? 0)}
    ></progress>
    <label class="search-field">
      <Icon name="Search" size={18} />
      <input
        type="search"
        aria-label="Search people"
        placeholder="Search people"
        value={text}
        oninput={(e) => (text = e.currentTarget.value)}
      />
    </label>
    {#if people.isError}
      <Empty title="Couldn't load people">
        <button type="button" class="button" onclick={() => void people.refetch()}> Try again</button>
      </Empty>
    {:else if people.isPending}
      <PeopleLoading />
    {:else if people.data.length === 0}
      <Empty
        title={query.current ? 'Nobody found' : 'Nobody to suggest'}
        text={query.current ? 'Try another name.' : 'Search for a classmate.'}
      />
    {:else}
      <div class="people">
        {#each people.data as person (person.userId)}
          <PersonRow
            userId={person.userId}
            username={person.username}
            avatarUrl={person.userProfilePic}
            faculty={person.faculty}
            isFollowing={person.isFollowing}
            text={aboutPerson(person, me?.faculty?.faculty_name)}
            noLink
          />
        {/each}
      </div>
    {/if}
    <div class="auth-foot">
      {#if status.isError}
        <p role="alert" class="error-text">
          {errorText(status.error, "Couldn't count who you follow.")}
          <button type="button" onclick={() => void status.refetch()}> Try again</button>
        </p>
      {:else}
        {@render open(left ? `Follow ${left} more to continue` : 'Open my feed')}
      {/if}
    </div>
  </AuthPage>
{/if}
