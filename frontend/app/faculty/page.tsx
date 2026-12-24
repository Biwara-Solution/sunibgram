'use client';

import { FeedLinks } from '@/components/feed/FeedLinks';
import { PostList } from '@/components/feed/PostList';
import { Page } from '@/components/layout/Page';
import { PostSkeletons } from '@/components/post/PostSkeleton';
import { Empty } from '@/components/ui/Empty';
import { useFacultyThreads } from '@/hooks/useFacultyThreads';
import { useMyProfile } from '@/hooks/useMyProfile';

function FacultyFeed({ id, name }: { id: number; name: string }) {
  const feed = useFacultyThreads(id);
  return (
    <>
      <p className="feed-intro">
        Public posts by students of {name}, newest first. Your faculty comes from your account and cannot be changed here.
      </p>
      <PostList
        seenIn="faculty"
        name="faculty"
        query={feed}
        empty={<Empty title="No posts yet" text="Nobody in your faculty has posted. Yours can be the first." />}
        end="That is everything from your faculty."
      />
    </>
  );
}

export default function FacultyPage() {
  const me = useMyProfile();
  const faculty = me.data?.faculty;
  return (
    <Page title="My faculty">
      <FeedLinks />
      {faculty ? (
        <FacultyFeed id={faculty.faculty_id} name={faculty.faculty_name} />
      ) : me.isError ? (
        <Empty title="Couldn't load your faculty">
          <button type="button" className="button is-solid" onClick={() => void me.refetch()}>
            Try again
          </button>
        </Empty>
      ) : me.data ? (
        <Empty title="Your account has no faculty" text="An admin can add it. Send us feedback from the menu." />
      ) : (
        <PostSkeletons />
      )}
    </Page>
  );
}
