import { makeTdoku } from './_tdoku.js';
export default makeTdoku('avx2', { archFlags: '-msimd128 -mavx2' });
