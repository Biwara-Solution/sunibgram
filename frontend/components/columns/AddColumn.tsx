'use client';

import { useState } from 'react';
import { PickPeople, type Person } from '@/components/chat/PickPeople';
import {
  BarChart3,
  Bell,
  Bookmark,
  GraduationCap,
  Heart,
  Home,
  List,
  Search,
  User,
  Users,
  type AppIconType,
} from '@/components/ui/icons';
import { Modal } from '@/components/ui/Modal';
import { useFeedLinks } from '@/hooks/useFeeds';
import { columnKey, MAX_COLUMNS, type Column } from '@/stores/columnsStore';
import { pageOf } from './ColumnView';

const ICONS: Record<Column['kind'], AppIconType> = {
  'for-you': Home,
  following: Users,
  activity: Bell,
  faculty: GraduationCap,
  feed: List,
  search: Search,
  profile: User,
  saved: Bookmark,
  liked: Heart,
  insights: BarChart3,
};

interface AddColumnProps {
  columns: Column[];
  onAdd: (column: Column) => void;
}

export function AddColumn({ columns, onAdd }: AddColumnProps) {
  const [asking, setAsking] = useState<'search' | 'profile'>();
  const feeds = useFeedLinks();
  const choices: Column[] = [
    { kind: 'for-you' },
    { kind: 'following' },
    { kind: 'activity' },
    { kind: 'faculty' },
    // The other two in this list are Following and My faculty.
    ...feeds.filter(({ key }) => /^\d+$/.test(key)).map(({ key, label }): Column => ({ kind: 'feed', value: key, name: label })),
    { kind: 'search' },
    { kind: 'profile' },
    { kind: 'saved' },
    { kind: 'liked' },
    { kind: 'insights' },
  ];
  const add = (column: Column) => {
    setAsking(undefined);
    onAdd(column);
  };

  return (
    <section aria-label="Add a column" className="board-add">
      <h2>Add a column</h2>
      {columns.length >= MAX_COLUMNS ? (
        <p>Remove a column to add another.</p>
      ) : (
        choices
          .filter((choice) => !columns.some((column) => columnKey(column) === columnKey(choice)))
          .map((choice) => {
            const { kind } = choice;
            const Icon = ICONS[kind];
            const asks = kind === 'search' || kind === 'profile';
            return (
              <button key={columnKey(choice)} type="button" onClick={() => (asks ? setAsking(kind) : add(choice))}>
                <Icon size={19} />
                <span className="truncate">{kind === 'search' ? 'A search' : kind === 'profile' ? 'A profile' : pageOf(choice)[0]}</span>
              </button>
            );
          })
      )}
      {asking === 'search' && <AskSearch onAdd={add} onClose={() => setAsking(undefined)} />}
      {asking === 'profile' && <AskProfile onAdd={add} onClose={() => setAsking(undefined)} />}
    </section>
  );
}

interface AskProps {
  onAdd: (column: Column) => void;
  onClose: () => void;
}

function AskSearch({ onAdd, onClose }: AskProps) {
  const [words, setWords] = useState('');
  const value = words.trim();
  return (
    <Modal title="Add a search" width={420} onClose={onClose}>
      <form
        className="search-filters"
        onSubmit={(e) => {
          e.preventDefault();
          if (value) onAdd({ kind: 'search', value });
        }}
      >
        <label className="field">
          <b>Words</b>
          <input value={words} onChange={(e) => setWords(e.target.value)} maxLength={100} autoComplete="off" data-autofocus />
          <small>The column shows the newest posts with these words.</small>
        </label>
        <div>
          <button type="submit" className="button is-solid" disabled={!value}>
            Add column
          </button>
        </div>
      </form>
    </Modal>
  );
}

function AskProfile({ onAdd, onClose }: AskProps) {
  const [chosen, setChosen] = useState<Person[]>([]);
  return (
    <Modal
      title="Add a profile"
      closeLabel="Cancel"
      width={460}
      onClose={onClose}
      action={
        <button
          type="button"
          className="button is-solid is-small"
          disabled={chosen.length === 0}
          onClick={() => onAdd({ kind: 'profile', value: String(chosen[0].id), name: chosen[0].username })}
        >
          Add
        </button>
      }
    >
      {/* One person per column, so a new choice replaces the last one. */}
      <PickPeople label="Person" chosen={chosen} onChange={(people) => setChosen(people.slice(-1))} />
    </Modal>
  );
}
