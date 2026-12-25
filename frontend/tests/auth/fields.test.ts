import assert from 'node:assert/strict';
import { test } from 'vitest';
import { emailFrom } from '#lib/features/auth/fields.ts';
import { BINUS } from '#lib/features/auth/universities.ts';

test('an email must be from the university that was chosen', () => {
  const other = { ...BINUS, id: 'other', name: 'Other University', short: 'Other', ending: '@other.ac.id' };
  const problem = (email: string, from = [BINUS]) => emailFrom(from).safeParse(email).error?.issues[0].message;

  assert.equal(emailFrom([BINUS]).parse(' Sari@BINUS.ac.id '), 'sari@binus.ac.id');
  assert.equal(problem('sari'), 'Enter your university email.');
  for (const wrong of ['sari@gmail.com', 'sari@binus.ac.id.evil.com', 'sari@other.ac.id'])
    assert.equal(problem(wrong), 'Use an email that ends in @binus.ac.id.', wrong);
  assert.equal(problem('sari@other.ac.id', [BINUS, other]), undefined);
  assert.equal(problem('sari@gmail.com', [BINUS, other]), 'Use an email that ends in @binus.ac.id or @other.ac.id.');
});
