/** The shape of a post that is still loading. It has the size of a real one, so nothing jumps. */
export function PostSkeleton({ photo }: { photo?: boolean }) {
  return (
    <div className="post-loading">
      <span className="bone" style={{ flex: 'none', width: 36, height: 36, borderRadius: '50%' }} />
      <div style={{ display: 'flex', flex: 1, flexDirection: 'column', gap: 9, paddingTop: 4 }}>
        <span className="bone" style={{ width: '34%', height: 12 }} />
        <span className="bone" style={{ width: '92%', height: 12 }} />
        <span className="bone" style={{ width: '64%', height: 12 }} />
        {photo && <span className="bone" style={{ height: 260, borderRadius: 8 }} />}
      </div>
    </div>
  );
}

export function PostSkeletons() {
  return (
    <div role="status" aria-label="Loading posts">
      <PostSkeleton />
      <PostSkeleton photo />
      <PostSkeleton />
    </div>
  );
}
