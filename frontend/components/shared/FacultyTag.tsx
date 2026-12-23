/** "School of Computer Science" becomes "SoCS". */
export function facultyCode(name: string): string {
  return name
    .split(/[\s,&]+/)
    .filter((word) => word && word.toLowerCase() !== 'and')
    .map((word) => (word.toLowerCase() === 'of' ? 'o' : word[0].toUpperCase()))
    .join('');
}

/** The small bookmark-like tag beside a name. The full name shows on hover and is read aloud. */
export function FacultyTag({ name }: { name?: string | null }) {
  if (!name) return null;
  return (
    <span title={name} className="faculty-tag">
      <span aria-hidden="true">{facultyCode(name)}</span>
      <span className="sr-only">{name}</span>
    </span>
  );
}
