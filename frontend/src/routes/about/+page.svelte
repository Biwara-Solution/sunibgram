<script lang="ts" module>
  import JoinBox from '#lib/features/about/home/JoinBox.svelte';
  import JoinButton from '#lib/features/about/home/JoinButton.svelte';
  import SampleChat from '#lib/features/about/home/SampleChat.svelte';
  import SampleCommunities from '#lib/features/about/home/SampleCommunities.svelte';
  import SampleEvents from '#lib/features/about/home/SampleEvents.svelte';
  import SampleFeed from '#lib/features/about/home/SampleFeed.svelte';

  const PROMISES = [
    ['A BINUS email, always', 'Every account belongs to a @binus.ac.id address that we check with a code.'],
    ['Built around campus', 'Your faculty shows beside your name, and your faculty and communities each have a feed.'],
    ['The feed says why', 'The menu of each post tells you why it is there. You can say Not interested.'],
    ['Ours, not official', 'Students build this. It is not a BINUS product.'],
  ];
</script>

<svelte:head>
  <title>About, Sunibgram</title>
  <meta name="description" content="Posts, communities, messages and events for BINUS students." />
</svelte:head>

<main class="about-main">
  <section class="about-hero">
    <div>
      <h1>Make your binus account do more</h1>
      <p>
        Posts, communities, messages and events for BINUS students. You need a @binus.ac.id email to join, so everyone
        you meet here is from campus.
      </p>
      <div class="about-buttons">
        <JoinButton />
        <a href="/about/algorithm" class="button">How the feed works</a>
      </div>
    </div>
    <SampleFeed />
  </section>
  <section id="what" class="about-communities">
    <div>
      <h2>Run your club in the open, or behind a door</h2>
      <p>
        Public communities let anyone in. Private ones ask first. Admins accept people, pin posts and set the rules.
      </p>
    </div>
    <SampleCommunities />
  </section>
  <section class="about-two">
    <div>
      <h2>Know what is on this week</h2>
      <p>Any student can put an event on the calendar. An admin checks the official ones first.</p>
      <SampleEvents />
    </div>
    <div>
      <h2>Message anyone on campus</h2>
      <p>One to one or in a group. Send photos, GIFs and voice notes.</p>
      <SampleChat />
    </div>
  </section>
  <section>
    <h2>What we hold on to</h2>
    <dl class="about-list">
      {#each PROMISES as [name, text] (name)}
        <div>
          <dt>{name}</dt>
          <dd>{text}</dd>
        </div>
      {/each}
    </dl>
  </section>
  <JoinBox />
</main>
