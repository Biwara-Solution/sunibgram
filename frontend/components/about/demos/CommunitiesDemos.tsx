'use client';

import { useEffect, useState, type ReactNode } from 'react';
import { AnimatePresence, motion } from 'framer-motion';
import { Lock, Globe, Shield, UserCheck, Search, MessageCircle, Repeat2, Heart, Bookmark, Send, MoreHorizontal, GraduationCap, Palette, type AppIconType } from '@/components/ui/icons';
import { Code2, Brain, Trophy, Footprints } from 'lucide-react';

/* ------------------------------------------------------------------ */
/*  Shared primitives — mirror the real CommunityListCard / Member row */
/* ------------------------------------------------------------------ */

function DemoShell({ title, children }: { title: string; children: ReactNode }) {
  return (
    <div className="sg-demo-shell">
      <div className="sg-demo-shell-header">
        <span>{title}</span>
        <span style={{ fontSize: 12, color: 'var(--ter)', fontWeight: 500 }}>
          Sunibgram preview
        </span>
      </div>
      <div className="sg-demo-shell-body">{children}</div>
    </div>
  );
}

function CommunityThumb({
  tint = 'var(--raise)',
  icon: Icon,
}: {
  tint?: string;
  icon?: AppIconType;
}) {
  return (
    <div
      style={{
        width: 56,
        height: 56,
        borderRadius: 8,
        background: tint,
        border: '1px solid var(--line)',
        flexShrink: 0,
        display: 'flex',
        alignItems: 'center',
        justifyContent: 'center',
        color: 'var(--text)',
      }}
    >
      {Icon && <Icon size={24} strokeWidth={1.8} />}
    </div>
  );
}

function SgAvatar({ size = 40 }: { size?: number }) {
  return (
    <div style={{ width: size, height: size, borderRadius: '50%', overflow: 'hidden', flexShrink: 0 }}>
      <svg viewBox="0 0 100 100" width={size} height={size}>
        <circle cx="50" cy="50" r="50" fill="var(--hover)" />
        <circle cx="50" cy="38" r="18" fill="var(--ter)" />
        <ellipse cx="50" cy="95" rx="32" ry="26" fill="var(--ter)" />
      </svg>
    </div>
  );
}

function CommunityRow({
  name,
  members,
  isPrivate = false,
  trailing,
  tint,
  icon,
}: {
  name: string;
  members: number;
  isPrivate?: boolean;
  trailing?: ReactNode;
  tint?: string;
  icon?: AppIconType;
}) {
  return (
    <div
      style={{
        display: 'flex',
        alignItems: 'center',
        gap: 12,
        width: '100%',
        padding: '14px 20px',
        borderBottom: '1px solid var(--line)',
        background: 'var(--raise)',
      }}
    >
      <CommunityThumb tint={tint} icon={icon} />
      <div style={{ flex: 1, minWidth: 0 }}>
        <div style={{ display: 'flex', alignItems: 'center', gap: 6 }}>
          <span style={{ fontSize: 15, fontWeight: 700, color: 'var(--text)', letterSpacing: '-0.005em' }}>
            {name}
          </span>
          {isPrivate && <Lock size={12} color="var(--ter)" />}
        </div>
        <div style={{ fontSize: 13, color: 'var(--ter)', marginTop: 2 }}>
          {members.toLocaleString()} members
        </div>
      </div>
      {trailing}
    </div>
  );
}

/* ------------------------------------------------------------------ */
/*  1 — Public & private rooms                                         */
/* ------------------------------------------------------------------ */

