'use client';

import Link from 'next/link';
import { useRouter } from 'next/navigation';
import { useEffect, useRef, useState } from 'react';
import { toast } from 'sonner';
import { ImageCropModal } from '@/components/profile/ImageCropModal';
import { Avatar } from '@/components/shared/Avatar';
import { FacultyTag } from '@/components/shared/FacultyTag';
import { PeopleLoading } from '@/components/shared/PersonRow';
import { ChevronRight, Pencil, Users } from '@/components/ui/icons';
import { Ask, Modal } from '@/components/ui/Modal';
import {
  useAddGroupMembers,
  useEndGroup,
  useRemoveGroupMember,
  useUpdateGroupRoom,
} from '@/hooks/chat/useCreateChatRoom';
import { useGroupMembers } from '@/hooks/chat/useGroupMembers';
import { peopleCount, roomName } from '@/lib/chatText';
import { errorText } from '@/lib/errorText';
import type { ChatRoom, GroupMember } from '@/lib/services/chat';
import { useAuthStore } from '@/stores/authStore';
import { GROUP_NAME_MAX } from './NewMessage';
import { PickPeople, type Person } from './PickPeople';
import { offWhile } from '@/lib/offWhile';

interface GroupSettingsProps {
  room: ChatRoom;
  onClose: () => void;
}

export function GroupSettings({ room, onClose }: GroupSettingsProps) {
  const router = useRouter();
  const [part, setPart] = useState<'main' | 'look' | 'people' | 'add'>('main');
  const [ending, setEnding] = useState<'leave' | 'delete'>();
  const name = roomName(room);
  const end = useEndGroup(room.room_id, (how) => {
    toast(how === 'delete' ? 'Group deleted' : `You left ${name}`);
    router.replace('/messages');
  });
  const back = () => setPart('main');

  if (part === 'look') return <Look room={room} onClose={back} />;
  if (part === 'people') return <People room={room} onAdd={() => setPart('add')} onClose={back} />;
  if (part === 'add') return <Add room={room} onClose={() => setPart('people')} />;
  return (
    <Modal title="Group settings" width={460} onClose={onClose}>
      <button type="button" className="setting-row" data-autofocus onClick={() => setPart('look')}>
        <Pencil size={20} />
        <span>
          <b className="truncate">{name}</b>
          Change name or picture
        </span>
        <ChevronRight size={18} />
      </button>
      <button type="button" className="setting-row" onClick={() => setPart('people')}>
        <Users size={20} />
        <span>
          <b>{peopleCount(room.member_count)}</b>
          {room.is_owner ? 'Add or remove people' : 'See or add people'}
        </span>
        <ChevronRight size={18} />
      </button>
      <div className="setting-buttons">
        <button type="button" className="button" onClick={() => setEnding('leave')}>
          Leave group
        </button>
        {room.is_owner && (
          <button type="button" className="button is-danger" onClick={() => setEnding('delete')}>
            Delete group
          </button>
        )}
      </div>
      {ending && (
        <Ask
          danger={ending === 'delete'}
          title={ending === 'delete' ? `Delete ${name}?` : `Leave ${name}?`}
          text={
            ending === 'delete'
              ? 'Every message goes away for everyone in it. You cannot undo this.'
              : 'You no longer see its messages. Someone in the group has to add you to come back.'
          }
          ok={ending === 'delete' ? 'Delete group' : 'Leave group'}
          busy={end.isPending}
          error={end.isError ? errorText(end.error, `Couldn't ${ending} the group. Try again.`) : undefined}
          onOk={() => end.mutate(ending)}
          onClose={() => {
            end.reset();
            setEnding(undefined);
          }}
        />
      )}
    </Modal>
  );
}

function Look({ room, onClose }: GroupSettingsProps) {
  const file = useRef<HTMLInputElement>(null);
  const [name, setName] = useState(room.name ?? '');
  const [photo, setPhoto] = useState<{ file: File; url: string }>();
  const [crop, setCrop] = useState<{ src: string; name: string }>();
  const update = useUpdateGroupRoom(room.room_id);
  const clean = name.trim();

  useEffect(() => {
    if (photo) return () => URL.revokeObjectURL(photo.url);
  }, [photo]);
  useEffect(() => {
    if (crop) return () => URL.revokeObjectURL(crop.src);
  }, [crop]);

  return (
    <Modal
      title="Name and picture"
      closeLabel="Back"
      width={460}
      onClose={onClose}
      action={
        <button
          type="submit"
          form="group-look"
          className="button is-solid is-small"
          {...offWhile(!clean || (clean === room.name && !photo) || update.isPending)}
        >
          Save
        </button>
      }
    >
      <form
        id="group-look"
        className="group-look"
        onSubmit={(e) => {
          e.preventDefault();
          update.mutate(
            { name: clean, description: room.description ?? undefined, avatar: photo?.file },
            { onSuccess: onClose },
          );
        }}
      >
        <div>
          <Avatar username={clean || 'Group'} avatarUrl={photo?.url ?? room.avatar_url} size={72} className="is-square" />
          <button type="button" className="button is-small" onClick={() => file.current?.click()}>
            Choose a picture
          </button>
          <input
            ref={file}
            type="file"
            hidden
            accept="image/jpeg,image/png,image/webp"
            onChange={(e) => {
              const picked = e.target.files?.[0];
              e.target.value = '';
              if (picked) setCrop({ src: URL.createObjectURL(picked), name: picked.name });
            }}
          />
        </div>
        <label className="field">
          Group name
          <input data-autofocus value={name} maxLength={GROUP_NAME_MAX} onChange={(e) => setName(e.target.value)} />
        </label>
        {update.isError && (
          <p role="alert" className="error-text">
            {errorText(update.error, "Couldn't save the group. Try again.")}
          </p>
        )}
      </form>
      {crop && (
        <ImageCropModal
          imageSrc={crop.src}
          filename={crop.name}
          aspect={1}
          onComplete={(cropped, preview) => {
            setPhoto({ file: cropped, url: preview });
            setCrop(undefined);
          }}
          onClose={() => setCrop(undefined)}
        />
      )}
    </Modal>
  );
}

