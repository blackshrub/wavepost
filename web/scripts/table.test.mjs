import assert from 'node:assert/strict';
import { test } from 'node:test';
import { table } from '../src/table.ts';

test('a name cannot become a formula, and commas and quotes stay in their cell', () => {
  const rows = [
    ['shop', '=HYPERLINK("http://bad.example")', 6281200000001],
    ['two', 'Budi, "Pak"', null],
  ];
  assert.equal(
    table(['id', 'name', 'phone'], rows),
    'id,name,phone\r\nshop,"\'=HYPERLINK(""http://bad.example"")",6281200000001\r\ntwo,"Budi, ""Pak""",\r\n',
  );
});
