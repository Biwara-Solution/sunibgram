import { EventView } from '@/components/events/EventView';

export default async function EventPage({ params }: { params: Promise<{ id: string }> }) {
  const { id } = await params;
  return <EventView key={id} id={id} />;
}