export function CommunitiesDemoVisibility() {
  const [joinedPublic, setJoinedPublic] = useState(false);
  const [requestedPrivate, setRequestedPrivate] = useState(false);

  useEffect(() => {
    let mounted = true;
    const timeouts: ReturnType<typeof setTimeout>[] = [];
    function cycle() {
      if (!mounted) return;
      setJoinedPublic(false);
      setRequestedPrivate(false);
      timeouts.push(setTimeout(() => setJoinedPublic(true), 1100));
      timeouts.push(setTimeout(() => setRequestedPrivate(true), 2400));
      timeouts.push(setTimeout(cycle, 4800));
    }
    cycle();
    return () => { mounted = false; timeouts.forEach(clearTimeout); };
  }, []);

  return (
    <DemoShell title="Discover communities">
      <CommunityRow
        name="BNPC Coders"
        members={2412}
        tint="color-mix(in oklab, var(--link) 18%, var(--raise))"
        icon={Code2}
        trailing={
          <motion.button
            animate={{
              background: joinedPublic ? 'var(--hover)' : 'var(--fill)',
              color: joinedPublic ? 'var(--link)' : '#fff',
              borderColor: 'rgba(0,0,0,0)',
            }}
            style={{
              padding: '7px 16px',
              borderRadius: 8,
              border: '1px solid',
              fontSize: 13,
              fontWeight: 700,
              cursor: 'default',
              minWidth: 84,
            }}
          >
            {joinedPublic ? (
              <span style={{ display: 'inline-flex', alignItems: 'center', gap: 6 }}>
                <Globe size={12} /> Joined
              </span>
            ) : (
              <span style={{ display: 'inline-flex', alignItems: 'center', gap: 6 }}>
                <Globe size={12} /> Join
              </span>
            )}
          </motion.button>
        }
      />
      <CommunityRow
        name="Tugas Akhir Survival"
        members={84}
        isPrivate
        tint="color-mix(in oklab, var(--danger) 15%, var(--raise))"
        icon={GraduationCap}
        trailing={
          <motion.button
            animate={{
              background: requestedPrivate ? 'var(--raise)' : 'var(--raise)',
              color: requestedPrivate ? 'var(--ter)' : 'var(--text)',
            }}
            style={{
              padding: '7px 14px',
              borderRadius: 8,
              border: '1px solid var(--line)',
              fontSize: 13,
              fontWeight: 700,
              cursor: 'default',
              minWidth: 84,
            }}
          >
            {requestedPrivate ? 'Requested' : 'Request'}
          </motion.button>
        }
      />
    </DemoShell>
  );
}

/* ------------------------------------------------------------------ */
/*  2 — Moderation: role change                                        */
/* ------------------------------------------------------------------ */

type Role = 'MEMBER' | 'ADMIN';
const ROLE_COLOR: Record<Role, string> = {
  MEMBER: 'var(--ter)',
  ADMIN: 'var(--link)',
};

const MEMBERS: { username: string; role: Role }[] = [
  { username: 'rina',  role: 'ADMIN' },
  { username: 'kevin', role: 'MEMBER' },
  { username: 'maya',  role: 'MEMBER' },
];

export function CommunitiesDemoModeration() {
  const [promoted, setPromoted] = useState(false);

  useEffect(() => {
    let mounted = true;
    const timeouts: ReturnType<typeof setTimeout>[] = [];
    function cycle() {
      if (!mounted) return;
      setPromoted(false);
      timeouts.push(setTimeout(() => setPromoted(true), 1600));
      timeouts.push(setTimeout(cycle, 4400));
    }
    cycle();
    return () => { mounted = false; timeouts.forEach(clearTimeout); };
  }, []);

  return (
    <DemoShell title="BNPC Coders · Members">
      {MEMBERS.map((m, i) => {
        const role: Role = i === 2 && promoted ? 'ADMIN' : m.role;
        return (
          <div
            key={m.username}
            style={{
              display: 'flex',
              alignItems: 'center',
              gap: 12,
              padding: '12px 20px',
              borderBottom: '1px solid var(--line)',
              background: 'var(--raise)',
            }}
          >
            <SgAvatar size={40} />
            <div style={{ flex: 1, minWidth: 0 }}>
              <div style={{ fontSize: 14, fontWeight: 600, color: 'var(--text)' }}>@{m.username}</div>
              <motion.div
                key={role}
                initial={{ opacity: 0, y: -4 }}
                animate={{ opacity: 1, y: 0 }}
                style={{
                  fontSize: 12,
                  fontWeight: 600,
                  color: ROLE_COLOR[role],
                  marginTop: 2,
                  display: 'inline-flex',
                  alignItems: 'center',
                  gap: 4,
                }}
              >
                {role === 'ADMIN' ? <Shield size={11} /> : <UserCheck size={11} />}
                {role}
              </motion.div>
            </div>
            <button
              style={{
                width: 28,
                height: 28,
                borderRadius: '50%',
                border: '1px solid var(--line)',
                background: 'transparent',
                color: 'var(--ter)',
                fontSize: 16,
                lineHeight: 1,
                cursor: 'default',
              }}
            >
              ⋯
            </button>
          </div>
        );
      })}
    </DemoShell>
  );
}

