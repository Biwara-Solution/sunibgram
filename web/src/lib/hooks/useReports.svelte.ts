import { createQuery, createMutation } from '@tanstack/svelte-query';
import { reportPost, reportUser, type ReportPostParams, type ReportUserParams } from '#lib/services/reports.ts';
import { getViolations } from '#lib/services/violations.ts';
import { auth } from '#lib/stores/auth.svelte.ts';

export function useViolations() {
  return createQuery(() => ({
    queryKey: ['violations'],
    queryFn: () => getViolations(auth.token!),
    enabled: !!auth.token,
    staleTime: 10 * 60 * 1000,
  }));
}

export function useReportPost() {
  return createMutation(() => ({
    mutationFn: (params: ReportPostParams) => reportPost(params, auth.token!),
  }));
}

export function useReportUser() {
  return createMutation(() => ({
    mutationFn: (params: ReportUserParams) => reportUser(params, auth.token!),
  }));
}
