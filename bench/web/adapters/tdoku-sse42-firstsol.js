import { makeTdoku } from './_tdoku.js';
export default makeTdoku('sse42', { firstsol: true, archFlags: '-msimd128 -msse4.2' });
