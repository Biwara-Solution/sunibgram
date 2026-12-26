import { api } from '#lib/platform/api/api.ts';

export interface SchemaColumn {
  name: string;
  type: string;
  nullable: boolean;
  is_pk: boolean;
  is_unique: boolean;
  is_fk: boolean;
  fk_table?: string;
  fk_column?: string;
}

export interface SchemaTable {
  name: string;
  about: string;
  columns: SchemaColumn[];
  referenced_by: { from_table: string; from_column: string; to_column: string }[];
}

export const getTables = async (token: string): Promise<SchemaTable[]> =>
  (await api.get<{ tables: SchemaTable[] }>('/api/admin/schema', token)).tables;
