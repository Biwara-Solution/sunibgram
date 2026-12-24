import assert from 'node:assert/strict';
import { test } from 'vitest';
import { bioRule, birthdayRule } from '#lib/features/people/edit-profile/rules.ts';

test('a bio counts characters like its counter does', () => {
  assert.ok(bioRule.safeParse('😀'.repeat(160)).success);
  assert.ok(!bioRule.safeParse('😀'.repeat(161)).success);
});

test('a birthday may stay empty, but not be impossible or too young', () => {
  const year = new Date().getFullYear();
  for (const day of ['', '2000-02-29', '1900-01-01']) assert.ok(birthdayRule.safeParse(day).success, day);
  for (const day of ['1800-01-01', `${year - 16}-01-01`, `${year + 1}-01-01`]) assert.ok(!birthdayRule.safeParse(day).success, day);
});
