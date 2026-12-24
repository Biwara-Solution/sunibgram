'use client';

import dynamic from 'next/dynamic';
import Link from 'next/link';
import { useRouter } from 'next/navigation';
import { useState } from 'react';
import { toast } from 'sonner';
import { Archive, Ban, BarChart3, Eye, EyeOff, Flag, Link2, MessageCircle, MoreHorizontal, Pencil, Pin, PinOff, Trash2, VolumeX, X } from '@/components/ui/icons';
import { Menu, MenuItem } from '@/components/ui/Menu';
import { Ask, Modal } from '@/components/ui/Modal';
import { isDeletedWithCommunity, usePinCommunityPost, useRemoveCommunityPost } from '@/hooks/useCommunityMutations';
import { usePinEventPost } from '@/hooks/useEvents';
import type { FoldKind } from '@/hooks/usePostModeration';
import { useCopyLink } from '@/hooks/useShareThread';
import { useArchivePost, useDeletePost, usePinPost } from '@/hooks/useThreadManagement';
import { errorText } from '@/lib/errorText';
import type { CommunityVisibility } from '@/lib/services/communities';
import type { ThreadItem } from '@/lib/services/threads';
import { postIdOf } from '@/lib/threadCache';
import { useAuthStore } from '@/stores/authStore';

const ReplyRule = dynamic(() => import('./ReplyRule').then((m) => m.ReplyRule), { ssr: false });
const ReportWindow = dynamic(() => import('./ReportWindow').then((m) => m.ReportWindow), { ssr: false });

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
  /** Set when the reader is an admin of the post's community. Says what kind it is. */
  communityAdmin?: CommunityVisibility;
  /** The reader organises the event that this list of posts is about. */
  eventOrganiser?: boolean;
  onEdit: () => void;
  onFold: (kind: FoldKind) => void;
  onDeleted?: () => void;
}

export function PostMenu({ post, communityAdmin, eventOrganiser, onEdit, onFold, onDeleted }: PostMenuProps) {
  const router = useRouter();
  const myId = useAuthStore((s) => s.user?.id);
  const [opened, setOpened] = useState<'why' | 'report' | 'replies' | 'delete' | 'remove'>();
  const id = postIdOf(post);
  const copyLink = useCopyLink(id);
  const remove = useDeletePost(post);
  const kind = communityAdmin ?? 'PUBLIC';
  const isAdmin = !!communityAdmin && !!post.community;
  const isLost = isDeletedWithCommunity(post, kind);
  const pin = usePinPost(post);
  const archive = useArchivePost(post);
  const pinInCommunity = usePinCommunityPost(post);
  const pinInEvent = usePinEventPost(post);
  const takeOut = useRemoveCommunityPost(post, kind);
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
        {isAdmin && !post.parent_id && (
          <MenuItem icon={post.pinned_by_admin ? <PinOff size={19} /> : <Pin size={19} />} onSelect={() => pinInCommunity.mutate()}>
            {post.pinned_by_admin ? 'Unpin in community' : 'Pin in community'}
          </MenuItem>
        )}
        {eventOrganiser && !post.parent_id && (
          <MenuItem icon={post.pinned_by_event_admin ? <PinOff size={19} /> : <Pin size={19} />} onSelect={() => pinInEvent.mutate()}>
            {post.pinned_by_event_admin ? 'Unpin in event' : 'Pin in event'}
          </MenuItem>
        )}
        {mine && (
          <MenuItem icon={<Pencil size={19} />} onSelect={onEdit}>
            Edit
          </MenuItem>
        )}
        {mine && !post.parent_id && !post.ends_at && (
          <MenuItem icon={post.is_pin ? <PinOff size={19} /> : <Pin size={19} />} onSelect={() => pin.mutate()}>
            {post.is_pin ? 'Unpin from profile' : 'Pin to profile'}
          </MenuItem>
        )}
        {mine && !post.parent_id && (
          <MenuItem icon={<Archive size={19} />} onSelect={() => archive.mutate(undefined, { onSuccess: onDeleted })}>
            Archive
          </MenuItem>
        )}
        {mine && !post.parent_id && !post.community && !post.ends_at && (
          <MenuItem icon={<MessageCircle size={19} />} onSelect={() => setOpened('replies')}>
            Who can reply
          </MenuItem>
        )}
        {mine && (
          <MenuItem icon={<BarChart3 size={19} />} onSelect={() => router.push(`/insights/${id}`)}>
            Insights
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
            {isAdmin && (
              <MenuItem danger icon={<X size={19} />} onSelect={() => setOpened('remove')}>
                Remove from community
              </MenuItem>
            )}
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
      {opened === 'replies' && <ReplyRule post={post} onClose={close} />}
      {opened === 'report' && <ReportWindow target={{ post: id }} onClose={close} />}
      {opened === 'remove' && (
        <Ask
          danger
          title={post.parent_id ? 'Remove this reply?' : 'Remove this post?'}
          text={isLost ? 'It is deleted for everyone. You cannot undo this.' : `It stays on the profile of ${name}, without the community.`}
          ok="Remove"
          busy={takeOut.isPending}
          error={takeOut.isError ? errorText(takeOut.error, "Couldn't remove it. Try again.") : undefined}
          onOk={() =>
            takeOut.mutate(undefined, {
              onSuccess: () => {
                close();
                toast('Removed from the community');
                if (isLost) onDeleted?.();
              },
            })
          }
          onClose={close}
        />
      )}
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
          error={remove.isError ? errorText(remove.error, "Couldn't delete the post. Try again.") : undefined}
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
