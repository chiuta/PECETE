import { LANGS, sealSvg, STRINGS } from './build.mjs';
console.log(JSON.stringify({ langs: LANGS, S: STRINGS, seal: sealSvg({ size: 420, id: 'f' }) }));
