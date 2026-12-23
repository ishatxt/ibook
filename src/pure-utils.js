// Pure helper extracted from utils.js for the Rust port.
import { withFallback } from './pure-bridge.js'

/**
 * Convert kebab/snake-style property names to camelCase.
 * @param {string} x
 * @returns {string}
 */
export const camel = x => withFallback(
    'utils', 'camel', [x], () =>
        x.toLowerCase().replace(/[-:](.)/g, (_, g) => g.toUpperCase()))
