'use client';

import { zodResolver } from '@hookform/resolvers/zod';
import { useMutation, useQueryClient } from '@tanstack/react-query';
import Link from 'next/link';
import { useRouter, useSearchParams } from 'next/navigation';
import { useEffect, useRef, useState } from 'react';
import { FormProvider, useForm, useWatch, type FieldPath } from 'react-hook-form';
import { z } from 'zod';
import { useUsernameFree } from '@/components/profile/NameFields';
import { PhotoField, type PickedPhoto } from '@/components/profile/PhotoField';
import { bioRule, birthdayRule, nameRule, usernameRule } from '@/components/profile/rules';
import { FieldHint, FieldProblem, hintProps, problemProps } from '@/components/shared/FieldProblem';
import { useFacultyLocations } from '@/hooks/useFacultyLocations';
import { useFaculties } from '@/hooks/useSearch';
import { ApiError } from '@/lib/api';
import { startSession } from '@/lib/auth/session';
import { register as createAccount, sendVerification, verifyVerification } from '@/lib/services/auth';
import { AuthPage } from './AuthPage';
import { CodeField } from './CodeField';
import { codeRule, emailRule, NewPasswordFields, NOT_SAME, OLD_CODE, passwordShape, samePasswords } from './fields';
import { codeErrorText } from './NewPasswordForm';
import { offWhile } from '@/lib/offWhile';

const EMAIL_TAKEN = 'This email already has an account.';
const NAME_TAKEN = 'Someone already has this username.';

const fields = z
  .object({
    name: nameRule,
    username: usernameRule,
    email: emailRule,
    ...passwordShape,
    terms: z.boolean().refine((ok) => ok, 'Accept the terms to create an account.'),
    facultyId: z.string().min(1, 'Choose your faculty.'),
    facultyLocationId: z.string().min(1, 'Choose your campus.'),
    gender: z.string(),
    birthdayDate: birthdayRule,
    bio: bioRule,
    code: codeRule,
  })
  .refine(samePasswords, NOT_SAME);

type Values = z.infer<typeof fields>;

const NOTHING: Values = {
  name: '',
  username: '',
  email: '',
  password: '',
  again: '',
  terms: false,
  facultyId: '',
  facultyLocationId: '',
  gender: 'prefer_not_to_say',
  birthdayDate: '',
  bio: '',
  code: '',
};

const FIRST: FieldPath<Values>[] = ['name', 'username', 'email', 'password', 'again', 'terms'];
const SECOND: FieldPath<Values>[] = ['facultyId', 'facultyLocationId', 'gender', 'birthdayDate', 'bio'];

// What was typed survives a reload of this tab. Never the password.
const DRAFT = 'signup-draft';

function readDraft(): Partial<Values> {
  try {
    return JSON.parse(sessionStorage.getItem(DRAFT) ?? '{}') as Partial<Values>;
  } catch {
    return {};
  }
}

function keepDraft(values: Partial<Values>) {
  try {
    sessionStorage.setItem(DRAFT, JSON.stringify({ ...values, password: undefined, again: undefined, code: undefined }));
  } catch {
    // Storage is full or turned off. The form works without it.
  }
}

