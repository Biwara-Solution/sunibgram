'use client';

import { useRouter } from 'next/navigation';
import { useId, useRef, useState } from 'react';
import { PickPeople, type Person } from '@/components/chat/PickPeople';
import { FieldHint, FieldProblem, hintProps, problemProps } from '@/components/shared/FieldProblem';
import { X } from '@/components/ui/icons';
import { Modal } from '@/components/ui/Modal';
import { Switch } from '@/components/ui/Switch';
import { useSaveFeed } from '@/hooks/useFeeds';
import { ApiError } from '@/lib/api';
import { errorText } from '@/lib/errorText';
import { cleanTopic } from '@/lib/feedText';
import { MAX_FEED_NAME, MAX_TOPIC, MAX_TOPICS, MIN_TOPIC, type OpenFeed } from '@/lib/services/feeds';
import { offWhile } from '@/lib/offWhile';

interface FeedFormProps {
  /** Without it, the window makes a new feed. */
  feed?: OpenFeed;
  /** A new feed starts with this topic. */
  topic?: string;
  onDelete?: () => void;
  onClose: () => void;
}

export function FeedForm({ feed, topic, onDelete, onClose }: FeedFormProps) {
  const id = useId();
  const router = useRouter();
  const save = useSaveFeed();
  const topicField = useRef<HTMLInputElement>(null);
  const [name, setName] = useState(feed?.name ?? topic ?? '');
  const [topics, setTopics] = useState(feed?.topics ?? (topic ? [topic] : []));
  const [typed, setTyped] = useState('');
  const [topicProblem, setTopicProblem] = useState<string>();
  const [people, setPeople] = useState<Person[]>(
    (feed?.people ?? []).map((p) => ({ id: p.user_id, username: p.username, avatarUrl: p.avatar_url, faculty: p.faculty_name })),
  );
  const [isPublic, setIsPublic] = useState(feed?.is_public ?? false);

  const nameTaken = save.error instanceof ApiError && save.error.message === 'feed name already exists';
  const isReady = !!name.trim() && (topics.length > 0 || people.length > 0 || cleanTopic(typed).length >= MIN_TOPIC);

  /** Returns every topic with the typed one, or nothing when that one does not fit. */
  const addTyped = () => {
    const word = cleanTopic(typed);
    if (word && !topics.includes(word)) {
      const problem =
        topics.length >= MAX_TOPICS
          ? 'Remove a topic to add another.'
          : word.length < MIN_TOPIC
            ? `Use at least ${MIN_TOPIC} characters.`
            : undefined;
      setTopicProblem(problem);
      if (problem) return topicField.current?.focus();
    }
    const all = !word || topics.includes(word) ? topics : [...topics, word];
    setTopics(all);
    setTyped('');
    return all;
  };

  const submit = () => {
    const all = addTyped();
    if (!all) return;
    save.mutate(
      { id: feed?.id, name: name.trim(), topics: all, people: people.map((p) => p.id), is_public: isPublic },
      {
        onSuccess: (saved) => {
          onClose();
          if (!feed) router.push(`/feeds/${saved.id}`);
        },
      },
    );
  };

  return (
    <Modal
      title={feed ? 'Edit feed' : 'New feed'}
      closeLabel="Cancel"
      className="dialog is-high"
      onClose={onClose}
      footer={
        <>
          {onDelete && (
            <button type="button" className="button is-danger" onClick={onDelete}>
              Delete feed
            </button>
          )}
          {save.isError && !nameTaken ? (
            <p role="alert" className="error-text">
              {errorText(save.error, "Couldn't save the feed. Try again.")}
            </p>
          ) : (
            !isReady && <p className="feed-form-note">Add a name and one topic or person</p>
          )}
          <button
            type="submit"
            form={id}
            className="button is-solid"
            style={{ marginLeft: 'auto' }}
            {...offWhile(!isReady || save.isPending)}
          >
            {feed ? 'Save' : 'Make feed'}
          </button>
        </>
      }
    >
      {/* Only the name is in the form, so Enter in the other fields does not save. */}
      <form
        id={id}
        className="feed-form"
        onSubmit={(e) => {
          e.preventDefault();
          submit();
        }}
      >
        <label className="field">
          Name
          <input
            data-autofocus
            value={name}
            maxLength={MAX_FEED_NAME}
            autoComplete="off"
            placeholder="For example, Lab reports"
            {...problemProps(`${id}-name`, nameTaken)}
            onChange={(e) => {
              setName(e.target.value);
              save.reset();
            }}
          />
          <FieldProblem id={`${id}-name`} text={nameTaken ? 'You already have a feed with this name.' : undefined} />
        </label>
      </form>
      <div className="feed-form">
        <div className="field">
          <label htmlFor={`${id}-topic`}>Topics</label>
          <input
            ref={topicField}
            id={`${id}-topic`}
            value={typed}
            maxLength={MAX_TOPIC}
            autoComplete="off"
            enterKeyHint="done"
            placeholder="Type a word, then Enter"
            {...hintProps(`${id}-topics`, topicProblem)}
            onChange={(e) => {
              setTyped(e.target.value);
              setTopicProblem(undefined);
            }}
            onKeyDown={(e) => {
              if (e.key === 'Enter' && !e.nativeEvent.isComposing) addTyped();
            }}
          />
          <FieldHint id={`${id}-topics`} text={`Up to ${MAX_TOPICS}`} error={topicProblem} />
        </div>
        {topics.length > 0 && (
          <ul className="topic-list" aria-label="Topics in this feed">
            {topics.map((t) => (
              <li key={t}>
                <span className="truncate">{t}</span>
                <button
                  type="button"
                  aria-label={`Remove ${t}`}
                  onClick={() => {
                    setTopics(topics.filter((other) => other !== t));
                    setTopicProblem(undefined);
                    topicField.current?.focus();
                  }}
                >
                  <X size={15} />
                </button>
              </li>
            ))}
          </ul>
        )}
      </div>
      <PickPeople label="People" first={5} chosen={people} onChange={setPeople} />
      <div className="feed-form-share">
        <div>
          <b>Let others follow this feed</b>
          <p>{isPublic ? 'They see its topics, not who is in it' : 'Off means only you see it'}</p>
        </div>
        <Switch label="Let others follow this feed" checked={isPublic} onChange={setIsPublic} />
      </div>
    </Modal>
  );
}
