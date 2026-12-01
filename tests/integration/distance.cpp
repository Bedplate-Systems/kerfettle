#include <stdint.h>

extern "C" double scaled_distance(const double*, int32_t, const double*, int32_t, double);

int main() {
    const double a[] = {1.5, 2.0, -4.0};
    const double b[] = {-0.5, 3.5, 2.0};
    if (scaled_distance(a, 3, b, 3, 0.5) != 21.125) return 1;
    if (scaled_distance(nullptr, 0, nullptr, 0, 1.0) != 0.0) return 2;
    if (scaled_distance(a, 3, a, 3, 1.0) != 0.0) return 3;
    return 0;
}
