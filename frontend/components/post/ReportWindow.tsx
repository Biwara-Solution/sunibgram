'use client';

import { useState } from 'react';
import { toast } from 'sonner';
import { Modal } from '@/components/ui/Modal';
import { useReportPost, useReportUser, useViolations } from '@/hooks/useReports';
import { offWhile } from '@/lib/offWhile';

/** For a post or an account. */
export function ReportWindow({ target, onClose }: { target: { post: number } | { user: number }; onClose: () => void }) {
  const reasons = useViolations();
  const reportPost = useReportPost();
  const reportUser = useReportUser();
  const [reason, setReason] = useState('');
  const [note, setNote] = useState('');
  const busy = reportPost.isPending || reportUser.isPending;
  const failed = reportPost.isError || reportUser.isError;

  const send = () => {
    const done = {
      onSuccess: () => {
        toast('Report sent');
        onClose();
      },
    };
    const shared = { violation_id: reason, explanation: note.trim() };
    if ('post' in target) reportPost.mutate({ ...shared, reported_post_id: target.post }, done);
    else reportUser.mutate({ ...shared, reported_user_id: target.user }, done);
  };

  return (
    <Modal
      title="Report"
      width={460}
      onClose={onClose}
      footer={
        <button type="button" className="button is-solid" style={{ width: '100%' }} {...offWhile(!reason || busy)} onClick={send}>
          Send report
        </button>
      }
    >
      <div style={{ padding: '16px 20px' }}>
        <fieldset className="choices">
          <legend>What is wrong with it?</legend>
          {reasons.isLoading && <span className="bone" style={{ height: 220 }} />}
          {reasons.isError && (
            <p role="alert" className="error-text">
              Couldn&apos;t load the list.{' '}
              <button type="button" className="link" onClick={() => void reasons.refetch()}>
                Try again
              </button>
            </p>
          )}
          {reasons.data?.data.map((v) => (
            <label key={v.id} className="choice">
              <input type="radio" name="reason" value={v.id} checked={reason === v.id} onChange={() => setReason(v.id)} />
              {v.name}
            </label>
          ))}
        </fieldset>
        {reason && (
          <label className="field" style={{ marginTop: 8 }}>
            <span>Anything we should know? (optional)</span>
            <textarea rows={3} maxLength={2000} value={note} onChange={(e) => setNote(e.target.value)} />
          </label>
        )}
        {failed && (
          <p role="alert" className="error-text">
            Couldn&apos;t send the report. Try again.
          </p>
        )}
      </div>
    </Modal>
  );
}
