import { makeTdoku } from './_tdoku.js';
export default makeTdoku('ssse3', { firstsol: true, archFlags: '-msimd128 -mssse3' });
