/** Files are not in JSON, so they are told apart by what the browser knows about them. */
const asText = (what: unknown) =>
  JSON.stringify(what, (_name, value) =>
    value instanceof File ? [value.name, value.size, value.lastModified] : (value as unknown),
  );

/**
 * For a request that makes something. The same content sent again after a failure keeps its key,
 * so the server does not make it twice when only its answer got lost.
 */
export function sendOnce() {
  let tried: { what: string; key?: string } | undefined;
  return async <T>(content: unknown, send: (key?: string) => Promise<T>): Promise<T> => {
    const what = asText(content);
    if (tried?.what !== what) tried = { what, key: crypto.randomUUID?.() }; // missing on a page without https
    const mine = tried;
    const answer = await send(mine.key);
    if (tried === mine) tried = undefined;
    return answer;
  };
}
