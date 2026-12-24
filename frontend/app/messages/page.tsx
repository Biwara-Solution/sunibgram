'use client';

import dynamic from 'next/dynamic';
import { useRouter, useSearchParams } from 'next/navigation';
import { Suspense, useEffect, useState } from 'react';
import { ChatList } from '@/components/chat/ChatList';
import { Conversation } from '@/components/chat/Conversation';
import { Page } from '@/components/layout/Page';
import { Empty } from '@/components/ui/Empty';
import { Pencil } from '@/components/ui/icons';
import { useChatStore } from '@/stores/chatStore';

const NewMessage = dynamic(() => import('@/components/chat/NewMessage').then((m) => m.NewMessage), { ssr: false });

function MessagesPage() {
  const router = useRouter();
  const roomId = Number(useSearchParams().get('room')) || null;
  const setActiveRoomId = useChatStore((s) => s.setActiveRoomId);
  const [writing, setWriting] = useState(false);

  // Live events do not count messages as unread in the conversation on screen.
  useEffect(() => {
    setActiveRoomId(roomId);
    return () => setActiveRoomId(null);
  }, [roomId, setActiveRoomId]);

  const pencil = (
    <button
      type="button"
      className="icon-button"
      aria-label="New message"
      title="New message"
      onClick={() => setWriting(true)}
    >
      <Pencil size={21} />
    </button>
  );

  return (
    <div className="messages" data-show={roomId ? 'page' : 'list'}>
      <section aria-label="Messages">
        <Page title="Messages" extra={pencil} phoneExtra={pencil} isList={!!roomId}>
          <ChatList openId={roomId} onNew={() => setWriting(true)} />
        </Page>
      </section>
      <section aria-label="Conversation">
        {roomId ? (
          <Conversation roomId={roomId} />
        ) : (
          <div className="messages-middle">
            <Empty title="Pick a conversation" text="Or write to someone new. Everyone here is a verified student.">
              <button type="button" className="button is-solid" onClick={() => setWriting(true)}>
                New message
              </button>
            </Empty>
          </div>
        )}
      </section>
      {writing && (
        <NewMessage
          onClose={() => setWriting(false)}
          onOpen={(id) => {
            setWriting(false);
            router[roomId ? 'replace' : 'push'](`/messages?room=${id}`);
          }}
        />
      )}
    </div>
  );
}

export default function MessagesRoute() {
  return (
    <Suspense>
      <MessagesPage />
    </Suspense>
  );
}
