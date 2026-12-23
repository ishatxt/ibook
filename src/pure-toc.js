// Pure helper extracted from toc.js for the Rust port.
import { withFallback } from './pure-bridge.js'

/**
 * Resolve the ancestor chain (root first) for a TOC item id.
 * Duplicate ids keep the original last-wins semantics.
 * @param {Array<{id?: number, subitems?: any}> | null | undefined} toc
 * @param {number | undefined} id
 * @returns {Array<number | undefined>}
 */
export const tocParentIds = (toc, id) => withFallback(
    'toc', 'tocParentIds', [toc, id], () => {
        const map = new Map()
        const parentMap = new Map()
        const visit = item => {
            map.set(item.id, item)
            if (!item.subitems?.length) return
            for (const subitem of item.subitems) {
                parentMap.set(subitem, item)
                visit(subitem)
            }
        }
        for (const item of toc ?? []) visit(item)

        const results = []
        let item = map.get(id)
        while (item) {
            results.push(item.id)
            item = parentMap.get(item)
        }
        return results.reverse()
    })
