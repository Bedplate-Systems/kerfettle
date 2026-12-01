#include <stdint.h>
extern int32_t polynomial(int32_t x, int32_t y);
extern int32_t weighted(const int32_t *, int32_t, int32_t, const int32_t *, int32_t);
int main(int argc, char **argv) {
    int32_t samples[256];
    for (int i = 0; i < 256; ++i) samples[i] = i - 127;
    if (argc > 1) {
        switch (argv[1][0]) {
        case 'n': return weighted(samples, -1, 0, samples, 0);
        case 'p': return weighted(0, 1, 0, samples, 1);
        case 'b': return weighted(samples, 2, 0, samples, 1);
        }
    }
    if (weighted(0, 0, 7, 0, 0) != 7) return 2;
    int32_t expected = 42;
    for (int n = 1; n <= 256; ++n) {
        expected += samples[n-1] * samples[n-1];
        if (weighted(samples, n, 42, samples, n) != expected) return 3;
    }
    for (int32_t x = -50; x <= 50; ++x)
        for (int32_t y = -40; y <= 40; ++y)
            if (polynomial(x, y) != x*x + 3*y) return 1;
    return 0;
}
