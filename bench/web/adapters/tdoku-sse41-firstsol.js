import { makeTdoku } from './_tdoku.js';
export default makeTdoku('sse41', { firstsol: true, archFlags: '-msimd128 -msse4.1' });
