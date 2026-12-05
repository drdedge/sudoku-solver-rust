import { makeTdoku } from './_tdoku.js';
export default makeTdoku('avx', { firstsol: true, archFlags: '-msimd128 -mavx' });
