import type { AnyFieldApi } from '@tanstack/svelte-form';
import { tick } from 'svelte';

/** A field is checked when someone leaves it, also one that was not typed in. */
export function leave(field: AnyFieldApi) {
  field.handleBlur();
  void field.validate('change');
}

export const textProps = (field: AnyFieldApi) => ({
  name: field.name,
  value: field.state.value as string,
  oninput: (e: Event & { currentTarget: HTMLInputElement | HTMLTextAreaElement | HTMLSelectElement }) =>
    field.handleChange(e.currentTarget.value),
  onblur: () => leave(field),
});

/** What to say under a field. Nothing before someone left it or tried to send. */
export function problemOf(field: AnyFieldApi, sent = false): string | undefined {
  if (!sent && !field.state.meta.isBlurred) return undefined;
  const first = field.state.meta.errors[0] as string | { message: string } | undefined;
  return typeof first === 'string' ? first : first?.message;
}

export async function focusWrong(form?: HTMLElement) {
  await tick();
  form?.querySelector<HTMLElement>('[aria-invalid="true"]')?.focus();
}
