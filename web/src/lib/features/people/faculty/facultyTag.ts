/** "School of Computer Science" becomes "SoCS". */
export function facultyCode(name: string): string {
  return name
    .split(/[\s,&]+/)
    .filter((word) => word && word.toLowerCase() !== 'and')
    .map((word) => (word.toLowerCase() === 'of' ? 'o' : word[0].toUpperCase()))
    .join('');
}
