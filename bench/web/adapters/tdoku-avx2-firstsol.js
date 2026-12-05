import { makeTdoku } from './_tdoku.js';
export default makeTdoku('avx2', { firstsol: true, archFlags: '-msimd128 -mavx2' });
