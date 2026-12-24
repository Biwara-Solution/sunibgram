export type EventType = 'official' | 'unofficial';

export type EventStatus = 'pending' | 'revision' | 'approved' | 'declined' | 'cancelled';

export interface EventCampus {
  id: number;
  name: string;
  region: string;
  is_all_regions: boolean;
}

export interface EventItem {
  id: string;
  title: string;
  description: string;
  location: string;
  type: EventType;
  status: EventStatus;
  /** As the clock shows it on campus: "2027-01-08 18:30:00". */
  start_time: string;
  end_time: string;
  banner_url?: string;
  audience: EventCampus[];
  organiser: { user_id: number; username: string };
  is_joined: boolean;
  /** Only the organiser gets it. */
  going_count?: number;
}

export interface EventDetail extends EventItem {
  docs: { name: string; url: string }[];
  /** What the admin wrote. Only the organiser gets it. */
  review_note?: string;
}

export interface EventFilters {
  when?: 'upcoming' | 'now' | 'past';
  show?: 'joined' | 'mine';
  /** Id of the campus. */
  campus?: string;
  q?: string;
}

export interface EventFields {
  title: string;
  description: string;
  location: string;
  type: EventType;
  /** The value of a date field: "2027-01-08T18:30". */
  start: string;
  end: string;
  campuses: number[];
  banner?: File;
  clearBanner: boolean;
  document?: File;
}