function People({ room, onAdd, onClose }: GroupSettingsProps & { onAdd: () => void }) {
  const myId = useAuthStore((s) => s.user?.id);
  const { data: members, isError, refetch } = useGroupMembers(room.room_id);
  const remove = useRemoveGroupMember(room.room_id);
  const add = useAddGroupMembers(room.room_id);

  // Someone who was removed stays in the window, so a wrong tap is easy to repair.
  const [removed, setRemoved] = useState<GroupMember[]>([]);
  const gone = removed.filter((r) => !members?.some((m) => m.user_id === r.user_id));
  const failed = remove.isError ? remove.error : add.error;

  const change = (person: GroupMember) => {
    remove.reset();
    add.reset();
    if (gone.includes(person)) add.mutate([person.user_id]);
    else remove.mutate(person.user_id, { onSuccess: () => setRemoved((all) => [...all, person]) });
  };

  return (
    <Modal
      title={peopleCount(room.member_count)}
      closeLabel="Back"
      width={460}
      onClose={onClose}
      action={
        <button type="button" className="button is-solid is-small" onClick={onAdd}>
          Add
        </button>
      }
    >
      {isError && !members ? (
        <p role="alert" className="error-text" style={{ padding: 20 }}>
          Couldn&apos;t load people.{' '}
          <button type="button" onClick={() => void refetch()}>
            Try again
          </button>
        </p>
      ) : !members ? (
        <PeopleLoading />
      ) : (
        <div className="people">
          {failed && (
            <p role="alert" className="error-text" style={{ margin: '12px 20px' }}>
              {errorText(failed, "Couldn't change the group. Try again.")}
            </p>
          )}
          {[...members, ...gone].map((m) => (
            <div key={m.user_id} className="person-row">
              <Avatar username={m.username} avatarUrl={m.avatar_url} size={36} />
              <div>
                <p>
                  <Link href={`/profile/${m.user_id}`} className="link truncate">
                    {m.username}
                  </Link>
                  <FacultyTag name={m.faculty_name} />
                </p>
                <p className="truncate">{m.user_id === myId ? 'You' : gone.includes(m) ? 'Removed' : m.name}</p>
              </div>
              {room.is_owner && m.user_id !== myId && (
                <button
                  type="button"
                  className="button is-small"
                  aria-label={gone.includes(m) ? `Add ${m.username} back` : `Remove ${m.username}`}
                  {...offWhile(remove.isPending || add.isPending)}
                  onClick={() => change(m)}
                >
                  {gone.includes(m) ? 'Add back' : 'Remove'}
                </button>
              )}
            </div>
          ))}
        </div>
      )}
    </Modal>
  );
}

function Add({ room, onClose }: GroupSettingsProps) {
  const { data: members = [] } = useGroupMembers(room.room_id);
  const [chosen, setChosen] = useState<Person[]>([]);
  const add = useAddGroupMembers(room.room_id);
  return (
    <Modal
      title="Add people"
      closeLabel="Back"
      width={460}
      onClose={onClose}
      footer={
        <div className="pick-foot">
          {add.isError && (
            <p role="alert" className="error-text">
              {errorText(add.error, "Couldn't add them. Try again.")}
            </p>
          )}
          <button
            type="button"
            className="button is-solid"
            {...offWhile(chosen.length === 0 || add.isPending)}
            onClick={() => add.mutate(chosen.map((p) => p.id), { onSuccess: onClose })}
          >
            {chosen.length ? `Add ${peopleCount(chosen.length)}` : 'Choose someone'}
          </button>
        </div>
      }
    >
      <PickPeople chosen={chosen} onChange={setChosen} leaveOut={members.map((m) => m.user_id)} />
    </Modal>
  );
}
