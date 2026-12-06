#include <stdint.h>

extern double score_reading(int32_t channel, int64_t count, double weight);

int main(void) {
    const int64_t counts[] = {INT64_C(-5000000000), 0, INT64_C(5000000000)};
    const double weights[] = {-2.0, 0.0, 0.25, 2.5};
    for (int32_t channel = -8; channel <= 8; ++channel) {
        for (int i = 0; i < 3; ++i) {
            for (int j = 0; j < 4; ++j) {
                const double expected =
                    channel < 0 ? 0.0 : (double)(counts[i] + channel) * weights[j];
                if (score_reading(channel, counts[i], weights[j]) != expected) {
                    return 1;
                }
            }
        }
    }
    return 0;
}
