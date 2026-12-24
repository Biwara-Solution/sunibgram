import { toast } from 'svelte-sonner';
import { profileUrl } from '#lib/ui/link/shareUrl.ts';

export async function shareProfile(userId: number) {
  const url = profileUrl(userId);
  // The phone has its own share window. A computer gets the link.
  if (navigator.share && window.matchMedia('(pointer: coarse)').matches) {
    await navigator.share({ url }).catch(() => {});
    return;
  }
  await navigator.clipboard.writeText(url).then(
    () => toast('Link copied'),
    () => toast.error("Couldn't copy the link"),
  );
}
