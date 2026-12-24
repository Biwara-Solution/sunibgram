/** Loads a photo or video of a post as a file. The storage must allow this site to read it. */
export async function fetchFile(url: string): Promise<File> {
  const response = await fetch(url);
  if (!response.ok) throw new Error('file not loaded');
  const blob = await response.blob();
  return new File([blob], new URL(url).pathname.split('/').pop() || 'photo', { type: blob.type });
}

export async function downloadFile(url: string) {
  const file = await fetchFile(url);
  const link = document.createElement('a');
  link.href = URL.createObjectURL(file);
  link.download = file.name;
  link.click();
  URL.revokeObjectURL(link.href);
}
