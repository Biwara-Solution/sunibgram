import { Avatar } from '@/components/shared/Avatar';
import { FacultyTag } from '@/components/shared/FacultyTag';
import { Bookmark, ChevronRight, Heart, MessageCircle, Repeat2, Send } from '@/components/ui/icons';

// Pictures of the app, made with its own styles. Nothing in them can be pressed, so they are read as one picture.

interface SamplePostProps {
  name: string;
  faculty: string;
  community?: string;
  time: string;
  text: string;
}

function SamplePost({ name, faculty, community, time, text }: SamplePostProps) {
  return (
    <div className="post">
      <div className="post-row">
        <Avatar username={name} size={36} />
        <div>
          <div className="post-head">
            <span className="post-name">{name}</span>
            <FacultyTag name={faculty} />
            {community && (
              <span className="post-community">
                <ChevronRight size={13} />
                <span className="truncate">{community}</span>
              </span>
            )}
            <span className="post-time">{time}</span>
          </div>
          <p className="post-text">{text}</p>
          <div className="sample-actions">
            <Heart size={20} />
            <MessageCircle size={20} />
            <Repeat2 size={20} />
            <Send size={20} />
            <Bookmark size={20} />
          </div>
        </div>
      </div>
    </div>
  );
}

export function SampleFeed() {
  return (
    <figure>
      <div role="img" aria-label="Two sample posts, one of them in a community" className="sample">
        <SamplePost
          name="rani.s"
          faculty="School of Computer Science"
          time="1h"
          text="First week on campus. Where do people eat that is not the canteen?"
        />
        <SamplePost
          name="uxclub"
          faculty="School of Design"
          community="UX Study Club"
          time="5h"
          text="Portfolio review on Thursday. Bring one project, finished or not."
        />
      </div>
      <figcaption>Sample posts, shown to explain the design.</figcaption>
    </figure>
  );
}

export function SampleCommunities() {
  return (
    <div role="img" aria-label="Three sample communities, two public and one private" className="sample">
      {[
        ['UX Study Club', 'Arts, public'],
        ['Algorithm Night', 'Academic, public'],
        ['Final Project Showcase', 'Academic, private'],
      ].map(([name, text]) => (
        <div key={name} className="community-row">
          <Avatar username={name} size={44} className="is-square" />
          <div>
            <b>{name}</b>
            <p>{text}</p>
          </div>
        </div>
      ))}
    </div>
  );
}

export function SampleEvents() {
  return (
    <div role="img" aria-label="Two sample events">
      {[
        ['8', 'Portfolio review night', 'Kemanggisan, 18:30'],
        ['10', 'Futsal open trial', 'Alam Sutera, 09:00'],
      ].map(([day, title, text]) => (
        <div key={title} className="sample-event">
          <span className="event-day">
            {day}
            <span>Jan</span>
          </span>
          <span className="event-title">
            {title}
            <span>{text}</span>
          </span>
        </div>
      ))}
    </div>
  );
}

export function SampleChat() {
  return (
    <div role="img" aria-label="A sample message and its answer" className="sample-chat">
      <span className="bubble">Did you get flow networks from kevin?</span>
      <span className="is-mine">
        <span className="bubble">Yes. It is worse than I hoped.</span>
      </span>
    </div>
  );
}