/* ------------------------------------------------------------------ */
/*  3 — Category discovery                                             */
/* ------------------------------------------------------------------ */

const CATS = ['All', 'Academic', 'Sports', 'Tech', 'Arts'];
type CatItem = { name: string; cat: string; members: number; tint: string; icon: AppIconType };
const COMMUNITIES: CatItem[] = [
  { name: 'BNPC Coders',           cat: 'Tech',     members: 2412, tint: 'color-mix(in oklab, var(--link) 18%, var(--raise))', icon: Code2 },
  { name: 'ML Study Group',        cat: 'Tech',     members: 894,  tint: 'color-mix(in oklab, var(--link) 14%, var(--raise))', icon: Brain },
  { name: 'Alam Sutera Futsal',    cat: 'Sports',   members: 612,  tint: 'color-mix(in oklab, var(--ok) 18%, var(--raise))',  icon: Trophy },
  { name: 'Anggrek Run Club',      cat: 'Sports',   members: 478,  tint: 'color-mix(in oklab, var(--ok) 14%, var(--raise))',  icon: Footprints },
  { name: 'Design Critique',       cat: 'Arts',     members: 314,  tint: 'color-mix(in oklab, var(--danger) 18%, var(--raise))',  icon: Palette },
  { name: 'Tugas Akhir Survival',  cat: 'Academic', members: 1207, tint: 'color-mix(in oklab, var(--warn) 18%, var(--raise))',  icon: GraduationCap },
];

export function CommunitiesDemoDiscovery() {
  const [idx, setIdx] = useState(0);

  useEffect(() => {
    const id = setInterval(() => setIdx((i) => (i + 1) % CATS.length), 2400);
    return () => clearInterval(id);
  }, []);

  const active = CATS[idx];
  const visible = active === 'All' ? COMMUNITIES.slice(0, 3) : COMMUNITIES.filter((c) => c.cat === active);

  return (
    <DemoShell title="Discover">
      <div
        style={{
          display: 'flex',
          alignItems: 'center',
          gap: 10,
          padding: '12px 20px',
          borderBottom: '1px solid var(--line)',
          background: 'var(--raise)',
        }}
      >
        <Search size={16} color="var(--ter)" />
        <span style={{ fontSize: 14, color: 'var(--ter)' }}>Search communities…</span>
      </div>
      <div
        style={{
          display: 'flex',
          gap: 8,
          padding: '12px 20px',
          borderBottom: '1px solid var(--line)',
          background: 'var(--raise)',
          overflowX: 'auto',
        }}
      >
        {CATS.map((c) => (
          <motion.span
            key={c}
            animate={{
              background: c === active ? 'var(--text)' : 'var(--raise)',
              color: c === active ? 'var(--bg)' : 'var(--text)',
            }}
            style={{
              padding: '6px 14px',
              borderRadius: 8,
              fontSize: 13,
              fontWeight: 600,
              whiteSpace: 'nowrap',
            }}
          >
            {c}
          </motion.span>
        ))}
      </div>
      <motion.div layout>
        <AnimatePresence mode="popLayout">
          {visible.map((c) => (
            <motion.div
              layout
              key={c.name}
              initial={{ opacity: 0, x: 16 }}
              animate={{ opacity: 1, x: 0 }}
              exit={{ opacity: 0, x: -16 }}
              transition={{ duration: 0.3 }}
            >
              <CommunityRow name={c.name} members={c.members} tint={c.tint} icon={c.icon} />
            </motion.div>
          ))}
        </AnimatePresence>
      </motion.div>
    </DemoShell>
  );
}

/* ------------------------------------------------------------------ */
/*  4 — Member-only threads                                            */
/* ------------------------------------------------------------------ */

