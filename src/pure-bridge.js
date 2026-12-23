// Optional runtime loader for the `ibook-ffi` cdylib.
//
// In GJS the shared library is reached through its GObject-Introspection
// typelib (`imports.gi.IBook`). Node tests have no `imports.gi`, so the pure
// seams keep using their JavaScript implementations. If the typelib or shared
// library is absent in GJS, every seam also falls back deterministically.

// Structured values cross as JSON text. JSON has no `undefined`, NaN, -0,
// bigint, Date, Map, Set or bytes, so those travel as one-key marker objects,
// matching the generated N-API adapters in this repository.
const MARKERS = [
    '$undefined', '$utf16', '$num', '$bigint', '$date', '$regexp',
    '$bytes', '$buffer', '$map', '$set', '$object',
]
const single = (v, key) => Object.keys(v).length === 1 && key in v
const looksLikeMarker = v => {
    const keys = Object.keys(v)
    return keys.length === 1 && MARKERS.includes(keys[0])
}
const fromUnits = units => {
    let out = ''
    for (let i = 0; i < units.length; i += 8192)
        out += String.fromCharCode.apply(null, Array.prototype.slice.call(units, i, i + 8192))
    return out
}
const enc = (v, key = '', skipToJson = false) => {
    if (v === undefined) return { $undefined: true }
    if (typeof v === 'bigint') return { $bigint: String(v) }
    if (typeof v === 'number')
        return Number.isFinite(v) && !Object.is(v, -0)
            ? v
            : { $num: Object.is(v, -0) ? '-0' : String(v) }
    if (typeof v === 'string' && !v.isWellFormed())
        return { $utf16: Array.from({ length: v.length }, (_, i) => v.charCodeAt(i)) }
    if (v === null || typeof v !== 'object') return v
    if (Array.isArray(v)) return v.map((x, i) => enc(x, String(i)))
    if (v instanceof Date)
        return { $date: Number.isNaN(v.getTime()) ? 'Invalid' : v.toISOString() }
    if (v instanceof RegExp) return { $regexp: { source: v.source, flags: v.flags } }
    if (typeof Buffer !== 'undefined' && Buffer.isBuffer(v))
        return { $buffer: Array.from(v) }
    if (v instanceof Uint8Array) return { $bytes: Array.from(v) }
    if (v instanceof Map) return { $map: [...v].map(([k, x]) => [enc(k), enc(x)]) }
    if (v instanceof Set) return { $set: [...v].map(x => enc(x)) }
    if (!skipToJson && typeof v.toJSON === 'function') return enc(v.toJSON(key), key, true)
    const plain = Object.fromEntries(
        Object.entries(v)
            .filter(([, x]) => typeof x !== 'function')
            .map(([k, x]) => [k, enc(x, k)]),
    )
    return looksLikeMarker(plain) ? { $object: plain } : plain
}
const revive = v => Array.isArray(v) ? v.map(revive)
    : v !== null && typeof v === 'object'
        ? (single(v, '$object') && v.$object !== null && typeof v.$object === 'object'
            && !Array.isArray(v.$object)
            ? Object.fromEntries(Object.entries(v.$object).map(([k, x]) => [k, revive(x)]))
        : single(v, '$undefined') ? undefined
        : single(v, '$utf16') ? fromUnits(v.$utf16)
        : single(v, '$num') ? Number(v.$num)
        : single(v, '$bigint') ? BigInt(v.$bigint)
        : single(v, '$date') ? new Date(v.$date)
        : single(v, '$regexp') && v.$regexp !== null && typeof v.$regexp === 'object'
            ? new RegExp(v.$regexp.source, v.$regexp.flags)
        : single(v, '$bytes') ? Uint8Array.from(v.$bytes)
        : single(v, '$buffer') ? Buffer.from(v.$buffer)
        : single(v, '$map') ? new Map(v.$map.map(([k, x]) => [revive(k), revive(x)]))
        : single(v, '$set') ? new Set(v.$set.map(revive))
        : Object.fromEntries(Object.entries(v).map(([k, x]) => [k, revive(x)])))
        : v

