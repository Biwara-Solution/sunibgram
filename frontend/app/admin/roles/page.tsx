'use client';

import { Names } from '@/components/admin/Names';
import { roleLabel } from '@/components/admin/parts';
import { ROLES, type NamedItem } from '@/lib/services/admin';

const BUILT_IN: Record<string, string> = {
  admin: 'Opens this admin, checks reports, reviews events',
  user: 'Default for every new account',
};

export default function AdminRolesPage() {
  return (
    <Names
      title="Roles"
      id="roles"
      list={ROLES}
      name={['role', 'roles']}
      search="Search roles"
      about={{ title: 'What it can do', width: 42, cell: (role) => BUILT_IN[role.name] ?? 'Same as a student, with its own label' }}
      add={{ text: 'It works like a student account, with its own label.', example: 'Alumni' }}
      inUse="Accounts still have it."
      maxLength={50}
      label={(role: NamedItem) => roleLabel(role.name)}
      isFixed={(role) => role.name in BUILT_IN}
    />
  );
}
