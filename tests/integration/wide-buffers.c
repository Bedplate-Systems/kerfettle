#include <stdint.h>
#include <string.h>

extern int32_t wide_copy(const int64_t*, int32_t, int64_t*, int32_t);
extern int64_t wide_at(const int64_t*, int32_t, int32_t);

int main(int argc, char **argv) {
    int64_t input[] = {INT64_C(5000000000), INT64_MAX, INT64_MIN};
    int64_t output[] = {0, 0, 0};
    if (argc == 2) {
        if (strcmp(argv[1], "negative") == 0) return (int)wide_at(input, 3, -1);
        if (strcmp(argv[1], "upper") == 0) return (int)wide_at(input, 3, 3);
        if (strcmp(argv[1], "null") == 0) return wide_copy(input, 3, 0, 3);
        return 2;
    }
    if (wide_copy(input, 3, output, 3) != 0) return 1;
    if (output[0] != INT64_C(5000000001) || output[1] != INT64_MIN || output[2] != INT64_MIN + 1) return 2;
    if (wide_copy(input, 3, output, 2) != 1 || output[0] != INT64_C(5000000001)) return 3;
    if (wide_copy(input, 3, input, 3) != 0 || wide_at(input, 3, 1) != INT64_MIN) return 4;
    return wide_copy(0, 0, 0, 0) == 0 ? 0 : 5;
}
