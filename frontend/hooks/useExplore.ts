'use client';

import { useQuery } from '@tanstack/react-query';
import { useAuthStore } from '@/stores/authStore';
import {
  getSuggestedPeople,
  getSuggestedPeoplePreview,
  getOnboardingPeople,
  getPeople,
} from '@/lib/services/explore';

export function useSuggestedPeople(limit = 10) {
  const token = useAuthStore((s) => s.token);
  return useQuery({
    queryKey: ['explore', 'suggested-people', limit],
    queryFn: () => {
      if (!token) throw new Error('Not authenticated');
      return getSuggestedPeople(token, limit);
    },
    enabled: token !== null,
  });
}

// Onboarding follow gate — one query for both idle (q='') and search.
export function useOnboardingPeople(q: string) {
  const token = useAuthStore((s) => s.token);
  return useQuery({
    queryKey: ['onboarding-people', q],
    queryFn: () => {
      if (!token) throw new Error('Not authenticated');
      return getOnboardingPeople(token, q);
    },
    enabled: token !== null,
  });
}

export function useSuggestedPeoplePreview() {
  const token = useAuthStore((s) => s.token);
  return useQuery({
    queryKey: ['explore', 'suggested-preview'],
    queryFn: () => {
      if (!token) throw new Error('Not authenticated');
      return getSuggestedPeoplePreview(token);
    },
    enabled: token !== null,
    staleTime: 5 * 60 * 1000,
  });
}

export function useExplorePeople(q: string) {
  const token = useAuthStore((s) => s.token);
  return useQuery({
    queryKey: ['explore', 'people', q],
    queryFn: () => {
      if (!token) throw new Error('Not authenticated');
      return getPeople(q, token);
    },
    enabled: token !== null && q.trim().length > 0,
  });
}
