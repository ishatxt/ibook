// Pure helper extracted from utils.js for the Rust port.
/**
 * Convert kebab/snake-style property names to camelCase.
 * @param {string} x
 * @returns {string}
 */
export const camel = x => x.toLowerCase().replace(/[-:](.)/g, (_, g) => g.toUpperCase())
