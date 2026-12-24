<script lang="ts">
  import Avatar from '#lib/components/shared/Avatar.svelte';
</script>

<div role="img" aria-label="Three sample communities, two public and one private" class="sample">
  {#each [['UX Study Club', 'Arts, public'], ['Algorithm Night', 'Academic, public'], ['Final Project Showcase', 'Academic, private']] as [name, text] (name)}
    <div class="community-row">
      <Avatar username={name} size={44} class="is-square" />
      <div>
        <b>{name}</b>
        <p>{text}</p>
      </div>
    </div>
  {/each}
</div>
