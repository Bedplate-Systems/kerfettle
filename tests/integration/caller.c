#include <stdint.h>
extern int32_t polynomial(int32_t x, int32_t y);
int main(void) {
    for (int32_t x = -50; x <= 50; ++x)
        for (int32_t y = -40; y <= 40; ++y)
            if (polynomial(x, y) != x*x + 3*y) return 1;
    return 0;
}
