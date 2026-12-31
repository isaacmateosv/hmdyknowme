// Caritas: cuerpo, boca y color combinados
const BODY=['M50 6C78 6 94 26 94 52S76 95 50 95 6 78 6 52 22 6 50 6Z','M22 10H78Q92 10 92 24V78Q92 93 78 93H22Q8 93 8 78V24Q8 10 22 10Z','M50 5 62 17 79 13 82 30 96 40 88 55 93 72 76 77 68 93 50 86 32 93 24 77 7 72 12 55 4 40 18 30 21 13 38 17Z','M10 94V48C10 22 28 6 50 6S90 22 90 48V94L76 84 63 94 50 84 37 94 24 84Z','M50 92C20 72 5 55 5 34 5 8 38 4 50 24 62 4 95 8 95 34 95 55 80 72 50 92Z','M50 5C60 25 95 40 92 66 90 86 70 95 50 95S10 86 8 66C5 40 40 25 50 5Z','M22 8H78Q94 8 94 24V64Q94 80 78 80H48L26 97V80H22Q6 80 6 64V24Q6 8 22 8Z'];
const MOUTH=['M34 63Q50 82 66 63Z','M38 68H62','M43 68a7 8 0 1 0 14 0a7 8 0 1 0-14 0','M34 66Q42 74 50 66T66 66','M36 64Q50 78 64 64','M36 62H64Q62 78 50 78T36 62Z'];
const COL=['#ff9d5c','#7fc4ff','#ff9ecb','#7be0c3','#ffd02e','#c5b3ff','#ff8c8c','#b9e36b'];
const face=(b,m,c)=>`<svg viewBox="0 0 100 100" aria-hidden="true"><path d="${BODY[b]}" fill="${c}"/><g fill="#fff"><circle cx="36" cy="45" r="11"/><circle cx="64" cy="45" r="11"/></g><g fill="#2b0f1a"><circle cx="${37+m%3}" cy="46" r="6"/><circle cx="${65+m%3}" cy="46" r="6"/></g><path d="${MOUTH[m]}" fill="${[1,3,4].includes(m)?'none':'#2b0f1a'}" stroke="#2b0f1a" stroke-width="4" stroke-linecap="round" stroke-linejoin="round"/></svg>`;
const DECK = {
  me: [0, 0, '#ff9d5c'], would: [1, 2, '#7fc4ff'], who: [3, 5, '#ff9ecb'], memories: [5, 3, '#7be0c3'],
  heart: [4, 4, '#ff8c8c'], silly: [2, 2, '#ff6b3d'], tale: [6, 0, '#c5b3ff'], own: [1, 0, '#ffd02e'],
};
export const deckFace = id => face(...DECK[id]);
export const avatar = i => face(i % 6, (i * 5 + 4) % 6, COL[i % 8]);
export const verdictFace = truth => face(6, truth ? 0 : 5, '#c5b3ff');
