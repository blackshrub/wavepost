// The daily trial runs in a disposable checkout. The gateway itself keeps its reviewed protocol tables.
const libraries = ['whatsapp-rust', 'whatsapp-rust-tokio-transport'];

export function candidate(manifest, version) {
  if (!/^\d+\.\d+\.\d+$/.test(version)) throw new Error('No stable whatsapp-rust version');
  for (const name of libraries) {
    const dependency = new RegExp('^(' + name + ' = \\{ version = )"[^"]+"', 'gm');
    if (manifest.match(dependency)?.length !== 1) throw new Error('Cannot select the release of ' + name);
    manifest = manifest.replace(dependency, '$1"=' + version + '"');
  }
  // A trial of the upstream release must not mix in our local patches to that family of crates.
  return manifest.replace(/^(?:wacore|waproto|whatsapp-rust)(?:-[\w-]+)? = \{ path = "vendor\/[^"]+" \}\r?\n?/gm, '');
}

export function checkRelease(lock, version) {
  const packages = lock.split(/^\[\[package\]\]/m);
  for (const name of libraries) {
    const entries = packages.filter((item) => item.includes('\nname = "' + name + '"'));
    if (entries.length !== 1 || !entries[0].includes('\nversion = "' + version + '"') || !entries[0].includes('\nsource = "registry+')) {
      throw new Error('The build did not use ' + name + ' ' + version + ' from the registry');
    }
  }
}
