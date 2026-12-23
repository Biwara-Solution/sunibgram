'use client';

import Link from 'next/link';
import { useState } from 'react';
import { toast } from 'sonner';
import { Ban, Eye, EyeOff, Flag, Link2, MoreHorizontal, Pencil, Pin, PinOff, Trash2, VolumeX } from '@/components/ui/icons';
import { Menu, MenuItem } from '@/components/ui/Menu';
import { Ask, Modal } from '@/components/ui/Modal';
import { usePinCommunityThread, useUnpinCommunityThread } from '@/hooks/useCommunityMutations';
import type { FoldKind } from '@/hooks/usePostModeration';
import { useCopyLink } from '@/hooks/useShareThread';
import { useDeletePost } from '@/hooks/useThreadManagement';
import type { ThreadItem } from '@/lib/services/threads';
import { postIdOf } from '@/lib/threadCache';
import { useAuthStore } from '@/stores/authStore';
import { ReportWindow } from './ReportWindow';

function whyText({ reason, author, community }: ThreadItem): string {
  switch (reason?.kind) {
    case 'replies':
      return `You reply to ${author.username} often.`;
    case 'community':
      return `It is in ${community?.name ?? 'a community'}, your community.`;
    case 'following':
      return `You follow ${author.username}.`;
    case 'friends':
      return reason.count === 1 ? 'Someone you follow liked it.' : `${reason.count} people you follow liked it.`;
    case 'faculty':
      return 'It is new in your faculty.';
    case 'popular':
      return 'It is popular on campus.';
    default:
      return 'It is a new post on campus.';
  }
}

interface PostMenuProps {
  post: ThreadItem;
  /** The reader runs the community this list belongs to. */
  communityAdmin?: boolean;
  onEdit: () => void;
  onFold: (kind: FoldKind) => void;
  onDeleted?: () => void;
}

export function PostMenu({ post, communityAdmin, onEdit, onFold, onDeleted }: PostMenuProps) {
  const myId = useAuthStore((s) => s.user?.id);
  const [opened, setOpened] = useState<'why' | 'report' | 'delete'>();
  const id = postIdOf(post);
  const copyLink = useCopyLink(id);
  const remove = useDeletePost(post);
  const communityId = post.community?.id ?? 0;
  const pin = usePinCommunityThread(communityId);
  const unpin = useUnpinCommunityThread(communityId);
  const mine = post.author.id === myId;
  const name = post.author.username;
  const replies = post.stats.comments;
  const close = () => setOpened(undefined);

  return (
    <>
      <Menu
        label="Post"
        className="post-menu"
        trigger={(props) => (
          <button {...props} className="icon-button" aria-label="More options for this post">
            <MoreHorizontal size={20} />
          </button>
        )}
      >
        {communityAdmin && (
          <MenuItem
            icon={post.pinned_by_admin ? <PinOff size={19} /> : <Pin size={19} />}
            onSelect={() =>
              (post.pinned_by_admin ? unpin : pin).mutate(id, {
                onSuccess: () => toast(post.pinned_by_admin ? 'Unpinned' : 'Pinned in the community'),
                onError: () => toast.error("Couldn't change the pin"),
              })
            }
          >
            {post.pinned_by_admin ? 'Unpin in community' : 'Pin in community'}
          </MenuItem>
        )}
        {mine && (
          <MenuItem icon={<Pencil size={19} />} onSelect={onEdit}>
            Edit
          </MenuItem>
        )}
        <MenuItem icon={<Link2 size={19} />} onSelect={() => void copyLink()}>
          Copy link
        </MenuItem>
        <hr />
        {!mine && post.reason && (
          <>
            <MenuItem icon={<EyeOff size={19} />} onSelect={() => onFold('hide')}>
              Not interested
            </MenuItem>
            <MenuItem icon={<Eye size={19} />} onSelect={() => setOpened('why')}>
              Why you see this
            </MenuItem>
            <hr />
          </>
        )}
        {mine ? (
          <MenuItem danger icon={<Trash2 size={19} />} onSelect={() => setOpened('delete')}>
            Delete
          </MenuItem>
        ) : (
          <>
            <MenuItem icon={<VolumeX size={19} />} onSelect={() => onFold('mute')}>
              Mute {name}
            </MenuItem>
            <MenuItem danger icon={<Ban size={19} />} onSelect={() => onFold('block')}>
              Block {name}
            </MenuItem>
            <MenuItem danger icon={<Flag size={19} />} onSelect={() => setOpened('report')}>
              Report
            </MenuItem>
          </>
        )}
      </Menu>
      {opened === 'why' && (
        <Modal title="Why you see this" width={420} onClose={close}>
          <div style={{ padding: 20 }}>
            <p>{whyText(post)}</p>
            <p style={{ marginTop: 12 }}>
              <Link href="/about/algorithm" className="link" style={{ color: 'var(--link)' }}>
                How the feed works
              </Link>
            </p>
          </div>
        </Modal>
      )}
      {opened === 'report' && <ReportWindow target={{ post: id }} onClose={close} />}
      {opened === 'delete' && (
        <Ask
          danger
          title="Delete this post?"
          text={
            replies > 0
              ? `Its ${replies === 1 ? 'reply stays' : `${replies} replies stay`}, without your post above. You cannot undo this.`
              : 'You cannot undo this.'
          }
          ok="Delete post"
          busy={remove.isPending}
          error={remove.isError ? "Couldn't delete the post. Try again." : undefined}
          onOk={() =>
            remove.mutate(undefined, {
              onSuccess: () => {
                toast('Post deleted');
                onDeleted?.();
              },
            })
          }
          onClose={close}
        />
      )}
    </>
  );
}
