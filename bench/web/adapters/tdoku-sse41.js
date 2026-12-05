import { makeTdoku } from './_tdoku.js';
export default makeTdoku('sse41', { archFlags: '-msimd128 -msse4.1' });
