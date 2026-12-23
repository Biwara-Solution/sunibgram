'use client';

import { useRef, useState } from 'react';
import { useForm } from 'react-hook-form';
import { zodResolver } from '@hookform/resolvers/zod';
import { z } from 'zod';
import { Camera, X, Trash2, Lock } from '@/components/ui/icons';
import { useUpdateProfile } from '@/hooks/useUpdateProfile';
import { useFacultyLocations } from '@/hooks/useFacultyLocations';
import { Avatar } from '@/components/shared/Avatar';
import { ImageCropModal } from '@/components/profile/ImageCropModal';
import type { UserProfile } from '@/lib/services/profile';

const schema = z.object({
  name: z.string().min(1, 'Name is required').max(50, 'Max 50 characters'),
  username: z
    .string()
    .min(3, 'Min 3 characters')
    .max(30, 'Max 30 characters')
    .regex(/^[a-zA-Z0-9._]+$/, 'Only letters, numbers, dots, underscores'),
  bio: z.string().max(160, 'Max 160 characters').optional(),
  facultyLocationId: z.string().optional(),
  birthdayDate: z
    .string()
    .optional()
    .refine((val) => {
      if (!val) return true;
      const d = new Date(val);
      if (isNaN(d.getTime())) return false;
      const cutoff = new Date();
      cutoff.setFullYear(cutoff.getFullYear() - 17);
      return d <= cutoff;
    }, 'You must be at least 17 years old'),
});

type FormValues = z.infer<typeof schema>;
type PendingCrop = { src: string; filename: string; aspect: number; target: 'avatar' | 'banner' };

interface ProfileEditModalProps {
  profile: UserProfile;
  onClose: () => void;
}

