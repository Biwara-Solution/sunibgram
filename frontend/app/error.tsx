'use client';

import { useQueryClient } from '@tanstack/react-query';
import { Empty } from '@/components/ui/Empty';
import { AlertTriangle } from '@/components/ui/icons';

/** A page that could not be drawn. The menu around it stays. */
export default function PageError({ unstable_retry }: { error: Error; unstable_retry: () => void }) {
  const queryClient = useQueryClient();
  const retry = () => {
    // What could not be drawn may be in the cache, so it is loaded again.
    queryClient.removeQueries();
    unstable_retry();
  };
  return (
    <div role="alert">
      <Empty title="Couldn't show this page" icon={<AlertTriangle size={26} />}>
        <button type="button" className="button is-solid" onClick={retry}>
          Try again
        </button>
      </Empty>
    </div>
  );
}
