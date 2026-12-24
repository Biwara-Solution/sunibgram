'use client';

import { useState } from 'react';
import { Modal } from '@/components/ui/Modal';
import { useFaculties } from '@/hooks/useSearch';
import type { PostFilters } from '@/lib/services/explore';

export const DAYS: Record<string, string> = {
  1: 'Last 24 hours',
  7: 'Last 7 days',
  30: 'Last 30 days',
  365: 'Last 12 months',
};

interface SearchFiltersProps {
  filters: PostFilters;
  onChange: (filters: PostFilters) => void;
  onClose: () => void;
}

export function SearchFilters({ filters, onChange, onClose }: SearchFiltersProps) {
  const faculties = useFaculties();
  const [faculty, setFaculty] = useState(filters.faculty ?? '');
  return (
    <Modal title="Filters" width={420} onClose={onClose}>
      <form
        className="search-filters"
        onSubmit={(e) => {
          e.preventDefault();
          const chosen = Object.fromEntries(new FormData(e.currentTarget)) as Record<keyof PostFilters, string>;
          onChange({ ...chosen, from: chosen.from.trim().replace(/^@/, '') });
        }}
      >
        <label className="field">
          <b>Faculty</b>
          <select name="faculty" value={faculty} onChange={(e) => setFaculty(e.target.value)} data-autofocus>
            <option value="">Any faculty</option>
            {faculties.data?.map(({ faculty_id, faculty_name }) => (
              <option key={faculty_id} value={faculty_id}>
                {faculty_name}
              </option>
            ))}
          </select>
          {faculties.isError && (
            <small className="error-text">
              Couldn&apos;t load faculties.{' '}
              <button type="button" className="link" onClick={() => void faculties.refetch()}>
                Try again
              </button>
            </small>
          )}
        </label>
        <label className="field">
          <b>Posted</b>
          <select name="days" defaultValue={filters.days}>
            <option value="">Any time</option>
            {Object.entries(DAYS).map(([days, label]) => (
              <option key={days} value={days}>
                {label}
              </option>
            ))}
          </select>
        </label>
        <label className="field">
          <b>From</b>
          <input name="from" defaultValue={filters.from} placeholder="Username" autoComplete="off" autoCapitalize="none" maxLength={50} />
        </label>
        <div>
          <button type="submit" className="button is-solid">
            Show results
          </button>
          <button type="button" className="button" onClick={() => onChange({})}>
            Clear filters
          </button>
        </div>
      </form>
    </Modal>
  );
}
