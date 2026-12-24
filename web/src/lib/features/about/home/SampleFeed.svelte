<script lang="ts">
  import SamplePost from './SamplePost.svelte';
</script>

<figure>
  <div role="img" aria-label="Two sample posts, one of them in a community" class="sample">
    <SamplePost
      name="rani.s"
      faculty="School of Computer Science"
      time="1h"
      text="First week on campus. Where do people eat that is not the canteen?"
    />
    <SamplePost
      name="uxclub"
      faculty="School of Design"
      community="UX Study Club"
      time="5h"
      text="Portfolio review on Thursday. Bring one project, finished or not."
    />
  </div>
  <figcaption>Sample posts, shown to explain the design.</figcaption>
</figure>
