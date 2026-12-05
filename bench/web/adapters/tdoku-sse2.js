import { makeTdoku } from './_tdoku.js';
export default makeTdoku('sse2', { archFlags: '-msimd128 -msse2' });
