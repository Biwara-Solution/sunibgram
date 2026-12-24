<script lang="ts">
  const TOKEN_RE = /(https?:\/\/[^\s<]*[^\s<.,:;!?'")\]])|(@\[[a-zA-Z0-9_.]+\|\d+\])|(#[a-zA-Z0-9_]+)|(@all\b)/gi;
  const RICH_MENTION_RE = /^@\[([a-zA-Z0-9_.]+)\|(\d+)\]$/;
  const HASHTAG_RE = /^#[a-zA-Z0-9_]+$/;

  interface Part {
    text: string;
    href?: string;
    external?: boolean;
    /** "Tag everyone": blue, no profile link. */
    all?: boolean;
  }

  let { text, found = '' }: { text: string; found?: string } = $props();

  function part(token: string): Part {
    const mention = token.match(RICH_MENTION_RE);
    if (mention) return { text: `@${mention[1]}`, href: `/profile/${mention[2]}` };
    if (/^https?:/i.test(token)) return { text: token.replace(/^https?:\/\/(www\.)?/i, ''), href: token, external: true };
    if (HASHTAG_RE.test(token)) return { text: token, href: `/explore?q=${encodeURIComponent(token)}` };
    return { text: token, all: token.toLowerCase() === '@all' };
  }

  const parts = $derived.by(() => {
    const out: Part[] = [];
    let at = 0;
    for (const m of text.matchAll(TOKEN_RE)) {
      if (m.index > at) out.push({ text: text.slice(at, m.index) });
      out.push(part(m[0]));
      at = m.index + m[0].length;
    }
    if (at < text.length) out.push({ text: text.slice(at) });
    return out;
  });

  /** The words that the reader searched for are at the odd places. */
  const marked = (value: string) =>
    found ? value.split(new RegExp(`(${found.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')})`, 'gi')) : [value];
</script>

<!-- No space between the tags: it would show in the text. No stopPropagation on the links: the router would not see the click. -->
{#each parts as p, i (i)}{#if p.external}<a
      href={p.href}
      target="_blank"
      rel="noopener noreferrer nofollow"
      style="color: var(--link)"
      class="mention-link">{p.text}</a
    >{:else if p.href}<a href={p.href} data-sveltekit-preload-data="false" style="color: var(--link)" class="mention-link"
      >{p.text}</a
    >{:else if p.all}<span class="mention-link" style="color: var(--link)">{p.text}</span>{:else}<span
      >{#each marked(p.text) as piece, j (j)}{#if j % 2}<mark>{piece}</mark>{:else}{piece}{/if}{/each}</span
    >{/if}{/each}
