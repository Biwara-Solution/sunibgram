<script lang="ts">
  import Demo from '#lib/features/about/demo/Demo.svelte';
  import type { SceneName } from '#lib/features/about/demo/scenes.ts';
  import type { Language } from '#lib/features/about/language/language.ts';
  import type { Snippet } from 'svelte';
  import type { Look } from './looks.ts';

  interface FeatureSectionProps {
    id?: string;
    name: string;
    scene: SceneName;
    /** What the demo shows, for people who do not see it. */
    demo: string;
    language: Language;
    /** Wide shows the app like on a computer, below the text. The others stand beside the text, left or right. */
    look: Look;
    children: Snippet;
  }
  let { id, name, scene, demo, language, look, children }: FeatureSectionProps = $props();
</script>

<section {id} class={['about-section about-feature', `is-${look}`, scene === 'columns' && 'is-columns']}>
  <div>
    <h2>{name}</h2>
    {@render children()}
  </div>
  <Demo {language} label={demo} scenes={[scene]} isWide={look === 'wide'} />
</section>
