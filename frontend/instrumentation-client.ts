// Links in posts are not fetched ahead (that is one request for each link on screen), so the page asks
// only at the tap. A line at the top answers the tap at once. MainWrapper removes it on arrival.
export function onRouterTransitionStart(url: string, type: 'push' | 'replace' | 'traverse') {
  const leaving = type !== 'traverse' && new URL(url, location.href).pathname !== location.pathname;
  document.documentElement.toggleAttribute('data-going', leaving);
}
