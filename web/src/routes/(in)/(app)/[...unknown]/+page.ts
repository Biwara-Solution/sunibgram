import { error } from '@sveltejs/kit';

/** Every address that has no page, so the menu stays around the answer. */
export function load() {
  error(404);
}