export function Signup() {
  const router = useRouter();
  const queryClient = useQueryClient();
  const asked = Number(useSearchParams().get('step')) || 1;
  // A reload loses the password, so it starts at the first step again.
  const [reached, setReached] = useState(1);
  const step = Math.min(Math.max(Math.trunc(asked), 1), reached);
  const [photo, setPhoto] = useState<PickedPhoto>();
  /** The server takes a code once, so remember for which email it was sent and accepted. */
  const [code, setCode] = useState<{ email: string; accepted: boolean }>();

  const wanted = useRef<'email' | 'username' | 'code'>(undefined);

  const form = useForm<Values>({ resolver: zodResolver(fields), mode: 'onTouched', defaultValues: NOTHING });
  const {
    register,
    control,
    trigger,
    reset,
    resetField,
    setError,
    setFocus,
    setValue,
    getValues,
    formState: { errors, isDirty },
  } = form;
  const values = useWatch({ control });
  const email = (values.email ?? '').trim().toLowerCase();
  const username = useUsernameFree(values.username ?? '', '');
  const isFree = usernameRule.safeParse(values.username).success ? username.data : undefined;
  const isChecking = username.isFetching;
  const faculties = useFaculties();
  const campuses = useFacultyLocations();

  useEffect(() => reset({ ...NOTHING, ...readDraft() }), [reset]);
  useEffect(() => {
    if (isDirty) keepDraft(values);
  }, [isDirty, values]);
  useEffect(() => {
    if (photo) return () => URL.revokeObjectURL(photo.url);
  }, [photo]);

  // The cursor waits for the step that has its field.
  useEffect(() => {
    const field = step === 3 ? 'code' : wanted.current;
    wanted.current = undefined;
    if (field) setFocus(field);
  }, [step, setFocus]);

  const goTo = (next: number) => {
    setReached((most) => Math.max(most, next));
    router.push(next === 1 ? '/signup' : `/signup?step=${next}`);
  };

  /** Shows the problem at the field that has it. */
  const refused = (field: 'email' | 'username' | 'code', message: string) => {
    goTo(field === 'code' ? 3 : 1);
    setError(field, { message }, { shouldFocus: true });
    wanted.current = field;
  };

  const send = useMutation({
    mutationFn: (to: string) => sendVerification(to, 'REGISTER'),
    onSuccess: (_answer, to) => {
      setCode({ email: to, accepted: false });
      resetField('code');
      goTo(3);
    },
    onError: (error) => {
      if (error instanceof ApiError && error.message === 'email already registered') refused('email', EMAIL_TAKEN);
    },
  });

  const create = useMutation({
    mutationFn: async () => {
      const all = fields.parse(getValues());
      if (!code?.accepted) await verifyVerification(all.email, all.code, 'REGISTER');
      setCode({ email: all.email, accepted: true });
      const session = await createAccount({ ...all, confirmPassword: all.again, agreeToTerms: all.terms, avatar: photo?.file });
      // The account exists now. When the session fails, they log in by hand.
      return startSession(session).then(
        () => '/',
        () => '/login',
      );
    },
    onSuccess: (next) => {
      sessionStorage.removeItem(DRAFT);
      queryClient.clear(); // nothing of an earlier person may stay
      router.replace(next);
    },
    onError: (error) => {
      const message = error instanceof ApiError ? error.message : '';
      if (message === 'username already taken') refused('username', NAME_TAKEN);
      else if (message === 'email already registered') refused('email', EMAIL_TAKEN);
      else if (/\b(code|otp)\b/.test(message)) {
        setCode({ email, accepted: false });
        refused('code', OLD_CODE);
      }
    },
  });

  /** Counts as touched, so a problem goes away while someone fixes it. */
  const isOk = (names: FieldPath<Values>[]) => {
    names.forEach((name) => setValue(name, getValues(name), { shouldTouch: true }));
    return trigger(names, { shouldFocus: true });
  };

  const isSent = code?.email === email;
  const busy = send.isPending || create.isPending || create.isSuccess;

  const next = async () => {
    send.reset();
    create.reset();
    if (step === 1) {
      if (!(await isOk(FIRST))) return;
      const free = username.data ?? (await username.refetch()).data;
      if (free === false) setError('username', { message: NAME_TAKEN }, { shouldFocus: true });
      else goTo(2);
    } else if (step === 2) {
      if (!(await isOk(SECOND))) return;
      if (isSent && code.accepted) create.mutate();
      else if (isSent) goTo(3);
      else send.mutate(email);
    } else if (await isOk(['code'])) {
      create.mutate();
    }
  };

  const failed = send.error ?? create.error;
  const isAtField = !!(errors.email || errors.username || errors.code);

  const page = [
    { title: 'Create your account', text: 'You need an email that ends in @binus.ac.id.' },
    { title: 'About you', text: 'Faculty and campus shape your feed. The rest is optional.' },
    { title: 'Check your BINUS email', text: `We sent a code to ${email}. Look in Junk if it is not there.` },
  ][step - 1];

  return (
    <AuthPage {...page} step={`Step ${step} of 3`}>
      <FormProvider {...form}>
        <form
          method="post"
          className="stack"
          noValidate
          onSubmit={(e) => {
            e.preventDefault();
            void next();
          }}
        >
          {step === 1 && (
            <>
              <label className="field">
                Full name
                <input
                  autoComplete="name"
                  placeholder="Your full name"
                  {...register('name')}
                  {...problemProps('name-problem', errors.name)}
                />
                <FieldProblem id="name-problem" text={errors.name?.message} />
              </label>
              <label className="field">
                Username
                <input
                  autoComplete="off"
                  autoCapitalize="none"
                  spellCheck={false}
                  placeholder="username"
                  {...register('username')}
                  {...hintProps('username-hint', errors.username || isFree === false)}
                />
                <FieldHint
                  id="username-hint"
                  text={
                    isFree ? 'Free to use.' : isChecking ? 'Checking if it is free.' : '3 to 30 letters, numbers or underscores.'
                  }
                  error={errors.username?.message ?? (isFree === false ? NAME_TAKEN : undefined)}
                />
              </label>
              <label className="field">
                BINUS email
                <input
                  type="email"
                  autoComplete="username"
                  placeholder="you@binus.ac.id"
                  {...register('email')}
                  {...problemProps('email-problem', errors.email)}
                />
                <FieldProblem id="email-problem" text={errors.email?.message} />
              </label>
              {errors.email?.message === EMAIL_TAKEN && (
                <Link href="/login" className="button">
                  Log in instead
                </Link>
              )}
              <NewPasswordFields label="Password" againLabel="Password again" />
              <div className="field">
                <label className="choice">
                  <input type="checkbox" {...register('terms')} {...problemProps('terms-problem', errors.terms)} />
                  <span>
                    I accept the{' '}
                    <a href="/about/terms" target="_blank" rel="noopener">
                      Terms
                    </a>{' '}
                    and the{' '}
                    <a href="/about/privacy" target="_blank" rel="noopener">
                      Privacy page
                    </a>
                  </span>
                </label>
                <FieldProblem id="terms-problem" text={errors.terms?.message} />
              </div>
            </>
          )}

          {step === 2 && (
            <>
              <PhotoField
                username={values.username || 'u'}
                url={photo?.url}
                onPick={setPhoto}
                onRemove={() => setPhoto(undefined)}
              />
              {(faculties.isError || campuses.isError) && (
                <p role="alert" className="error-text">
                  Couldn&apos;t load the faculties and campuses.{' '}
                  <button
                    type="button"
                    onClick={() => {
                      void faculties.refetch();
                      void campuses.refetch();
                    }}
                  >
                    Try again
                  </button>
                </p>
              )}
              <label className="field">
                Faculty
                <select {...register('facultyId')} {...hintProps('faculty-hint', errors.facultyId)}>
                  <option value="">Choose your faculty</option>
                  {faculties.data?.map((f) => (
                    <option key={f.faculty_id} value={String(f.faculty_id)}>
                      {f.faculty_name}
                    </option>
                  ))}
                </select>
                <FieldHint id="faculty-hint" text="Cannot be changed later." error={errors.facultyId?.message} />
              </label>
              <label className="field">
                Campus
                <select {...register('facultyLocationId')} {...hintProps('campus-hint', errors.facultyLocationId)}>
                  <option value="">Choose your campus</option>
                  {campuses.data?.map((campus) => (
                    <option key={campus.id} value={String(campus.id)}>
                      {campus.name}
                    </option>
                  ))}
                </select>
                <FieldHint
                  id="campus-hint"
                  text="Can be changed once every 6 months."
                  error={errors.facultyLocationId?.message}
                />
              </label>
              <label className="field">
                Gender
                <select {...register('gender')}>
                  <option value="prefer_not_to_say">Prefer not to say</option>
                  <option value="female">Female</option>
                  <option value="male">Male</option>
                  <option value="other">Other</option>
                </select>
              </label>
              <label className="field">
                Birthday (optional)
                <input
                  type="date"
                  autoComplete="bday"
                  {...register('birthdayDate')}
                  {...hintProps('birthday-hint', errors.birthdayDate)}
                />
                <FieldHint id="birthday-hint" text="Only you can see this." error={errors.birthdayDate?.message} />
              </label>
              <label className="field">
                Bio (optional)
                <textarea
                  rows={3}
                  placeholder="What should classmates know?"
                  {...register('bio')}
                  {...problemProps('bio-problem', errors.bio)}
                />
                <FieldProblem id="bio-problem" text={errors.bio?.message} />
              </label>
            </>
          )}

          {step === 3 && (
            <CodeField {...register('code')} value={values.code ?? ''} problem={errors.code?.message} />
          )}

          {failed && !isAtField && (
            <p role="alert" className="error-text">
              {codeErrorText(failed, failed === send.error ? "Couldn't send the code. Try again." : "Couldn't create the account. Try again.")}
            </p>
          )}
          <button type="submit" className="button is-solid" {...offWhile(busy)}>
            {create.isPending || create.isSuccess
              ? 'Creating account'
              : step === 3 || (step === 2 && isSent && code.accepted)
                ? 'Create account'
                : step === 2 && !isSent
                  ? 'Send the code'
                  : 'Continue'}
          </button>
        </form>
      </FormProvider>

      {step === 1 && (
        <p className="auth-more is-last">
          Already have an account? <Link href="/login">Log in</Link>
        </p>
      )}
      {step === 2 && (
        <p className="auth-more">
          <Link href="/signup">Back</Link>
        </p>
      )}
      {step === 3 && (
        <>
          <p className="auth-more">
            Nothing arrived?{' '}
            <button type="button" className="link" {...offWhile(busy)} onClick={() => send.mutate(email)}>
              Send it again
            </button>
          </p>
          <p className="auth-more">
            <Link href="/signup">Use another email</Link>
          </p>
        </>
      )}
    </AuthPage>
  );
}
