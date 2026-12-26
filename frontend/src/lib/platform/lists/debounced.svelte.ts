import { untrack } from 'svelte';

export function useDebouncedValue<T>(value: () => T, delay: () => number = () => 300) {
  let debounced = $state(untrack(value));
  $effect(() => {
    const next = value();
    const id = setTimeout(() => (debounced = next), delay());
    return () => clearTimeout(id);
  });
  return {
    get current() {
      return debounced;
    },
  };
}
