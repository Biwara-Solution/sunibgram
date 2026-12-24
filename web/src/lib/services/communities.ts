import { api } from '../api.ts';
import type { FoundPage } from './explore.ts';
import { cursorQuery, type CursorParams, type MediaPage, type ThreadListResponse } from './threads.ts';

export type CommunityVisibility = 'PUBLIC' | 'PRIVATE';
export type CommunityRole = 'MEMBER' | 'ADMIN';

export interface CommunityRule {
  id: number;
  text: string;
}

export interface Community {
  community_id: number;
  name: string;
  description: string;
  rules: CommunityRule[] | null;
  category_id: string;
  category_name: string;
  visibility: CommunityVisibility;
  banner_url: string;
  member_count: number;
  /** What the reader is here. Empty for someone who is not a member. */
  role: CommunityRole | '';
  is_requested: boolean;
  /** An admin banned the reader. */
  is_banned: boolean;
}

export interface CommunityPerson {
  user_id: number;
  username: string;
  name: string;
  avatar_url: string;
  faculty: string;
  role: CommunityRole;
  is_following: boolean;
  /** The reader may remove this person or change their role. */
  can_manage: boolean;
}

export interface BannedPerson {
  user_id: number;
  username: string;
  avatar_url: string;
  faculty: string;
  reason: string;
  created_at: string;
  /** 0 when that admin deleted their account. */
  banned_by: number;
  banned_name: string;
}

export interface JoinRequest {
  user_id: number;
  name: string;
  username: string;
  avatar_url: string;
  faculty: string;
  created_at: string;
}

export interface Category {
  id: string;
  name: string;
}

export interface CommunityFields {
  name: string;
  description: string;
  categoryId: string;
  visibility: CommunityVisibility;
  /** Rules that stay as they are. They come before the new ones. */
  keepRules: number[];
  newRules: string[];
  banner?: File;
  clearBanner?: boolean;
  /** Said yes to showing the old posts of a private community to every student. */
  confirmPublic?: boolean;
}

const url = (id: number, rest = '') => `/api/communities/${id}${rest}`;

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

export function getCommunity(id: number, token: string): Promise<Community> {
  return api.get(url(id), token);
}

export function createCommunity(fields: CommunityFields, token: string): Promise<{ community_id: number }> {
  return api.post('/api/communities', toForm(fields, 'rules'), token);
}

export function updateCommunity(id: number, fields: CommunityFields, token: string): Promise<unknown> {
  return api.put(url(id), toForm(fields, 'new_rules'), token);
}

export function deleteCommunity(id: number, token: string): Promise<unknown> {
  return api.delete(url(id), token);
}

export function joinCommunity(id: number, token: string): Promise<unknown> {
  return api.post(url(id, '/join'), undefined, token);
}

export function leaveCommunity(id: number, token: string): Promise<unknown> {
  return api.delete(url(id, '/leave'), token);
}

export function getCommunityPeople(
  id: number,
  filter: { role?: CommunityRole; q?: string },
  params: CursorParams,
  token: string,
): Promise<FoundPage<CommunityPerson>> {
  return api.get(url(id, `/members${cursorQuery(params, filter)}`), token);
}

export function removeCommunityMember(id: number, userId: number, token: string): Promise<unknown> {
  return api.delete(url(id, `/members/${userId}`), token);
}

export function getBannedPeople(id: number, params: CursorParams, token: string): Promise<FoundPage<BannedPerson>> {
  return api.get(url(id, `/bans${cursorQuery(params)}`), token);
}

export function banFromCommunity(id: number, userId: number, reason: string, token: string): Promise<unknown> {
  return api.put(url(id, `/bans/${userId}`), { reason }, token);
}

export function liftCommunityBan(id: number, userId: number, token: string): Promise<unknown> {
  return api.delete(url(id, `/bans/${userId}`), token);
}

export function setCommunityRole(id: number, userId: number, role: CommunityRole, token: string): Promise<unknown> {
  return api.patch(url(id, `/members/${userId}/role`), { role }, token);
}

export function requestToJoinCommunity(id: number, token: string): Promise<unknown> {
  return api.post(url(id, '/requests'), undefined, token);
}

export function cancelCommunityJoinRequest(id: number, token: string): Promise<unknown> {
  return api.delete(url(id, '/requests'), token);
}

export function getCommunityJoinRequests(id: number, token: string): Promise<{ data: JoinRequest[] }> {
  return api.get(url(id, '/requests'), token);
}

export function answerCommunityJoinRequest(id: number, userId: number, accept: boolean, token: string): Promise<unknown> {
  return api.post(url(id, `/requests/${userId}/${accept ? 'approve' : 'decline'}`), undefined, token);
}

export type CommunitySort = 'latest' | 'top';

export function getCommunityThreads(id: number, sort: CommunitySort, params: CursorParams, token: string): Promise<ThreadListResponse> {
  return api.get(url(id, `/threads${cursorQuery(params, { sort })}`), token);
}

export function getCommunityMedia(id: number, params: CursorParams, token: string): Promise<MediaPage> {
  return api.get(url(id, `/threads/media${cursorQuery(params)}`), token);
}

/** Puts the community on top of the reader's own list, or takes it off. */
export function keepCommunityOnTop(id: number, on: boolean, token: string): Promise<unknown> {
  return on ? api.post(url(id, '/pin'), undefined, token) : api.delete(url(id, '/unpin'), token);
}

export function pinCommunityPost(id: number, postId: number, on: boolean, token: string): Promise<unknown> {
  return on
    ? api.post(url(id, `/threads/${postId}/pin`), undefined, token)
    : api.delete(url(id, `/threads/${postId}/unpin`), token);
}

export function removeCommunityPost(id: number, postId: number, token: string): Promise<unknown> {
  return api.delete(url(id, `/threads/${postId}`), token);
}
