import type { Community, CommunityPerson } from '#lib/features/communities/community.ts';
import type { EventItem } from '#lib/features/events/event.ts';
import { makePost } from './answersPosts.ts';
import { ME, NADIA, PEOPLE, say, YOGA } from './samplePeople.ts';
import { campuses } from './samplePlaces.ts';
import { change, nextId, now, page, type Answer } from './sampleState.ts';

/** The community that the reader runs. */
const RUN_BY_ME = 22;

const community = (id: number): Community => {
  const c = now.communities.find((one) => one.community_id === id)!;
  return {
    community_id: id,
    name: c.community_name,
    description: c.description,
    rules: [
      { id: 1, text: say('Be on time or say so', 'Datang tepat waktu atau kabari') },
      { id: 2, text: say('No selling', 'Dilarang jualan') },
    ],
    category_id: c.category,
    category_name: c.category,
    visibility: c.is_private ? 'PRIVATE' : 'PUBLIC',
    banner_url: '',
    member_count: 60 + id,
    role: id === RUN_BY_ME ? 'ADMIN' : c.is_join ? 'MEMBER' : '',
    is_requested: c.is_requested,
    is_banned: false,
  };
};

const isAdmin = (id: number, person: number) => person === (id === RUN_BY_ME ? ME : YOGA).id || person === NADIA.id;
const members = (id: number) =>
  PEOPLE.map(
    (p): CommunityPerson => ({
      user_id: p.id,
      username: p.username,
      name: p.name,
      avatar_url: '',
      faculty: p.faculty!.faculty_name,
      role: isAdmin(id, p.id) ? 'ADMIN' : 'MEMBER',
      is_following: true,
      can_manage: id === RUN_BY_ME && p !== ME,
    }),
  );

/** "2027-01-08T18:30" is what a date field says. */
const time = (field: FormDataEntryValue | null) => `${String(field).replace('T', ' ')}:00`;
function makeEvent(form: FormData): EventItem {
  const text = (name: string) => String(form.get(name) ?? '');
  const chosen = form.getAll('faculty_location_ids').map(Number);
  const type = form.get('type') === 'official' ? 'official' : 'unofficial';
  const made: EventItem = {
    id: `e${nextId()}`,
    title: text('title'),
    description: text('description'),
    location: text('location'),
    type,
    status: type === 'official' ? 'pending' : 'approved',
    start_time: time(form.get('start_time')),
    end_time: time(form.get('end_time')),
    audience: campuses.filter((campus) => chosen.includes(campus.id)),
    organiser: { user_id: ME.id, username: ME.username },
    is_joined: false,
    going_count: 0,
  };
  now.events.unshift(made);
  const file = form.get('document');
  if (file instanceof File) documents.set(made.id, file.name);
  return made;
}
const documents = new Map([['e2', 'proposal.pdf']]);

export const PLACE_ANSWERS: Answer[] = [
  [
    'GET',
    /^explore\/communities$/,
    ({ query }) =>
      page(
        now.communities.filter(
          (c) =>
            c.is_join === (query.get('membership') === 'joined') &&
            (!query.get('category') || c.category === query.get('category')),
        ),
      ),
  ],
  ['GET', /^communities\/(\d+)$/, ({ id }) => community(id)],
  [
    'GET',
    /^communities\/(\d+)\/threads$/,
    ({ id }) =>
      page(
        [...now.posts, ...now.inside]
          .filter((one) => one.community?.id === id)
          .sort(
            (a, b) =>
              Number(!!b.pinned_by_admin) - Number(!!a.pinned_by_admin) ||
              String(b.created_at).localeCompare(String(a.created_at)),
          ),
      ),
  ],
  ['POST', /^communities\/(\d+)\/threads$/, ({ id, form }) => makePost(form!, id)],
  [
    'POST',
    /^communities\/(\d+)\/threads\/(\d+)\/pin$/,
    ({ other }) => change(other, (one) => (one.pinned_by_admin = true)),
  ],
  [
    'GET',
    /^communities\/(\d+)\/members$/,
    ({ id, query }) => page(members(id).filter((p) => !query.get('role') || p.role === query.get('role'))),
  ],
  ['GET', /^communities\/(\d+)\/requests$/, () => page(now.requests)],
  [
    'POST',
    /^communities\/(\d+)\/requests\/(\d+)\/\w+$/,
    ({ other }) => void (now.requests = now.requests.filter((one) => one.user_id !== other)),
  ],
  [
    'POST',
    /^communities\/(\d+)\/join$/,
    ({ id }) => {
      now.communities = now.communities.map((c) => (c.community_id === id ? { ...c, is_join: true } : c));
    },
  ],
  [
    'POST',
    /^communities\/(\d+)\/requests$/,
    ({ id }) => {
      now.communities = now.communities.map((c) => (c.community_id === id ? { ...c, is_requested: true } : c));
    },
  ],
  [
    'GET',
    /^categories$/,
    () =>
      page(
        [
          'Academic',
          'Arts',
          'Career',
          'Gaming',
          'Social',
          'Sports',
          'Student Life',
          'Technology',
          'Volunteering',
        ].map((name) => ({ id: name, name })),
      ),
  ],
  [
    'GET',
    /^events$/,
    ({ query }) =>
      page(
        now.events
          .filter((e) => query.get('show') !== 'joined' || e.is_joined)
          .slice(0, Number(query.get('limit')) || 20),
      ),
  ],
  ['POST', /^events$/, ({ form }) => makeEvent(form!)],
  [
    'GET',
    /^events\/(\w+)$/,
    ({ key }) => ({
      ...now.events.find((e) => e.id === key)!,
      docs: documents.has(key) ? [{ name: documents.get(key)!, url: '#' }] : [],
    }),
  ],
  ['GET', /^events\/(\w+)\/threads$/, ({ key }) => page([...now.inside, ...now.posts].filter((p) => p.event_id === key))],
  [
    'POST',
    /^events\/(\w+)\/join$/,
    ({ key }) => {
      now.events = now.events.map((e) => (e.id === key ? { ...e, is_joined: true } : e));
    },
  ],
  [
    'GET',
    /^faculty-locations$/,
    ({ query }) => page(campuses.filter((campus) => query.has('include_all') || !campus.is_all_regions)),
  ],
];
