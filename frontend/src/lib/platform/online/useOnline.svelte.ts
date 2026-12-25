import { onlineManager } from '@tanstack/svelte-query';
import { createSubscriber } from 'svelte/reactivity';

const subscribe = createSubscriber((update) => onlineManager.subscribe(update));

export const useOnline = () => ({
  get current() {
    subscribe();
    return onlineManager.isOnline();
  },
});
