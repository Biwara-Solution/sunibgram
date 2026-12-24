'use client';

import Link from 'next/link';
import { useState } from 'react';
import { toast } from 'sonner';
import { List } from '@/components/admin/List';
import { Card, exactTime, FEEDBACK_STATUS, Head, Label, Sheet, statusTexts } from '@/components/admin/parts';
import { ChevronDown } from '@/components/ui/icons';
import { Menu, MenuItem } from '@/components/ui/Menu';
import { DialogShell } from '@/components/ui/Modal';
import { PhotoStage } from '@/components/ui/PhotoStage';
import { useAdminAction, useAdminList } from '@/hooks/useAdmin';
import { errorText } from '@/lib/errorText';
import { getFeedback, setFeedbackStatus, type Feedback, type FeedbackStatus } from '@/lib/services/admin';
import { timeAgo } from '@/lib/utils';
import { offWhile } from '@/lib/offWhile';

const KIND = { bug: 'Bug', feature_request: 'Idea' };

function FeedbackSheet({ item, onClose }: { item: Feedback; onClose: () => void }) {
  const [photo, setPhoto] = useState<number>();
  const change = useAdminAction((status: FeedbackStatus, token) => setFeedbackStatus(item.id, status, token), { quiet: true });
  const images = item.images ?? [];
  return (
    <Sheet
      title={item.type === 'bug' ? 'Bug' : 'Idea'}
      text="Opened from the list"
      onClose={onClose}
      footer={
        <>
          {change.isError && (
            <p role="alert" className="error-text">
              {errorText(change.error, "Couldn't save. Try again.")}
            </p>
          )}
          <Menu
            label="Status"
            width={200}
            trigger={(props) => (
              <button {...props} className="button" {...offWhile(change.isPending)}>
                Change status
                <ChevronDown size={16} />
              </button>
            )}
          >
            {(Object.keys(FEEDBACK_STATUS) as FeedbackStatus[]).map((status) => (
              <MenuItem
                key={status}
                checked={item.status === status}
                onSelect={() =>
                  change.mutate(status, {
                    onSuccess: () => {
                      onClose();
                      toast(`Status is now ${FEEDBACK_STATUS[status].text}`);
                    },
                  })
                }
              >
                {FEEDBACK_STATUS[status].text}
              </MenuItem>
            ))}
          </Menu>
        </>
      }
    >
      <Card title="Message">
        <p className="adm-quote">{item.body}</p>
        {images.length > 0 && (
          <div className="adm-photos">
            {images.map((url, i) => (
              <button key={url} type="button" aria-label={`Open picture ${i + 1} of ${images.length}`} onClick={() => setPhoto(i)}>
                {/* eslint-disable-next-line @next/next/no-img-element */}
                <img src={url} alt="" width={120} height={120} loading="lazy" />
              </button>
            ))}
          </div>
        )}
      </Card>
      <Card
        title="Details"
        facts={[
          [
            'From',
            <Link key="from" href={`/profile/${item.author.user_id}`} className="adm-open">
              {item.author.username}
            </Link>,
          ],
          ['Sent', exactTime(item.created_at)],
          ['Status', FEEDBACK_STATUS[item.status].text],
        ]}
      />
      {photo !== undefined && (
        <DialogShell label="Picture" className="viewer" onClose={() => setPhoto(undefined)}>
          <PhotoStage
            photos={images.map((url) => ({ url, alt: `Picture from ${item.author.username}` }))}
            start={photo}
            onClose={() => setPhoto(undefined)}
          />
        </DialogShell>
      )}
    </Sheet>
  );
}

export default function AdminFeedbackPage() {
  const list = useAdminList('feedback', getFeedback);
  const [open, setOpen] = useState<Feedback>();

  return (
    <>
      <Head title="Feedback" />
      <List
        list={list}
        name={['message', 'messages']}
        search="Search feedback"
        filter={{ label: 'Status', options: statusTexts(FEEDBACK_STATUS) }}
        rowKey={(f) => f.id}
        empty="What students send from Settings shows here."
        columns={[
          {
            title: 'Message',
            width: 42,
            cell: (f) => (
              <>
                <button type="button" className="adm-open is-cut" onClick={() => setOpen(f)}>
                  {f.body.trim().split('\n')[0]}
                </button>
                <small className="is-phone">
                  {KIND[f.type]}, {f.author.username}
                </small>
              </>
            ),
          },
          { title: 'Kind', width: 12, wide: true, cell: (f) => KIND[f.type] },
          { title: 'From', width: 14, wide: true, cell: (f) => f.author.username },
          { title: 'When', width: 14, wide: true, cell: (f) => <time title={exactTime(f.created_at)}>{timeAgo(f.created_at)}</time> },
          { title: 'Status', width: 18, cell: (f) => <Label {...FEEDBACK_STATUS[f.status]} /> },
        ]}
      />
      {open && <FeedbackSheet item={open} onClose={() => setOpen(undefined)} />}
    </>
  );
}
