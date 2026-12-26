import binusLogo from '#lib/features/about/binus-university.png';

export interface University {
  id: string;
  name: string;
  /** As students say it, in front of "email". */
  short: string;
  /** The server has the same list, in auth/rules.rs. */
  ending: string;
  /** Black on nothing: the dark theme turns it white. */
  logo: { src: string; width: number; height: number };
}

export const BINUS: University = {
  id: 'binus',
  name: 'BINUS University',
  short: 'BINUS',
  ending: '@binus.ac.id',
  logo: { src: binusLogo, width: 355, height: 216 },
};

/** Who can join. A new one also needs its own faculties and campuses. */
export const UNIVERSITIES = [BINUS];

export const universityOf = (id: string) => UNIVERSITIES.find((one) => one.id === id) ?? BINUS;
