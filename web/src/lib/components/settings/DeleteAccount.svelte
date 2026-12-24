<script lang="ts">
  import DeleteAccountAsk from './DeleteAccountAsk.svelte';

  /** The end of the Account page. */
  let asking = $state(false);
</script>

<section class="delete-account">
  <h2>Delete account</h2>
  <p>Your account is hidden at once and deleted after 30 days. Log in before then to keep it.</p>
  <button type="button" class="button is-danger" onclick={() => (asking = true)}> Delete account</button>
  {#if asking}
    <DeleteAccountAsk onClose={() => (asking = false)} />
  {/if}
</section>
