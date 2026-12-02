#include <math.h>
#include <stdint.h>
#include <string.h>

extern int64_t wide_mix(int64_t, int64_t);
extern int64_t wide_divide(int64_t, int64_t);
extern int64_t wide_remainder(int64_t, int64_t);
extern int32_t narrow(int64_t);
extern int64_t to_wide(double);
extern double wide_float(int64_t);
extern int64_t sign_extend(int32_t);

int main(int argc, char **argv) {
    if (argc == 2) {
        const char *test = argv[1];
        if (strcmp(test, "shift-negative") == 0) return (int)wide_mix(1, -1);
        if (strcmp(test, "shift-upper") == 0) return (int)wide_mix(1, 64);
        if (strcmp(test, "division-zero") == 0) return (int)wide_divide(1, 0);
        if (strcmp(test, "remainder-zero") == 0) return (int)wide_remainder(1, 0);
        if (strcmp(test, "narrow-positive") == 0) return narrow(INT64_C(2147483648));
        if (strcmp(test, "narrow-negative") == 0) return narrow(-INT64_C(2147483649));
        if (strcmp(test, "float-upper") == 0) return (int)to_wide(9223372036854775808.0);
        if (strcmp(test, "float-lower") == 0) return (int)to_wide(-9223372036854777856.0);
        if (strcmp(test, "nan") == 0) return (int)to_wide(NAN);
        if (strcmp(test, "infinity") == 0) return (int)to_wide(INFINITY);
        return 2;
    }
    const int64_t edges[] = {INT64_MIN, INT64_MIN + 1, -7, -1, 0, 1, 7, INT64_MAX};
    const size_t count = sizeof(edges) / sizeof(*edges);
    for (size_t i = 0; i < count; ++i) {
        const int64_t value = edges[i];
        const uint64_t bits = (uint64_t)value;
        for (int shift = 0; shift < 64; ++shift) {
            uint64_t right = bits >> shift;
            if (value < 0 && shift != 0) right |= UINT64_MAX << (64 - shift);
            if ((uint64_t)wide_mix(value, shift) != ((bits << shift) ^ right)) return 3;
        }
        for (size_t j = 0; j < count; ++j) {
            const int64_t divisor = edges[j];
            if (divisor == 0) continue;
            const int overflow = value == INT64_MIN && divisor == -1;
            const int64_t quotient = overflow ? INT64_MIN : value / divisor;
            const int64_t remainder = overflow ? 0 : value % divisor;
            if (wide_divide(value, divisor) != quotient || wide_remainder(value, divisor) != remainder) return 4;
        }
    }
    if (narrow(INT32_MIN) != INT32_MIN || narrow(INT32_MAX) != INT32_MAX) return 5;
    if (sign_extend(INT32_MIN) != INT32_MIN || sign_extend(-1) != -1) return 6;
    if (to_wide(-9223372036854775808.0) != INT64_MIN || to_wide(-3.75) != -3) return 7;
    if (to_wide(9223372036854774784.0) != INT64_MAX - 1023) return 8;
    if (wide_float(INT64_MAX) != 9223372036854775808.0 ||
        wide_float(INT64_C(9007199254740993)) != 9007199254740992.0) return 9;
    return 0;
}
