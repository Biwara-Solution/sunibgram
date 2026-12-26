import assert from 'node:assert/strict';
import { test } from 'vitest';
import { gifFile, newId, toSend } from '#lib/features/posts/create-post/parts.ts';

test('a GIF is sent as an address and keeps its place between the files', () => {
  const file = new File(['a'], 'a.jpg');
  const photo = { id: newId(), file, url: 'blob:a', isVideo: false };
  assert.deepEqual(toSend([photo, gifFile('https://static.klipy.com/cat.gif', 480, 270), photo]), {
    files: [file, file],
    gifs: [{ url: 'https://static.klipy.com/cat.gif', width: 480, height: 270, place: 1 }],
  });
});
