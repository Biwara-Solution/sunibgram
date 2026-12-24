import { api } from '../api';

export interface Faculty {
  faculty_id: number;
  faculty_name: string;
}

/** Without a token on the sign up page. */
export function getFaculties(token?: string): Promise<{ data: Faculty[] }> {
  return api.get('/api/faculties?limit=100', token);
}
