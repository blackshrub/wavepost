/** The wave of the first screen: how high it is at a place from 0 to 1, as a part of the picture's height. */
export const STATES = ['queued', 'sending', 'accepted', 'delivered', 'read'] as const;
/** Crests and hollows lie at the five states. The wave climbs, slowly at first, so that the words above its start have room. */
export const height = (at: number, swell = 1) => 0.84 - 0.46 * Math.max(0, at) ** 1.5 - 0.045 * swell * Math.cos(Math.PI * (at * 5 - 0.5));
export const place = (state: number) => (state + 0.5) / 5;
export const line = (wide: number, high: number, swell = 1) => {
  let path = '';
  for (let i = 0; i <= 100; i++) path += `${i ? 'L' : 'M'}${((i / 100) * wide).toFixed(1)} ${(height(i / 100, swell) * high).toFixed(1)}`;
  return path;
};
