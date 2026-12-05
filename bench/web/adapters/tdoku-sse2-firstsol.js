import { makeTdoku } from './_tdoku.js';
export default makeTdoku('sse2', { firstsol: true, archFlags: '-msimd128 -msse2' });
