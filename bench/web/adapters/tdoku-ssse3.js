import { makeTdoku } from './_tdoku.js';
export default makeTdoku('ssse3', { archFlags: '-msimd128 -mssse3' });
