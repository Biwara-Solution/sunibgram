import { CommunityEventView } from '@/components/community-events/CommunityEventView';

export default async function CommunityEventPage({ params }: { params: Promise<{ id: string }> }) {
  const id = Number((await params).id);
  return <CommunityEventView key={id} id={id} />;
}
