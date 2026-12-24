/** The server sends no name for someone who deleted their account. */
export const nameOf = (username?: string | null) => username || 'Deleted account';
