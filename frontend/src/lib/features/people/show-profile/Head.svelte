<script lang="ts" module>
  import type { Snippet } from 'svelte';
  import Avatar from '#lib/ui/avatar/Avatar.svelte';
  import FacultyTag from '#lib/features/people/faculty/FacultyTag.svelte';
  import DialogShell from '#lib/ui/dialog/DialogShell.svelte';
  import type { UserProfile } from '#lib/features/people/profile.ts';
  import { parseTime } from '#lib/platform/time/time.ts';
  import { shortCount } from '#lib/ui/text/numbers.ts';

  function about(user: UserProfile): string {
    const place = [user.faculty?.faculty_name, user.faculty_location?.name.replace(/^BINUS /i, '')]
      .filter(Boolean)
      .join(', ');
    const since = parseTime(user.created_at ?? '');
    // A blocked account comes without its date, and the server writes that as the year 1.
    const joined = since.getFullYear() > 2000 && since.toLocaleDateString('en-GB', { month: 'long', year: 'numeric' });
    return [place, joined && `Joined ${joined}`].filter(Boolean).join('. ');
  }
</script>

<script lang="ts">
  interface HeadProps {
    user: UserProfile;
    /** The two lists of people are open to the reader. */
    canOpenPeople: boolean;
    children: Snippet;
  }
  let { user, canOpenPeople, children }: HeadProps = $props();
  let photo = $state(false);
  const followers = $derived(user.followers_count ?? 0);
  const counts = $derived([
    ['followers', `${shortCount(followers)} ${followers === 1 ? 'follower' : 'followers'}`],
    ['following', `${shortCount(user.following_count ?? 0)} following`],
  ]);
</script>

<section class="profile-head">
  <div class="profile-top">
    <div>
      <h2>{user.name || user.username}</h2>
      <p>
        <span class="truncate">{user.username}</span>
        <FacultyTag name={user.faculty?.faculty_name} />
      </p>
    </div>
    {#if user.avatar}
      <button type="button" aria-label="Show the photo larger" onclick={() => (photo = true)}>
        <Avatar username={user.username} avatarUrl={user.avatar} size={76} />
      </button>
    {:else}
      <Avatar username={user.username} size={76} />
    {/if}
  </div>
  {#if user.bio}
    <p class="profile-bio">{user.bio}</p>
  {/if}
  <div class="profile-facts">
    <p>
      <a href={`/about-profile/${user.id}`} class="link">
        {about(user)}
      </a>
    </p>
    <!-- A blocked account comes without its counts. -->
    {#if !user.is_blocked}
      <p>
        {#each counts as [list, text], i (list)}
          <span
            >{i > 0 ? ', ' : ''}{#if canOpenPeople}<a
                href={`/profile/${user.id}/followers${list === 'following' ? '?tab=following' : ''}`}
                class="link">{text}</a
              >{:else}{text}{/if}</span
          >
        {/each}
      </p>
    {/if}
    {#if user.followed_by.length > 0}
      <p>Followed by {user.followed_by.join(' and ')}</p>
    {/if}
    {#if user.follows_you}
      <p>Follows you</p>
    {/if}
  </div>
  <div class="profile-buttons">{@render children()}</div>
  {#if photo && user.avatar}
    <DialogShell label={`Photo of ${user.username}`} width={440} onClose={() => (photo = false)}>
      <button type="button" class="profile-photo" aria-label="Close" onclick={() => (photo = false)}>
        <!-- eslint-disable-next-line @next/next/no-img-element -->
        <img src={user.avatar} alt={`Photo of ${user.username}`} width={440} height={440} />
      </button>
    </DialogShell>
  {/if}
</section>
