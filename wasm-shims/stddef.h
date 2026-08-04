#ifndef WASM_SHIMS_STDDEF_H
#define WASM_SHIMS_STDDEF_H

typedef unsigned long size_t;
typedef long ptrdiff_t;

#ifndef NULL
#define NULL ((void *)0)
#endif

#endif