import assert from 'node:assert/strict';
import { test } from 'node:test';
import { added, listed } from '../src/people.ts';

const ana = { phone: '6281200000001', name: 'Ana' };
const budi = { phone: '6281200000002', name: 'Budi, "the baker"' };

test('an empty list gets a head, and a name with a comma stays one cell', () => {
  assert.equal(added('', [ana, budi]), 'phone,name\n6281200000001,Ana\n6281200000002,"Budi, ""the baker"""');
});

test('nobody stands in the list twice', () => {
  assert.equal(added('+62 812-0000-0001', [ana]), '+62 812-0000-0001');
  assert.equal(added('phone,name\n+62 812 0000 0001,Ana\n', [ana]), 'phone,name\n+62 812 0000 0001,Ana\n');
});

test('bare numbers get a head, and a list keeps its own columns', () => {
  assert.equal(added('6281200000009', [ana]), 'phone,name\n6281200000009\n6281200000001,Ana');
  assert.equal(
    added('Name;Day;WhatsApp\nEka;Monday;6281200000009', [ana]),
    'Name;Day;WhatsApp\nEka;Monday;6281200000009\nAna;;6281200000001',
  );
  assert.deepEqual([...listed('Name;Day;WhatsApp\nEka;Monday;62 812 0000 0009')], ['6281200000009']);
});
