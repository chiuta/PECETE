import { A } from './strings-a.mjs'; import { B } from './strings-b.mjs'; import { LANGS, sealSvg } from './build.mjs';
console.log(JSON.stringify({ langs: LANGS, S: { ...A, ...B }, seal: sealSvg({ size: 420, id: 'f' }) }));
