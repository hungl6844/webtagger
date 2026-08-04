#ifndef WASM_SHIMS_STDLIB_H
#define WASM_SHIMS_STDLIB_H

#include "stddef.h"

void *malloc(size_t size);
void free(void *ptr);
void *calloc(size_t num, size_t size);
void *alloca(size_t size);
void *realloc(void *ptr, size_t new_size);

void *memcpy(void *dest, const void *src, size_t num);
void *memset(void *ptr, int value, size_t num);
int memcmp(const void *s1, const void *s2, size_t count);

int abs(int x);
long labs(long x);

void qsort(void *base, size_t num, size_t size, int (*compar)(const void *, const void *));

void exit(int status);

#endif