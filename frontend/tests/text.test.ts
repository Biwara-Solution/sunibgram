import assert from 'node:assert/strict';
import { test } from 'node:test';
import { bioRule, birthdayRule } from '../components/profile/rules.ts';
import { decodeMentionsForEditing, encodeMentions } from '../lib/mentions.ts';
import { shortCount, shortTimeAgo } from '../lib/utils.ts';

test('a mention survives editing, and a typed name nobody picked stays text', () => {
  const stored = 'hi @[eko.hi|9] and @[dina|4], not @someone';
  const { text, mentionMap } = decodeMentionsForEditing(stored);
  assert.equal(text, 'hi @eko.hi and @dina, not @someone');
  assert.equal(encodeMentions(text, mentionMap), stored);
});

test('large numbers are never rounded up', () => {
  const want = { 0: '0', 999: '999', 1000: '1K', 3399: '3.3K', 100_500: '100K', 999_949: '999K', 1_000_000: '1M' };
  for (const [n, text] of Object.entries(want)) assert.equal(shortCount(Number(n)), text);
});

test('times are short', () => {
  assert.equal(shortTimeAgo('just now'), 'now');
  assert.equal(shortTimeAgo('5 days ago'), '5d');
  assert.equal(shortTimeAgo('2 months ago'), '2mo');
});

test('a bio counts characters like its counter does', () => {
  assert.ok(bioRule.safeParse('😀'.repeat(160)).success);
  assert.ok(!bioRule.safeParse('😀'.repeat(161)).success);
});

test('a birthday may stay empty, but not be impossible or too young', () => {
  const year = new Date().getFullYear();
  for (const day of ['', '2000-02-29', '1900-01-01']) assert.ok(birthdayRule.safeParse(day).success, day);
  for (const day of ['1800-01-01', `${year - 16}-01-01`, `${year + 1}-01-01`]) assert.ok(!birthdayRule.safeParse(day).success, day);
});
