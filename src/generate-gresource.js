#!/usr/bin/env node
import { readdir, writeFile } from 'fs/promises'
import { join } from 'path'
import { matchesFilter, formatFile, renderGResource } from './pure-gresource.js'

const getPath = file => join(file.parentPath, file.name)

const getFiles = async (path, filter, compressed) => {
    const files = await readdir(path, { withFileTypes: true })
    return files.filter(file => !file.isDirectory())
        .filter(filter ?? (() => true))
        .map(file => formatFile(getPath(file), compressed))
}

const getIcons = async () => {
    const files = await readdir('icons/hicolor/scalable/actions/',
        { withFileTypes: true })
    return files.map(file =>
        `<file alias="icons/scalable/actions/${file.name}">${getPath(file)}</file>`)
}

const filter = ({ excludes, endsWith }) => ({ name }) =>
    matchesFilter(name, excludes, endsWith)

const result = renderGResource([
    ...await getFiles('./', filter({
        excludes: ['generate-gresource.js', 'main.js'],
        endsWith: ['.js'],
    })),
    ...await getFiles('ui/'),
    ...await getIcons(),
    ...await getFiles('foliate-js/', filter({
        excludes: ['reader.js', 'eslint.config.js', 'rollup.config.js'],
        endsWith: ['.js'],
    })),
    ...await getFiles('foliate-js/vendor/'),
    ...await getFiles('foliate-js/vendor/pdfjs/'),
    ...await getFiles('foliate-js/vendor/pdfjs/cmaps/', null, true),
    ...await getFiles('foliate-js/vendor/pdfjs/standard_fonts/', null, true),
    ...await getFiles('opds/'),
    ...await getFiles('selection-tools/'),
    ...await getFiles('common/'),
    ...await getFiles('reader/'),
])

await writeFile('gresource.xml', result)
