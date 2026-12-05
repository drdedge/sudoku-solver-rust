import { makeTdoku } from './_tdoku.js';
export default makeTdoku('avx', { archFlags: '-msimd128 -mavx' });
