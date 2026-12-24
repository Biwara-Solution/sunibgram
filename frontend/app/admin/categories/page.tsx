'use client';

import { Names } from '@/components/admin/Names';
import { CATEGORIES } from '@/lib/services/admin';

export default function AdminCategoriesPage() {
  return (
    <Names
      title="Categories"
      text="Used to sort communities."
      id="categories"
      list={CATEGORIES}
      name={['category', 'categories']}
      search="Search categories"
      about={{ title: 'Communities', width: 28, cell: (category) => (category.count ?? 0).toLocaleString('en') }}
      add={{ text: 'Communities can pick it after you save.', example: 'Photography' }}
      inUse="Communities still use it."
    />
  );
}
