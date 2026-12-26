<script lang="ts">
  import binus from '#lib/features/about/binus-university.png';

  let { title }: { title: string } = $props();
</script>

<section class="about-section about-campuses">
  <h2>{title}</h2>
  <img src={binus} alt="BINUS University" width="355" height="216" loading="lazy" />
</section>
