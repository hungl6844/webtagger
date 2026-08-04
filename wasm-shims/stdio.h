#ifndef WASM_SHIMS_STDIO_H
#define WASM_SHIMS_STDIO_H

#include "stddef.h"

typedef struct
{
    int fd;
} FILE;

const int SEEK_SET = 0;

FILE *fopen(const char *filename, const char *mode);
int fclose(FILE *file);
size_t fread(void *ptr, size_t size, size_t count, FILE *file);
int fseek(FILE *file, long offset, int whence);

#endif
