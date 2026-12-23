'use client';

import Link from 'next/link';
import { useParams, useRouter } from 'next/navigation';
import { useState } from 'react';
import { toast } from 'sonner';
import { PostList } from '@/components/feed/PostList';
import { Page } from '@/components/layout/Page';
import { ChoosePosts } from '@/components/saved/ChoosePosts';
import { CollectionForm } from '@/components/saved/CollectionForm';
import { Empty } from '@/components/ui/Empty';
import { MoreHorizontal, Pencil, Plus, Trash2 } from '@/components/ui/icons';
import { Menu, MenuItem } from '@/components/ui/Menu';
import { Ask } from '@/components/ui/Modal';
import { useCollectionPosts, useCollections, useDeleteCollection } from '@/hooks/useCollections';
import { postIdOf } from '@/lib/threadCache';

export default function CollectionPage() {
  const id = Number(useParams<{ id: string }>().id);
  const router = useRouter();
  const [opened, setOpened] = useState<'edit' | 'add' | 'delete'>();
  const collections = useCollections();
  const posts = useCollectionPosts(id);
  const remove = useDeleteCollection();
  const collection = collections.data?.data.find((c) => c.id === id);
  const close = () => setOpened(undefined);

  if (collections.data && !collection) {
    return (
      <Page title="Collection" back="/bookmarks">
        <Empty title="No collection here" text="The link is wrong, or you deleted it.">
          <Link href="/bookmarks/all" className="button">
            All saved posts
          </Link>
        </Empty>
      </Page>
    );
  }

  const menu = collection && (
    <Menu
      label="Edit or delete this collection"
      trigger={(props) => (
        <button {...props} className="icon-button" aria-label="Edit or delete this collection">
          <MoreHorizontal size={22} />
        </button>
      )}
    >
      <MenuItem icon={<Plus size={19} />} onSelect={() => setOpened('add')}>
        Add posts
      </MenuItem>
      <MenuItem icon={<Pencil size={19} />} onSelect={() => setOpened('edit')}>
        Edit
      </MenuItem>
      <MenuItem danger icon={<Trash2 size={19} />} onSelect={() => setOpened('delete')}>
        Delete collection
      </MenuItem>
    </Menu>
  );

  return (
    <Page title={collection?.name ?? 'Collection'} back="/bookmarks" extra={menu} phoneExtra={menu ?? <span />}>
      {collection?.description && <p className="feed-intro">{collection.description}</p>}
      <PostList
        name={`collection-${id}`}
        query={posts}
        empty={
          <Empty title="This collection is empty" text="Add posts that you saved.">
            <button type="button" className="button is-solid" onClick={() => setOpened('add')}>
              Choose posts
            </button>
          </Empty>
        }
      />
      {opened === 'edit' && <CollectionForm collection={collection} onClose={close} />}
      {opened === 'add' && (
        <ChoosePosts
          collectionId={id}
          has={new Set(posts.data?.pages.flatMap((page) => page.data.map(postIdOf)))}
          onClose={close}
        />
      )}
      {opened === 'delete' && collection && (
        <Ask
          title={`Delete ${collection.name}?`}
          text="The posts stay in All saved posts."
          ok="Delete collection"
          danger
          busy={remove.isPending}
          error={remove.isError ? "The collection wasn't deleted. Try again." : undefined}
          onOk={() =>
            remove.mutate(id, {
              onSuccess: () => {
                toast('Collection deleted');
                router.replace('/bookmarks');
              },
            })
          }
          onClose={close}
        />
      )}
    </Page>
  );
}
