'use client';

import Link from 'next/link';
import { useState } from 'react';
import { toast } from 'sonner';
import { PostMedia } from '@/components/post/PostMedia';
import { PostHead, PostPhoto, PostText } from '@/components/post/PostParts';
import { Avatar } from '@/components/shared/Avatar';
import { Ask, DialogShell } from '@/components/ui/Modal';
import { PhotoStage } from '@/components/ui/PhotoStage';
import { useAdminAction, useAdminQuery } from '@/hooks/useAdmin';
import { errorText } from '@/lib/errorText';
import {
  getReport,
  removeReportedPost,
  setReportStatus,
  type Report,
  type ReportDetail,
  type ReportStatus,
} from '@/lib/services/admin';
import type { FeedParentContext, ThreadItem } from '@/lib/services/threads';
import { shortTimeAgo, timeAgo } from '@/lib/utils';
import { Card, exactTime, Failed, Loading, REPORT_STATUS, Sheet } from './parts';
import { offWhile } from '@/lib/offWhile';

/** A post without buttons: an admin reads it here and does not like or answer it. */
function ReadPost({ post, line }: { post: ThreadItem | FeedParentContext; line?: boolean }) {
  const [photo, setPhoto] = useState<number>();
  const { author, media, poll } = post;
  return (
    <div className="post-row" data-line={line || undefined}>
      <PostPhoto author={author} />
      <div>
        <PostHead
          id={post.id}
          author={author}
          community={post.community}
          time={shortTimeAgo(timeAgo(post.created_at))}
          exactTime={exactTime(post.created_at)}
        />
        <PostText text={post.content} full />
        <PostMedia media={media} author={author.username} onOpen={setPhoto} />
        {poll && (
          <ul className="adm-poll">
            {poll.options.map((o) => (
              <li key={o.option_id}>
                {/* eslint-disable-next-line @next/next/no-img-element */}
                {o.image_url && <img src={o.image_url} alt="" width={48} height={48} loading="lazy" />}
                {o.label}
              </li>
            ))}
          </ul>
        )}
      </div>
      {photo !== undefined && (
        <DialogShell label={`Photo by ${author.username}`} className="viewer" onClose={() => setPhoto(undefined)}>
          <PhotoStage
            photos={media.map((m) => ({ url: m.url, alt: `Photo by ${author.username}`, width: m.width, height: m.height }))}
            start={photo}
            onClose={() => setPhoto(undefined)}
          />
        </DialogShell>
      )}
    </div>
  );
}

function Reported({ report }: { report: ReportDetail }) {
  const { post, person, about, text } = report;
  if (post) {
    const parent = post.parent_context;
    return (
      <div className="adm-frame adm-post">
        {parent && <ReadPost post={parent} line />}
        <ReadPost post={post} />
      </div>
    );
  }
  return (
    <div className="adm-frame adm-post">
      {person ? (
        <div className="adm-person">
          <Avatar username={person.username} avatarUrl={person.avatar_url} size={36} />
          <Link href={`/profile/${person.user_id}`} className="adm-open">
            {person.username}
          </Link>
        </div>
      ) : (
        <p>The account is gone.</p>
      )}
      {about !== 'person' && (
        <>
          {text && <PostText text={text} full />}
          <p className="adm-note">This {about} is gone. {text ? 'The text was kept with the report.' : 'It had no text.'}</p>
        </>
      )}
    </div>
  );
}

const TEXT = {
  person: 'The account that was reported',
  post: 'The post as students see it',
  reply: 'The reply with the post it answers',
};

interface ReportSheetProps {
  report: Report;
  /** Opens the next report that waits. Missing when there is none. */
  onNext?: () => void;
  onClose: () => void;
}

export function ReportSheet({ report: row, onNext, onClose }: ReportSheetProps) {
  const { data: report, error, isError, refetch } = useAdminQuery(['report', row.id], (token) => getReport(row.id, token));
  const [asking, setAsking] = useState(false);
  const undo = useAdminAction((id: string, token) => setReportStatus(id, 'pending', token));
  const close = useAdminAction((status: ReportStatus, token) => setReportStatus(row.id, status, token), { quiet: true });
  const remove = useAdminAction((_: void, token) => removeReportedPost(row.id, token), { quiet: true });

  const closeWith = (status: 'resolved' | 'rejected') =>
    close.mutate(status, {
      onSuccess: () => {
        onClose();
        toast(status === 'resolved' ? 'Report solved' : row.about === 'person' ? 'Report rejected' : `Report rejected, ${row.about} stays`, {
          action: { label: 'Undo', onClick: () => undo.mutate(row.id) },
        });
      },
    });

  const kind = row.about === 'reply' ? 'reply' : 'post';
  const problem = close.error && errorText(close.error, "Couldn't save. Try again.");
  const before = report && [
    [`Reports about ${report.person?.username ?? 'this account'}`, report.other_reports.toLocaleString('en')] as [string, string],
    ...(report.about === 'person' ? [] : [[`Reports about this ${kind}`, report.same_post.toLocaleString('en')] as [string, string]]),
  ];

  return (
    <Sheet
      title="Check a report"
      text={TEXT[row.about]}
      onClose={onClose}
      footer={
        report &&
        (report.status === 'pending' ? (
          <>
            {problem && (
              <p role="alert" className="error-text">
                {problem}
              </p>
            )}
            <button type="button" className="button" {...offWhile(close.isPending)} onClick={() => closeWith('rejected')}>
              Reject report
            </button>
            {report.post ? (
              <button type="button" className="button is-danger" {...offWhile(close.isPending)} onClick={() => setAsking(true)}>
                Remove {kind}
              </button>
            ) : (
              <button type="button" className="button is-solid" {...offWhile(close.isPending)} onClick={() => closeWith('resolved')}>
                Mark solved
              </button>
            )}
          </>
        ) : (
          <>
            <p>
              {report.closed_by ?? 'An admin'} {close.isError || remove.isError ? 'already closed' : 'closed'} this report
              {report.closed_at ? ` ${timeAgo(report.closed_at)}` : ''}.
            </p>
            {onNext && (
              <button type="button" className="button" onClick={onNext}>
                Next report
              </button>
            )}
          </>
        ))
      }
    >
      {isError && !report ? (
        <Failed title="Couldn't load the report" error={error} retry={() => void refetch()} />
      ) : !report ? (
        <Loading name="the report" />
      ) : (
        <>
          <Reported report={report} />
          <Card
            title="Report"
            facts={[
              ['Type', report.type],
              ['Reported by', report.reporter.username || 'Deleted account'],
              ['Sent', exactTime(report.created_at)],
              ['Status', REPORT_STATUS[report.status].text],
            ]}
          >
            {report.explanation && <p className="adm-quote">{report.explanation}</p>}
          </Card>
          <Card title="Before this" facts={before} />
        </>
      )}
      {asking && (
        <Ask
          title={`Remove this ${kind}?`}
          text="The author gets a notice with the reason. This cannot be undone."
          ok={`Remove ${kind}`}
          danger
          busy={remove.isPending}
          error={remove.isError ? errorText(remove.error, `Couldn't remove the ${kind}. Try again.`) : undefined}
          onOk={() =>
            remove.mutate(undefined, {
              onSuccess: () => {
                onClose();
                toast(`${kind === 'reply' ? 'Reply' : 'Post'} removed, report solved`);
              },
            })
          }
          onClose={() => setAsking(false)}
        />
      )}
    </Sheet>
  );
}
