/** Tells which part of the page is on the screen. A part counts from the moment its top is under the bars. */
export function partOnScreen(ids: () => string[]) {
  let now = $state<string>();
  $effect(() => {
    const all = ids();
    const look = () => {
      const { scrollTop, clientHeight, scrollHeight } = document.scrollingElement!;
      const passed = all.filter((id) => (document.getElementById(id)?.getBoundingClientRect().top ?? Infinity) <= 180);
      // The last part can be too short to ever come up to the bars.
      now = scrollTop + clientHeight >= scrollHeight - 2 ? all.at(-1) : (passed.at(-1) ?? all[0]);
    };
    look();
    window.addEventListener('scroll', look, { passive: true });
    window.addEventListener('resize', look);
    return () => {
      window.removeEventListener('scroll', look);
      window.removeEventListener('resize', look);
    };
  });
  return {
    get now() {
      return now;
    },
  };
}
