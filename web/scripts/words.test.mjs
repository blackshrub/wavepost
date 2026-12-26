import assert from 'node:assert/strict';
import { test } from 'node:test';
import { phone, titleOf } from '../src/words.ts';

test('a number is grouped, and its last digit never stands alone', () => {
  assert.equal(phone('6281200000001@s.whatsapp.net'), '+62 812 0000 0001');
  assert.equal(phone('6581234567'), '+65 812 34567');
  assert.equal(phone('62895123456789'), '+62 895 1234 56789');
  assert.equal(phone('62812345678'), '+62 812 3456 78');
  assert.equal(phone('6281200000001:7@s.whatsapp.net'), '+62 812 0000 0001');
});

test('a hidden id is never shown as a phone number', () => {
  assert.equal(phone('123456789012345@lid'), 'Hidden number');
  assert.equal(titleOf({ id: '123456789012345@lid' }), 'Hidden number');
  assert.equal(titleOf({ id: '123456789012345@lid', name: 'Ana' }), 'Ana');
});