export function ProfileEditModal({ profile, onClose }: ProfileEditModalProps) {
  const { mutate, isPending, error } = useUpdateProfile();
  const avatarInputRef = useRef<HTMLInputElement>(null);
  const bannerInputRef = useRef<HTMLInputElement>(null);

  const [avatarFile, setAvatarFile] = useState<File | null>(null);
  const [avatarPreview, setAvatarPreview] = useState<string | null>(profile.avatar ?? null);
  const [clearAvatar, setClearAvatar] = useState(false);
  const [bannerFile, setBannerFile] = useState<File | null>(null);
  const [bannerPreview, setBannerPreview] = useState<string | null>(profile.banner ?? null);
  const [clearBanner, setClearBanner] = useState(false);
  const [pendingCrop, setPendingCrop] = useState<PendingCrop | null>(null);
  // Holds the submitted form values while the once-a-week confirm dialog is open.
  const [pendingValues, setPendingValues] = useState<FormValues | null>(null);
  const facultyName = profile.faculty?.faculty_name ?? '—';
  const { data: facultyLocations = [], isLoading: locationsLoading } = useFacultyLocations(false);
  const currentLocationId = profile.faculty_location ? String(profile.faculty_location.id) : '';

  // Per-field change cooldown (7 days, enforced by the backend). When still
  // locked, disable the input so the user can't type a new value; the form
  // re-sends the unchanged value, which the backend treats as a no-op.
  const [now] = useState(() => Date.now());
  const nameLockedUntil = profile.name_change_available_at ? new Date(profile.name_change_available_at) : null;
  const usernameLockedUntil = profile.username_change_available_at ? new Date(profile.username_change_available_at) : null;
  const nameLocked = !!nameLockedUntil && nameLockedUntil.getTime() > now;
  const usernameLocked = !!usernameLockedUntil && usernameLockedUntil.getTime() > now;
  // Campus has a longer (6-month) cooldown, surfaced the same way.
  const facultyLocationLockedUntil = profile.faculty_location_change_available_at
    ? new Date(profile.faculty_location_change_available_at)
    : null;
  const facultyLocationLocked = !!facultyLocationLockedUntil && facultyLocationLockedUntil.getTime() > now;
  // Latest birthday allowed for a 17-year-old (caps the date picker). Derived
  // from the `now` state value so it stays deterministic during render.
  const maxBirthday = (() => {
    const d = new Date(now);
    d.setFullYear(d.getFullYear() - 17);
    return d.toISOString().split('T')[0];
  })();

  const { register, handleSubmit, formState: { errors } } = useForm<FormValues>({
    resolver: zodResolver(schema),
    defaultValues: {
      name: profile.name ?? '',
      username: profile.username ?? '',
      bio: profile.bio ?? '',
      facultyLocationId: currentLocationId,
      birthdayDate: profile.birthday_date ?? '',
    },
  });

  function pickFile(e: React.ChangeEvent<HTMLInputElement>, target: 'avatar' | 'banner') {
    const file = e.target.files?.[0];
    if (!file) return;
    setPendingCrop({ src: URL.createObjectURL(file), filename: file.name, aspect: target === 'avatar' ? 1 : 3, target });
    e.target.value = '';
  }

  function onCropComplete(file: File, preview: string) {
    if (pendingCrop?.target === 'avatar') {
      setAvatarFile(file);
      setAvatarPreview(preview);
      setClearAvatar(false);
    } else {
      setBannerFile(file);
      setBannerPreview(preview);
      setClearBanner(false);
    }
    setPendingCrop(null);
  }

  function removeAvatar() {
    setAvatarFile(null);
    setAvatarPreview(null);
    setClearAvatar(true);
  }

  function removeBanner(e: React.MouseEvent) {
    e.stopPropagation();
    setBannerFile(null);
    setBannerPreview(null);
    setClearBanner(true);
  }

  function doMutate(values: FormValues) {
    const locationChanged = (values.facultyLocationId ?? '') !== currentLocationId;
    mutate(
      {
        ...values,
        avatar: avatarFile,
        banner: bannerFile,
        clearAvatar,
        clearBanner,
        birthdayDate: values.birthdayDate || undefined,
        // Only send the campus when it actually changed, so an unrelated edit
        // never trips the 6-month cooldown.
        facultyLocationId: locationChanged ? values.facultyLocationId || undefined : undefined,
      },
      { onSuccess: () => onClose() }
    );
  }

  function onSubmit(values: FormValues) {
    // Warn before burning a rate-limited change — only when the value actually
    // changed. Locked fields are disabled and re-submit their original value, so
    // they never trigger this.
    const nameChanged = values.name !== (profile.name ?? '');
    const usernameChanged = values.username !== (profile.username ?? '');
    const locationChanged = (values.facultyLocationId ?? '') !== currentLocationId;
    if (nameChanged || usernameChanged || locationChanged) {
      setPendingValues(values);
      return;
    }
    doMutate(values);
  }

  // Confirm-dialog field labels paired with their cooldown cadence.
  const pendingChanges = pendingValues
    ? [
        pendingValues.name !== (profile.name ?? '') ? { label: 'display name', cadence: 'once a week' } : null,
        pendingValues.username !== (profile.username ?? '') ? { label: 'username', cadence: 'once a week' } : null,
        (pendingValues.facultyLocationId ?? '') !== currentLocationId ? { label: 'campus', cadence: 'once every 6 months' } : null,
      ].filter((x): x is { label: string; cadence: string } => x !== null)
    : [];
  const pendingChangedLabels = pendingChanges.map((c) => c.label);
  // Pick the strictest cadence to headline the warning sentence.
  const pendingCadence = pendingChanges.some((c) => c.cadence.includes('6 months'))
    ? 'once every 6 months'
    : 'once a week';

  return (
    <>
      <div
        style={{ position: 'fixed', inset: 0, zIndex: 50, display: 'flex', alignItems: 'center', justifyContent: 'center', background: 'rgba(0,0,0,0.6)', backdropFilter: 'blur(4px)' }}
        onClick={(e) => { if (e.target === e.currentTarget) onClose(); }}
      >
        <div style={{ background: 'var(--raise)', border: '1px solid var(--line)', borderRadius: 16, width: '100%', maxWidth: 480, maxHeight: '90vh', overflowY: 'auto' }}>
          {/* Header */}
          <div style={{ display: 'flex', alignItems: 'center', justifyContent: 'space-between', padding: '14px 20px', borderBottom: '1px solid var(--line)' }}>
            <span style={{ fontWeight: 700, fontSize: 17, color: 'var(--text)', letterSpacing: '-0.02em' }}>Edit profile</span>
            <button type="button" onClick={onClose} className="btn-ghost" style={{ border: 'none', cursor: 'pointer', color: 'var(--text)', padding: 4, borderRadius: '50%', display: 'flex' }}>
              <X size={20} />
            </button>
          </div>

          {/* Banner picker */}
          <div
            role="button"
            tabIndex={0}
            onClick={() => bannerInputRef.current?.click()}
            onKeyDown={(e) => e.key === 'Enter' && bannerInputRef.current?.click()}
            style={{ position: 'relative', height: 130, cursor: 'pointer', overflow: 'hidden', background: bannerPreview ? undefined : 'linear-gradient(135deg, oklch(28% 0.09 260), oklch(18% 0.05 290))' }}
          >
            {bannerPreview && <img src={bannerPreview} alt="" style={{ width: '100%', height: '100%', objectFit: 'cover', display: 'block' }} />}
            <div className="hover-brighten" style={{ position: 'absolute', inset: 0, display: 'flex', alignItems: 'center', justifyContent: 'center', background: 'rgba(0,0,0,0.35)' }}>
              <div style={{ display: 'flex', flexDirection: 'column', alignItems: 'center', gap: 6, color: '#fff' }}>
                <Camera size={22} />
                <span style={{ fontSize: 12, fontWeight: 500 }}>Change banner</span>
              </div>
            </div>
            {bannerPreview && (
              <button
                type="button"
                onClick={removeBanner}
                className="hover-dim"
                style={{ position: 'absolute', top: 8, right: 8, background: 'rgba(0,0,0,0.65)', border: 'none', borderRadius: '50%', width: 32, height: 32, cursor: 'pointer', display: 'flex', alignItems: 'center', justifyContent: 'center', color: '#fff' }}
                title="Remove banner"
              >
                <Trash2 size={15} />
              </button>
            )}
            <input ref={bannerInputRef} type="file" accept="image/*" onChange={(e) => pickFile(e, 'banner')} style={{ display: 'none' }} />
          </div>

          <form onSubmit={handleSubmit(onSubmit)} style={{ padding: '0 20px 20px' }}>
            {/* Avatar picker — overlaps banner */}
            <div style={{ display: 'flex', alignItems: 'flex-end', gap: 14, marginBottom: 20, marginTop: -28 }}>
              <div style={{ position: 'relative', flexShrink: 0 }}>
                <Avatar username={profile.name ?? profile.username} avatarUrl={avatarPreview} size="lg" style={{ border: '3px solid var(--raise)' }} />
                <button
                  type="button"
                  onClick={() => avatarInputRef.current?.click()}
                  className="hover-brighten"
                  style={{ position: 'absolute', inset: 0, borderRadius: '50%', background: 'rgba(0,0,0,0.4)', border: 'none', cursor: 'pointer', display: 'flex', alignItems: 'center', justifyContent: 'center', color: '#fff' }}
                >
                  <Camera size={18} />
                </button>
                <input ref={avatarInputRef} type="file" accept="image/*" onChange={(e) => pickFile(e, 'avatar')} style={{ display: 'none' }} />
              </div>
              <div style={{ paddingBottom: 4 }}>
                <div style={{ fontSize: 13, color: 'var(--ter)', fontWeight: 500 }}>Profile photo</div>
                <div style={{ display: 'flex', gap: 10, marginTop: 2 }}>
                  <button type="button" onClick={() => avatarInputRef.current?.click()} className="hover-underline" style={{ background: 'none', border: 'none', cursor: 'pointer', fontSize: 13, color: 'var(--link)', padding: 0, fontFamily: 'inherit' }}>
                    Change photo
                  </button>
                  {avatarPreview && (
                    <button type="button" onClick={removeAvatar} className="hover-underline" style={{ background: 'none', border: 'none', cursor: 'pointer', fontSize: 13, color: 'var(--danger)', padding: 0, fontFamily: 'inherit' }}>
                      Remove
                    </button>
                  )}
                </div>
              </div>
            </div>

            {/* Text fields */}
            {([
              { id: 'name', label: 'Display name', error: errors.name?.message, locked: nameLocked, lockedUntil: nameLockedUntil },
              { id: 'username', label: 'Username', error: errors.username?.message, locked: usernameLocked, lockedUntil: usernameLockedUntil },
            ] as const).map(({ id, label, error: fe, locked, lockedUntil }) => (
              <div key={id} style={{ marginBottom: 16 }}>
                <label htmlFor={id} style={{ display: 'block', fontSize: 13, color: 'var(--ter)', marginBottom: 6, fontWeight: 500 }}>{label}</label>
                <input id={id} type="text" disabled={locked} {...register(id)} style={{ width: '100%', background: 'var(--raise)', border: `1px solid ${fe ? 'var(--danger)' : 'var(--line)'}`, borderRadius: 8, padding: '10px 12px', color: 'var(--text)', fontSize: 15, fontFamily: 'inherit', outline: 'none', opacity: locked ? 0.55 : 1, cursor: locked ? 'not-allowed' : 'text' }} />
                {fe && <div style={{ fontSize: 12, color: 'var(--danger)', marginTop: 4 }}>{fe}</div>}
                {locked && lockedUntil && (
                  <div style={{ display: 'flex', alignItems: 'center', gap: 5, fontSize: 12, color: 'var(--ter)', marginTop: 6 }}>
                    <Lock size={12} />
                    <span>Can be changed again on {lockedUntil.toLocaleDateString()}.</span>
                  </div>
                )}
              </div>
            ))}

            <div style={{ marginBottom: 16 }}>
              <label htmlFor="bio" style={{ display: 'block', fontSize: 13, color: 'var(--ter)', marginBottom: 6, fontWeight: 500 }}>Bio</label>
              <textarea id="bio" rows={3} {...register('bio')} style={{ width: '100%', background: 'var(--raise)', border: `1px solid ${errors.bio ? 'var(--danger)' : 'var(--line)'}`, borderRadius: 8, padding: '10px 12px', color: 'var(--text)', fontSize: 15, fontFamily: 'inherit', outline: 'none', resize: 'vertical' }} />
              {errors.bio && <div style={{ fontSize: 12, color: 'var(--danger)', marginTop: 4 }}>{errors.bio.message}</div>}
            </div>

            <div style={{ marginBottom: 16 }}>
              <label htmlFor="birthdayDate" style={{ display: 'block', fontSize: 13, color: 'var(--ter)', marginBottom: 6, fontWeight: 500 }}>Birthday</label>
              <input
                id="birthdayDate"
                type="date"
                max={maxBirthday}
                {...register('birthdayDate')}
                style={{ width: '100%', background: 'var(--raise)', border: `1px solid var(--line)`, borderRadius: 8, padding: '10px 12px', color: 'var(--text)', fontSize: 15, fontFamily: 'inherit', outline: 'none' }}
              />
            </div>

            <div style={{ marginBottom: 20 }}>
              <label style={{ display: 'block', fontSize: 13, color: 'var(--ter)', marginBottom: 6, fontWeight: 500 }}>Faculty</label>
              <div
                style={{
                  width: '100%',
                  background: 'var(--raise)',
                  border: '1px solid var(--line)',
                  borderRadius: 8,
                  padding: '10px 12px',
                  color: 'var(--ter)',
                  fontSize: 15,
                  fontFamily: 'inherit',
                  display: 'flex',
                  alignItems: 'center',
                  justifyContent: 'space-between',
                  gap: 8,
                  cursor: 'not-allowed',
                }}
                title="Faculty cannot be changed"
              >
                <span style={{ color: profile.faculty?.faculty_name ? 'var(--text)' : 'var(--ter)' }}>{facultyName}</span>
                <Lock size={14} />
              </div>
              <p style={{ fontSize: 12, color: 'var(--ter)', marginTop: 6, lineHeight: 1.4 }}>
                Faculty cannot be changed after registration.
              </p>
            </div>

            {/* Campus — editable, 6-month cooldown */}
            <div style={{ marginBottom: 20 }}>
              <label htmlFor="facultyLocationId" style={{ display: 'block', fontSize: 13, color: 'var(--ter)', marginBottom: 6, fontWeight: 500 }}>Campus</label>
              <select
                id="facultyLocationId"
                disabled={facultyLocationLocked || locationsLoading}
                {...register('facultyLocationId')}
                style={{ width: '100%', background: 'var(--raise)', border: '1px solid var(--line)', borderRadius: 8, padding: '10px 12px', color: 'var(--text)', fontSize: 15, fontFamily: 'inherit', outline: 'none', opacity: facultyLocationLocked || locationsLoading ? 0.55 : 1, cursor: facultyLocationLocked ? 'not-allowed' : 'pointer' }}
              >
                {currentLocationId === '' && <option value="">Select your campus</option>}
                {facultyLocations.map((loc) => (
                  <option key={loc.id} value={String(loc.id)}>{loc.name}</option>
                ))}
              </select>
              {facultyLocationLocked && facultyLocationLockedUntil ? (
                <div style={{ display: 'flex', alignItems: 'center', gap: 5, fontSize: 12, color: 'var(--ter)', marginTop: 6 }}>
                  <Lock size={12} />
                  <span>Can be changed again on {facultyLocationLockedUntil.toLocaleDateString()}.</span>
                </div>
              ) : (
                <p style={{ fontSize: 12, color: 'var(--ter)', marginTop: 6, lineHeight: 1.4 }}>
                  Your home campus can only be changed once every 6 months.
                </p>
              )}
            </div>

            {error && <div style={{ fontSize: 13, color: 'var(--danger)', marginBottom: 12 }}>{(error as Error).message}</div>}

            <button type="submit" className="btn-solid" disabled={isPending} style={{ width: '100%', background: 'var(--text)', border: 'none', borderRadius: 8, padding: '11px 0', color: 'var(--bg)', fontWeight: 700, fontSize: 15, cursor: isPending ? 'not-allowed' : 'pointer', fontFamily: 'inherit', opacity: isPending ? 0.6 : 1 }}>
              {isPending ? 'Saving…' : 'Save'}
            </button>
          </form>
        </div>
      </div>

      {pendingCrop && (
        <ImageCropModal
          imageSrc={pendingCrop.src}
          filename={pendingCrop.filename}
          aspect={pendingCrop.aspect}
          onComplete={onCropComplete}
          onClose={() => setPendingCrop(null)}
        />
      )}

      {pendingValues && (
        <div
          style={{ position: 'fixed', inset: 0, zIndex: 60, display: 'flex', alignItems: 'center', justifyContent: 'center', background: 'rgba(0,0,0,0.6)', backdropFilter: 'blur(4px)', padding: 16 }}
          onClick={(e) => { if (e.target === e.currentTarget && !isPending) setPendingValues(null); }}
        >
          <div style={{ background: 'var(--raise)', border: '1px solid var(--line)', borderRadius: 16, width: '100%', maxWidth: 380, padding: 24 }}>
            <div style={{ display: 'flex', alignItems: 'center', gap: 8, marginBottom: 10 }}>
              <Lock size={18} color="var(--text)" />
              <span style={{ fontWeight: 700, fontSize: 17, color: 'var(--text)', letterSpacing: '-0.02em' }}>
                Change {pendingChangedLabels.join(' and ')}?
              </span>
            </div>
            <p style={{ fontSize: 14, color: 'var(--ter)', lineHeight: 1.5, marginBottom: 20 }}>
              You can only change your {pendingChangedLabels.join(' and ')} {pendingCadence}. Continue?
            </p>
            <div style={{ display: 'flex', gap: 10 }}>
              <button
                type="button"
                onClick={() => setPendingValues(null)}
                disabled={isPending}
                className="btn-ghost"
                style={{ flex: 1, background: 'transparent', border: '1px solid var(--line)', borderRadius: 8, padding: '10px 0', color: 'var(--text)', fontWeight: 600, fontSize: 14, cursor: isPending ? 'not-allowed' : 'pointer', fontFamily: 'inherit' }}
              >
                Cancel
              </button>
              <button
                type="button"
                onClick={() => { if (pendingValues) doMutate(pendingValues); setPendingValues(null); }}
                disabled={isPending}
                className="btn-solid"
                style={{ flex: 1, background: 'var(--text)', border: 'none', borderRadius: 8, padding: '10px 0', color: 'var(--bg)', fontWeight: 700, fontSize: 14, cursor: isPending ? 'not-allowed' : 'pointer', fontFamily: 'inherit', opacity: isPending ? 0.6 : 1 }}
              >
                {isPending ? 'Saving…' : 'Continue'}
              </button>
            </div>
          </div>
        </div>
      )}
    </>
  );
}
