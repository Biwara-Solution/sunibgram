/** Tells a screen reader that the field is wrong, and where it says why. */
export const problemProps = (id: string, error?: unknown) => ({
  'aria-invalid': error ? true : undefined,
  'aria-describedby': error ? id : undefined,
});

export const hintProps = (id: string, error?: unknown) => ({
  'aria-describedby': id,
  'aria-invalid': error ? true : undefined,
});
