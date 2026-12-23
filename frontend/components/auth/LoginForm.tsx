import { Eye, EyeOff } from '@/components/ui/icons';
import type { FormEventHandler, ReactNode } from 'react';
import type { FieldErrors, UseFormRegister } from 'react-hook-form';

import { ErrorAlert } from '@/components/ui/ErrorAlert';
import type { LoginInput } from '@/components/auth/schemas';

interface LoginFormProps {
  register: UseFormRegister<LoginInput>;
  errors: FieldErrors<LoginInput>;
  serverError: string;
  isSubmitting: boolean;
  showPassword: boolean;
  onSubmit: FormEventHandler<HTMLFormElement>;
  onTogglePassword: () => void;
  onForgotPassword: () => void;
}

function FormField({
  label,
  error,
  children,
}: {
  label: string;
  error?: string;
  children: ReactNode;
}) {
  return (
    <div>
      <label style={{ display: 'block', fontSize: 13, fontWeight: 500, color: 'var(--sec)', marginBottom: 6 }}>
        {label}
      </label>
      {children}
      {error && <p style={{ fontSize: 12, color: 'var(--danger)', marginTop: 5 }}>{error}</p>}
    </div>
  );
}

export function LoginForm({
  register,
  errors,
  serverError,
  isSubmitting,
  showPassword,
  onSubmit,
  onTogglePassword,
  onForgotPassword,
}: LoginFormProps) {
  return (
    <>
      <ErrorAlert message={serverError} />
      <form onSubmit={onSubmit} style={{ display: 'flex', flexDirection: 'column', gap: 16 }}>
        <FormField label="Email" error={errors.email?.message}>
          <input
            {...register('email')}
            type="email"
            placeholder="you@binus.ac.id"
            autoComplete="email"
            style={{ width: '100%', padding: '10px 14px', background: 'var(--raise)', border: `1.5px solid ${errors.email ? 'var(--danger)' : 'var(--line)'}`, borderRadius: 8, fontSize: 14, color: 'var(--text)', outline: 'none', fontFamily: 'inherit', transition: 'border-color 0.15s ease' }}
            onFocus={(event) => {
              if (!errors.email) event.target.style.borderColor = 'var(--link)';
            }}
            onBlur={(event) => {
              if (!errors.email) event.target.style.borderColor = 'var(--line)';
            }}
          />
        </FormField>

        <FormField label="Password" error={errors.password?.message}>
          <div style={{ position: 'relative' }}>
            <input
              {...register('password')}
              type={showPassword ? 'text' : 'password'}
              placeholder="••••••••••"
              autoComplete="current-password"
              style={{ width: '100%', padding: '10px 42px 10px 14px', background: 'var(--raise)', border: `1.5px solid ${errors.password ? 'var(--danger)' : 'var(--line)'}`, borderRadius: 8, fontSize: 14, color: 'var(--text)', outline: 'none', fontFamily: 'inherit', transition: 'border-color 0.15s ease' }}
              onFocus={(event) => {
                if (!errors.password) event.target.style.borderColor = 'var(--link)';
              }}
              onBlur={(event) => {
                if (!errors.password) event.target.style.borderColor = 'var(--line)';
              }}
            />
            <button type="button" onClick={onTogglePassword} className="hover-dim" style={{ position: 'absolute', right: 12, top: '50%', transform: 'translateY(-50%)', background: 'none', border: 'none', cursor: 'pointer', color: 'var(--ter)', display: 'flex', alignItems: 'center', padding: 0 }}>
              {showPassword ? <EyeOff size={16} /> : <Eye size={16} />}
            </button>
          </div>
        </FormField>

        <div style={{ display: 'flex', justifyContent: 'flex-end', marginTop: -6 }}>
          <button
            type="button"
            onClick={onForgotPassword}
            className="hover-underline"
            style={{
              background: 'none',
              border: 'none',
              cursor: 'pointer',
              color: 'var(--link)',
              fontSize: 13,
              fontWeight: 500,
              fontFamily: 'inherit',
              padding: 0,
            }}
          >
            Forgot password?
          </button>
        </div>

        <button type="submit" className="btn-solid" disabled={isSubmitting} style={{ width: '100%', padding: '11px 0', background: isSubmitting ? 'var(--hover)' : 'var(--fill)', border: 'none', borderRadius: 8, color: '#fff', fontWeight: 600, fontSize: 15, cursor: isSubmitting ? 'not-allowed' : 'pointer', letterSpacing: '-0.01em', fontFamily: 'inherit', transition: 'background 0.15s ease, filter 0.12s ease', marginTop: 4, display: 'flex', alignItems: 'center', justifyContent: 'center', gap: 8 }}>
          {isSubmitting ? (
            <>
              <span style={{ width: 14, height: 14, borderRadius: '50%', border: '2px solid rgba(255,255,255,0.3)', borderTopColor: '#fff', animation: 'spin 0.7s linear infinite', display: 'inline-block' }} />
              Verifying…
            </>
          ) : (
            'Login'
          )}
        </button>
      </form>
    </>
  );
}
