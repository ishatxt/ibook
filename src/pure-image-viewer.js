// Pure helpers extracted from image-viewer.js for the Rust port.
import { withFallback } from './pure-bridge.js'

/**
 * Apply a zoom delta, or restore the scale when the delta is nullish.
 * @param {number} scale
 * @param {number} [d]
 * @returns {number}
 */
export const applyZoom = (scale, d) => withFallback(
    'image-viewer', 'applyZoom', [scale, d], () => d == null ? 1 : scale + d)

/**
 * Add a rotation in degrees modulo one full turn.
 * @param {number} rotation
 * @param {number} degree
 * @returns {number}
 */
export const applyRotation = (rotation, degree) => withFallback(
    'image-viewer', 'applyRotation', [rotation, degree], () => (rotation + degree) % 360)

/**
 * Report which zoom actions are enabled for a scale factor.
 * @param {number} scale
 * @returns {{zoomIn: boolean, zoomOut: boolean, zoomRestore: boolean}}
 */
export const actionAvailability = scale => withFallback(
    'image-viewer', 'actionAvailability', [scale], () => ({
        zoomIn: scale < 3,
        zoomOut: scale > 0.25,
        zoomRestore: scale !== 1,
    }))