const errorFromMessage = message => {
    const text = String(message)
    const match = /^(TypeError|RangeError|SyntaxError|Error):\s*([\s\S]*)$/.exec(text)
    const name = match?.[1] ?? 'Error'
    const Ctor = globalThis[name]
    return typeof Ctor === 'function'
        ? new Ctor(match ? match[2] : text)
        : new Error(text)
}

let nativeCall = null
let bridgeState = { available: false, reason: 'not running under GJS' }

const discover = () => {
    if (typeof imports === 'undefined') return
    try {
        const GLib = imports.gi.GLib
        const disabled = GLib.getenv('IBOOK_DISABLE_NATIVE')
        if (disabled === '1' || disabled === 'true') {
            bridgeState = { available: false, reason: 'disabled by IBOOK_DISABLE_NATIVE' }
            return
        }
        // Only probe the GI namespace if the shared object is on the dynamic
        // loader path; GJS aborts if a typelib resolves but dlopen fails.
        const loaderDirs = []
        const ldPath = GLib.getenv('LD_LIBRARY_PATH') ?? ''
        for (const dir of ldPath.split(':')) if (dir) loaderDirs.push(dir)
        const standardDirs = [
            '/usr/local/lib', '/usr/lib', '/lib',
            '/usr/local/lib/x86_64-linux-gnu', '/usr/lib/x86_64-linux-gnu',
            '/lib/x86_64-linux-gnu', '/usr/local/lib/aarch64-linux-gnu',
            '/usr/lib/aarch64-linux-gnu', '/lib/aarch64-linux-gnu',
        ]
        const libraryName = 'libibook_ffi.so'
        const isRegular = path => GLib.file_test(path, GLib.FileTest.IS_REGULAR)
        const directories = [...new Set([...loaderDirs, ...standardDirs])]
        let library = null
        const explicit = GLib.getenv('IBOOK_FFI_LIB')
        if (explicit && isRegular(explicit)
            && directories.includes(GLib.path_get_dirname(explicit))) {
            library = explicit
        }
        if (!library) {
            for (const dir of directories) {
                const path = GLib.build_filenamev([dir, libraryName])
                if (isRegular(path)) {
                    library = path
                    break
                }
            }
        }
        if (!library) {
            bridgeState = { available: false, reason: 'libibook_ffi.so not found' }
            return
        }
        const IBook = imports.gi.IBook
        if (typeof IBook?.call !== 'function') {
            bridgeState = { available: false, reason: 'IBook GI typelib has no call()' }
            return
        }
        nativeCall = (namespace, method, args) =>
            IBook.call(namespace, method, JSON.stringify(enc(args)))
        bridgeState = { available: true, library, reason: 'native' }
    } catch (error) {
        nativeCall = null
        bridgeState = { available: false, reason: String(error?.message ?? error) }
    }
}
discover()

export const getBridgeStatus = () => ({ ...bridgeState })

/**
 * Invoke a pure Rust kernel through the cdylib, or run the JS fallback when
 * no native library is loaded. A native `undefined` result is boxed so it is
 * not confused with the "unavailable" signal.
 * @template T
 * @param {string} namespace
 * @param {string} method
 * @param {unknown[]} args
 * @param {() => T} fallback
 * @returns {T}
 */
export const withFallback = (namespace, method, args, fallback) => {
    if (!nativeCall) return fallback()
    const response = nativeCall(namespace, method, args)
    if (typeof response !== 'string')
        throw new Error('ibook-ffi returned no JSON response')
    let envelope
    try {
        envelope = JSON.parse(response)
    } catch (error) {
        throw new Error(`ibook-ffi returned malformed JSON: ${error.message}`)
    }
    if (!envelope?.ok) throw errorFromMessage(envelope?.error ?? 'ibook-ffi call failed')
    return revive(envelope.value)
}
