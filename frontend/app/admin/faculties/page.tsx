'use client';

import { Names } from '@/components/admin/Names';
import { FACULTIES } from '@/lib/services/admin';

export default function AdminFacultiesPage() {
  return (
    <Names
      title="Faculties"
      text="The name students see beside their own."
      id="faculties"
      list={FACULTIES}
      name={['faculty', 'faculties']}
      search="Search faculties"
      about={{ title: 'Students', width: 28, cell: (faculty) => (faculty.count ?? 0).toLocaleString('en') }}
      add={{ text: 'Students can pick it after you save.', example: 'Faculty of Economics' }}
      inUse="Students still belong to it."
    />
  );
}
