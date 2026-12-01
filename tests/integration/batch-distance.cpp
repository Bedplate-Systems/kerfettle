#include <stdint.h>
#include <string.h>

extern "C" int32_t fill_squared_deltas(const double*, int32_t, const double*, int32_t, double*, int32_t);
extern "C" int32_t write_at(double*, int32_t, int32_t);

extern "C" int32_t masked_index(const int32_t*, int32_t);

int main(int argc, char** argv) {
    double a[] = {1.5, 2.0, -4.0};
    const double b[] = {-0.5, 3.5, 2.0};
    double out[] = {-1.0, -1.0, -1.0};
    if (argc == 2) {
        if (strcmp(argv[1], "offset") == 0) { const int32_t one = 1; return masked_index(&one, 1); }
        return write_at(out, 3, strcmp(argv[1], "negative") == 0 ? -1 : 3);
    }
    if (fill_squared_deltas(a, 3, b, 3, out, 2) != 1 || out[0] != -1.0) return 1;
    if (fill_squared_deltas(nullptr, 0, nullptr, 0, nullptr, 0) != 0) return 2;
    if (fill_squared_deltas(a, 3, b, 3, out, 3) != 0) return 3;
    if (out[0] != 4.0 || out[1] != 2.25 || out[2] != 36.0) return 4;
    if (fill_squared_deltas(a, 3, b, 3, a, 3) != 0) return 5;
    for (int i = 0; i < 3; ++i) if (a[i] != out[i]) return 6;
    return 0;
}
