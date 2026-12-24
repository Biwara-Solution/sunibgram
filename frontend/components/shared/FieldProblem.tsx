/** What is wrong with a field, under it. */
export function FieldProblem({ id, text }: { id: string; text?: string }) {
  return text ? (
    <small id={id} role="alert" className="error-text">
      {text}
    </small>
  ) : null;
}

/** Tells a screen reader that the field is wrong, and where it says why. */
export const problemProps = (id: string, error?: unknown) => ({
  'aria-invalid': error ? true : undefined,
  'aria-describedby': error ? id : undefined,
});

/** What fits in a field, under it, or what is wrong with it. */
export function FieldHint({ id, text, error }: { id: string; text: string; error?: string }) {
  return (
    <small id={id} role={error ? 'alert' : undefined} className={error ? 'error-text' : undefined}>
      {error ?? text}
    </small>
  );
}

export const hintProps = (id: string, error?: unknown) => ({
  'aria-describedby': id,
  'aria-invalid': error ? true : undefined,
});
