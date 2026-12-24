// The server keeps smaller copies of a photo next to it. The name of the photo says which widths
// exist: "abc-w320-640.jpg" has "abc-w320-640_320.jpg" and "abc-w320-640_640.jpg".
// See backend/application/usecase/storage/small_copies.go.
function copies(url: string) {
  const match = /^(.*-w(\d+(?:-\d+)*))\.\w+$/.exec(url);
  return match ? match[2].split('-').map((width) => ({ width: Number(width), url: `${match[1]}_${width}.jpg` })) : [];
}

/** For `srcSet`: the browser takes the copy that fits the screen. */
export function photoSizes(url: string, fullWidth?: number): string | undefined {
  const all = copies(url).map((copy) => `${copy.url} ${copy.width}w`);
  if (all.length === 0) return undefined;
  if (fullWidth) all.push(`${url} ${fullWidth}w`);
  return all.join(', ');
}

/** One copy that is sharp at this width, also on a screen with two pixels per point. */
export function smallPhoto(url: string, px: number): string {
  return copies(url).find((copy) => copy.width >= px * 2)?.url ?? url;
}
