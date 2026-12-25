import { url, type CommunityFields, type Category } from '#lib/features/communities/community.ts';
import { api } from '#lib/platform/api/api.ts';

function toForm(fields: CommunityFields, rulesField: 'rules' | 'new_rules'): FormData {
  const form = new FormData();
  form.append('name', fields.name);
  form.append('description', fields.description);
  form.append('category_id', fields.categoryId);
  form.append('visibility', fields.visibility);
  fields.keepRules.forEach((id) => form.append('keep_rule_ids', String(id)));
  fields.newRules.forEach((text) => form.append(rulesField, text));
  if (fields.clearBanner) form.append('clear_banner', 'true');
  if (fields.confirmPublic) form.append('confirm_public', 'true');
  if (fields.banner) form.append('banner', fields.banner);
  return form;
}

export function getCategories(token?: string): Promise<{ data: Category[] }> {
  return api.get('/api/categories', token);
}

export function createCommunity(fields: CommunityFields, token: string): Promise<{ community_id: number }> {
  return api.post('/api/communities', toForm(fields, 'rules'), token);
}

export function updateCommunity(id: number, fields: CommunityFields, token: string): Promise<unknown> {
  return api.put(url(id), toForm(fields, 'new_rules'), token);
}
