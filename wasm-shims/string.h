#ifndef WASM_SHIMS_STRING_H
#define WASM_SHIMS_STRING_H

#include "stddef.h"

void *memchr(const void *s, int c, size_t count);
void *memcpy(void *dest, const void *src, size_t num);
void *memset(void *ptr, int value, size_t num);
int memcmp(const void *s1, const void *s2, size_t count);
void *memmove(void *dest, const void *src, size_t count);

size_t strlen(const char *str);
char *strcpy(char *dest, const char *src);
char *strcat(char *dest, const char *src);
int strcmp(const char *s1, const char *s2);

#endif
