#include <stdint.h>
#include <stdio.h>
#include <string.h>

extern int32_t shift_left(int32_t, int32_t);
extern int32_t shift_right(int32_t, int32_t);

static int matches_reference(int32_t value) {
    const uint32_t bits = (uint32_t)value;
    for (int32_t count = 0; count < 32; ++count) {
        uint32_t right = bits >> count;
        if (value < 0 && count != 0) right |= UINT32_MAX << (32 - count);
        if ((uint32_t)shift_left(value, count) != (bits << count)) return 0;
        if ((uint32_t)shift_right(value, count) != right) return 0;
    }
    return 1;
}

int main(int argc, char **argv) {
    if (argc == 3) {
        const int32_t count = strcmp(argv[2], "negative") == 0 ? -1 : 32;
        return strcmp(argv[1], "left") == 0 ? shift_left(1, count) : shift_right(-1, count);
    }
    const int32_t edges[] = {INT32_MIN, INT32_MIN + 1, -7, -1, 0, 1, 7, INT32_MAX};
    for (size_t i = 0; i < sizeof(edges) / sizeof(*edges); ++i) {
        if (!matches_reference(edges[i])) return 1;
    }
    uint32_t state = 17;
    for (int i = 0; i < 1024; ++i) {
        state = state * 1664525u + 1013904223u;
        const int32_t value = state <= INT32_MAX ? (int32_t)state : (int32_t)((int64_t)state - INT64_C(4294967296));
        if (!matches_reference(value)) return 2;
    }
    puts("Shifts: 33024 value/count pairs matched the unsigned C bit-pattern reference");
    return 0;
}
