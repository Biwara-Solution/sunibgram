import { toast } from 'svelte-sonner';

/** Copies the address of a page of the app, for example "/events/12". */
export function copyLink(path: string) {
  void navigator.clipboard.writeText(window.location.origin + path).then(
    () => toast('Link copied'),
    () => toast.error("Couldn't copy the link"),
  );
}
