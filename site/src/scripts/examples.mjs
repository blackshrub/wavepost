// The catalogue may have been built months ago. Keep the examples ten days ahead of today.
export function examples({ areas }) {
  const later = Math.floor(Date.now() / 1000) + 864000;
  const all = Object.values(areas).flat();
  for (const op of all) {
    for (const fields of [op.body, op.more]) {
      for (const key of ['first_at', 'starts_at', 'send_at', 'expires_at']) {
        if (typeof fields?.[key] === 'number') fields[key] = later;
      }
    }
  }
  return all;
}
