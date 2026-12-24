'use client';

import { useRouter } from 'next/navigation';
import { useState } from 'react';
import { toast } from 'sonner';
import { Page } from '@/components/layout/Page';
import { newPart, prepareFiles } from '@/components/compose/parts';
import { PostText } from '@/components/post/PostParts';
import { EndlessList } from '@/components/shared/EndlessList';
import { ChevronRight, Clock, Download, MoreHorizontal, Search, Send, Trash2, X } from '@/components/ui/icons';
import { Empty } from '@/components/ui/Empty';
import { Menu, MenuItem } from '@/components/ui/Menu';
import { Ask } from '@/components/ui/Modal';
import { useArchive } from '@/hooks/useArchive';
import { useDebouncedValue } from '@/hooks/useSearchShareUsers';
import { useDeletePost, useRestorePost } from '@/hooks/useThreadManagement';
import { useUserSettings } from '@/hooks/useUserSettings';
import { dayMonth, eventGroup } from '@/lib/eventTime';
import { downloadFile, fetchFile } from '@/lib/fetchFile';
import { decodeMentionsForEditing } from '@/lib/mentions';
import type { ThreadItem } from '@/lib/services/threads';
import { useComposeStore } from '@/stores/composeStore';
import { ARCHIVE_AFTER, ArchiveOld } from './ArchiveOld';
import { offWhile } from '@/lib/offWhile';

const RULES = { author: 'Archived by you', age: 'Archived by its age', day: '24-hour post' };

export function ArchiveList() {
  const [search, setSearch] = useState<string>();
  const q = useDebouncedValue(search?.trim() ?? '');
  const query = useArchive(q);
  const { data: settings } = useUserSettings();
  const [choosing, setChoosing] = useState(false);
  const after = settings?.archive_after_days ?? 0;
  const searchButton = (
    <button
      type="button"
      className="icon-button"
      aria-label={search === undefined ? 'Search your archive' : 'Close search'}
      onClick={() => setSearch(search === undefined ? '' : undefined)}
    >
      {search === undefined ? <Search size={22} /> : <X size={22} />}
    </button>
  );

  return (
    <Page title="Archive" back="/settings" extra={searchButton} phoneExtra={searchButton}>
      {search === undefined ? (
        <>
          <p className="archive-note">Only you see these. Restore puts a post back with its old date, likes and replies.</p>
          {settings && (
            <button type="button" className="setting-row" onClick={() => setChoosing(true)}>
              <Clock size={20} />
              <span>
                <b>Archive old posts by itself</b>
                {after ? `After ${ARCHIVE_AFTER.find((c) => c.days === after)?.label}` : 'Off'}
              </span>
              <ChevronRight size={18} />
            </button>
          )}
        </>
      ) : (
        <label className="search-field" style={{ margin: '12px 20px' }}>
          <Search size={18} />
          <input
            type="search"
            autoFocus
            aria-label="Search your archive"
            placeholder="Search your archive"
            value={search}
            onChange={(e) => setSearch(e.target.value)}
          />
        </label>
      )}
      <EndlessList
        query={query}
        id={(post) => post.id}
        group={(post) => eventGroup(post.created_at, true)}
        row={(post) => <Row post={post} />}
        loading={<Loading />}
        empty={
          q ? (
            <Empty title="No archived posts found" text="Try another word." />
          ) : (
            <Empty title="Nothing archived" text="Posts you archive or that end after 24 hours show here." />
          )
        }
      />
      {choosing && <ArchiveOld now={after} onClose={() => setChoosing(false)} />}
    </Page>
  );
}

function Row({ post }: { post: ThreadItem }) {
  const router = useRouter();
  const openAgain = useComposeStore((s) => s.openAgain);
  const restore = useRestorePost(post);
  const remove = useDeletePost(post);
  const [deleting, setDeleting] = useState(false);
  const putBack = () =>
    restore.mutate(undefined, {
      onSuccess: () => toast('Post restored', { action: { label: 'View', onClick: () => router.push(`/thread/${post.id}`) } }),
      onError: () => toast.error("Couldn't restore", { action: { label: 'Try again', onClick: putBack } }),
    });
  const photos = post.media.length;
  const isDay = post.archive_rule === 'day';

  const postAgain = async () => {
    try {
      const { text, mentionMap } = decodeMentionsForEditing(post.content);
      const files = await prepareFiles(await Promise.all(post.media.map((m) => fetchFile(m.url))));
      openAgain({ part: { ...newPart(text), files }, mentions: mentionMap });
    } catch {
      toast.error("Couldn't load the photos", { action: { label: 'Try again', onClick: () => void postAgain() } });
    }
  };
  const download = () =>
    Promise.all(post.media.map((m) => downloadFile(m.url))).catch(() =>
      toast.error("Couldn't download", { action: { label: 'Try again', onClick: () => void download() } }),
    );
  const about = [dayMonth(post.created_at), post.archive_rule && RULES[post.archive_rule]];

  return (
    <div className="archive-row">
      <div>
        <PostText text={post.content || post.poll?.question || (photos === 1 ? 'A photo or video' : `${photos} photos or videos`)} />
        <p>{about.filter(Boolean).join('. ')}</p>
      </div>
      {!isDay && (
        <button type="button" className="button is-small" {...offWhile(restore.isPending)} onClick={putBack}>
          Restore
        </button>
      )}
      <Menu
        label="Archived post"
        trigger={(props) => (
          <button {...props} className="icon-button" aria-label="Options for this post">
            <MoreHorizontal size={20} />
          </button>
        )}
      >
        {isDay && (
          <MenuItem icon={<Send size={19} />} onSelect={() => void postAgain()}>
            Post again
          </MenuItem>
        )}
        {isDay && photos > 0 && (
          <MenuItem icon={<Download size={19} />} onSelect={() => void download()}>
            {photos > 1 ? 'Download photos' : 'Download photo'}
          </MenuItem>
        )}
        {isDay && <hr />}
        <MenuItem danger icon={<Trash2 size={19} />} onSelect={() => setDeleting(true)}>
          Delete
        </MenuItem>
      </Menu>
      {deleting && (
        <Ask
          danger
          title="Delete this post?"
          text="You cannot undo this."
          ok="Delete post"
          busy={remove.isPending}
          error={remove.isError ? "Couldn't delete the post. Try again." : undefined}
          onOk={() => remove.mutate(undefined, { onSuccess: () => toast('Post deleted') })}
          onClose={() => setDeleting(false)}
        />
      )}
    </div>
  );
}

function Loading() {
  return (
    <div role="status" aria-label="Loading archive">
      {['80%', '55%', '70%'].map((width) => (
        <div key={width} className="archive-row">
          <div>
            <span className="bone" style={{ display: 'block', width, height: 14 }} />
            <span className="bone" style={{ display: 'block', width: '40%', height: 12, marginTop: 9 }} />
          </div>
          <span className="bone" style={{ width: 76, height: 34, marginRight: 12 }} />
        </div>
      ))}
    </div>
  );
}
