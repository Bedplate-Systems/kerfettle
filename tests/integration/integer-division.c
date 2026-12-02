#include <math.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

extern int32_t integer_quotient(int32_t, int32_t);
extern int32_t integer_remainder(int32_t, int32_t);
extern double invert_float(double);

static int matches_reference(int32_t a, int32_t b) {
    const int64_t wide_quotient = (int64_t)a / b;
    const int32_t quotient = wide_quotient > INT32_MAX ? INT32_MIN : (int32_t)wide_quotient;
    const int32_t remainder = (int32_t)((int64_t)a % b);
    return integer_quotient(a, b) == quotient && integer_remainder(a, b) == remainder;
}

static int32_t next_integer(uint32_t *state) {
    *state = *state * 1664525u + 1013904223u;
    return *state <= INT32_MAX ? (int32_t)*state : (int32_t)((int64_t)*state - INT64_C(4294967296));
}

int main(int argc, char **argv) {
    if (argc == 2) {
        if (strcmp(argv[1], "quotient") == 0) return integer_quotient(1, 0);
        return integer_remainder(1, 0);
    }
    const int32_t edges[] = {INT32_MIN, INT32_MIN + 1, -7, -2, -1, 0, 1, 2, 7, INT32_MAX};
    const size_t count = sizeof(edges) / sizeof(*edges);
    for (size_t i = 0; i < count; ++i) {
        for (size_t j = 0; j < count; ++j) {
            if (edges[j] != 0 && !matches_reference(edges[i], edges[j])) return 1;
        }
    }

    uint32_t state = 17;
    for (int i = 0; i < 65536; ++i) {
        const int32_t a = next_integer(&state);
        const int32_t b = next_integer(&state);
        if (!matches_reference(a, b == 0 ? 1 : b)) return 2;
    }
    if (!signbit(invert_float(0.0)) || signbit(invert_float(-0.0))) return 3;
    puts("Integer division: 65626 operand pairs matched the widened C reference");
    return 0;
}