export function CommunitiesDemoMemberThreads() {
  const [joined, setJoined] = useState(false);

  useEffect(() => {
    const id = setInterval(() => setJoined((j) => !j), 3000);
    return () => clearInterval(id);
  }, []);

  return (
    <DemoShell title="Tugas Akhir Survival">
      <CommunityRow
        name="Tugas Akhir Survival"
        members={84}
        isPrivate
        tint="color-mix(in oklab, var(--warn) 18%, var(--raise))"
        icon={GraduationCap}
        trailing={
          <motion.button
            animate={{
              background: joined ? 'var(--hover)' : 'var(--raise)',
              color: joined ? 'var(--link)' : 'var(--text)',
            }}
            style={{
              padding: '7px 14px',
              borderRadius: 8,
              border: '1px solid var(--line)',
              fontSize: 13,
              fontWeight: 700,
              cursor: 'default',
              minWidth: 84,
            }}
          >
            {joined ? 'Member' : 'Request'}
          </motion.button>
        }
      />

      <div style={{ position: 'relative' }}>
        <div
          style={{
            background: 'var(--raise)',
            padding: '14px 20px',
            display: 'flex',
            gap: 12,
            borderBottom: '1px solid var(--line)',
          }}
        >
          <SgAvatar size={40} />
          <div style={{ flex: 1, minWidth: 0 }}>
            <div style={{ display: 'flex', alignItems: 'center', gap: 4, flexWrap: 'wrap' }}>
              <span style={{ fontWeight: 700, fontSize: 14, color: 'var(--text)', letterSpacing: '-0.01em' }}>
                Kevin
              </span>
              <span style={{ fontSize: 13, color: 'var(--ter)' }}>@kevin</span>
              <span style={{ fontSize: 13, color: 'var(--ter)' }}>·</span>
              <span style={{ fontSize: 13, color: 'var(--ter)' }}>2h</span>
              <span style={{ marginLeft: 'auto' }}>
                <MoreHorizontal size={16} color="var(--ter)" />
              </span>
            </div>
            <motion.div
              animate={{ filter: joined ? 'blur(0px)' : 'blur(6px)' }}
              transition={{ duration: 0.4 }}
              style={{
                marginTop: 6,
                fontSize: 14,
                lineHeight: 1.45,
                color: 'var(--text)',
                userSelect: joined ? 'auto' : 'none',
              }}
            >
              ada yg udh sidang minggu ini? share tipsnya plis 🙏 gw masih revisi bab 3 nih
            </motion.div>
            <div
              style={{
                display: 'flex',
                justifyContent: 'space-between',
                marginTop: 10,
                color: 'var(--ter)',
                maxWidth: 360,
              }}
            >
              <span style={{ display: 'inline-flex', alignItems: 'center', gap: 6 }}>
                <MessageCircle size={18} />
                <span style={{ fontSize: 13, fontVariantNumeric: 'tabular-nums' }}>7</span>
              </span>
              <span style={{ display: 'inline-flex', alignItems: 'center', gap: 6 }}>
                <Repeat2 size={18} />
                <span style={{ fontSize: 13, fontVariantNumeric: 'tabular-nums' }}>2</span>
              </span>
              <span style={{ display: 'inline-flex', alignItems: 'center', gap: 6 }}>
                <Heart size={18} />
                <span style={{ fontSize: 13, fontVariantNumeric: 'tabular-nums' }}>24</span>
              </span>
              <span style={{ display: 'inline-flex', alignItems: 'center', gap: 6 }}>
                <Bookmark size={18} />
              </span>
              <span style={{ display: 'inline-flex', alignItems: 'center', gap: 6 }}>
                <Send size={18} />
              </span>
            </div>
          </div>
        </div>

        <AnimatePresence>
          {!joined && (
            <motion.div
              initial={{ opacity: 0 }}
              animate={{ opacity: 1 }}
              exit={{ opacity: 0 }}
              style={{
                position: 'absolute',
                inset: 0,
                display: 'flex',
                flexDirection: 'column',
                alignItems: 'center',
                justifyContent: 'center',
                gap: 8,
                background: 'color-mix(in oklab, var(--raise) 80%, transparent)',
              }}
            >
              <Lock size={22} color="var(--ter)" />
              <span style={{ fontSize: 13, color: 'var(--ter)', fontWeight: 500 }}>
                Join to read this thread
              </span>
            </motion.div>
          )}
        </AnimatePresence>
      </div>
    </DemoShell>
  );
}
