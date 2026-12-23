cargo = find_program('cargo')
sh = find_program('sh')
ibook_ffi_manifest = join_paths(meson.current_source_dir(), 'ibook-ffi', 'Cargo.toml')
ibook_ffi_target_dir = join_paths(meson.current_build_dir(), 'cargo-target')

ibook_ffi = custom_target('ibook-ffi',
  output: 'libibook_ffi.so',
  command: [
    sh, '-c',
    'set -eu; "$1" build --manifest-path "$2" --release --target-dir "$3"; cp "$3/release/libibook_ffi.so" "$4"',
    'sh', cargo, ibook_ffi_manifest, ibook_ffi_target_dir, '@OUTPUT@',
  ],
  build_always_stale: true,
  install: true,
  install_dir: get_option('libdir'),
)

g_ir_compiler = find_program('g-ir-compiler', required: false)
ibook_typelib_dir = join_paths(get_option('libdir'), 'girepository-1.0')
if g_ir_compiler.found()
  ibook_typelib = custom_target('IBook-1.0.typelib',
    input: 'ibook-ffi/IBook-1.0.gir',
    output: 'IBook-1.0.typelib',
    command: [g_ir_compiler, '@INPUT@', '-o', '@OUTPUT@'],
    install: true,
    install_dir: ibook_typelib_dir,
  )
else
  # The source tree carries the precompiled typelib so the build works on
  # systems with libgirepository (needed by GJS anyway) but without the
  # optional gobject-introspection compiler tools. Regenerate it after
  # editing IBook-1.0.gir with: g-ir-compiler IBook-1.0.gir -o IBook-1.0.typelib
  ibook_typelib = configure_file(
    input: 'ibook-ffi/IBook-1.0.typelib',
    output: 'IBook-1.0.typelib',
    copy: true,
  )
  install_data('ibook-ffi/IBook-1.0.typelib', install_dir: ibook_typelib_dir)
endif

meson.add_devenv({'GI_TYPELIB_PATH': meson.current_build_dir()}, method: 'prepend')
meson.add_devenv({'LD_LIBRARY_PATH': meson.current_build_dir()}, method: 'prepend')
meson.add_devenv({
  'IBOOK_FFI_LIB': join_paths(meson.current_build_dir(), 'libibook_ffi.so'),
})

ibook_test_deps = [ibook_ffi]
if g_ir_compiler.found()
  ibook_test_deps += ibook_typelib
endif

gjs_cli = find_program('gjs')
test('ibook-ffi GJS bridge', gjs_cli,
  args: ['-m', join_paths(meson.project_source_root(), 'tests', 'ibook-ffi.test.mjs')],
  env: {
    'GI_TYPELIB_PATH': meson.current_build_dir(),
    'LD_LIBRARY_PATH': meson.current_build_dir(),
    'IBOOK_FFI_LIB': join_paths(meson.current_build_dir(), 'libibook_ffi.so'),
  },
  depends: ibook_test_deps,
)
