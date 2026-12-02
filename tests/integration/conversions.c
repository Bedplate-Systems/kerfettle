#include <math.h>
#include <stdint.h>
#include <string.h>

extern int32_t convert_to_i32(double);
extern double convert_to_f64(int32_t);

int main(int argc, char **argv) {
    if (argc == 2) {
        const double invalid[] = {-2147483649.0, 2147483648.0, -INFINITY, INFINITY, NAN};
        const char *names[] = {"lower", "upper", "negative-infinity", "infinity", "nan"};
        for (size_t i = 0; i < sizeof(names) / sizeof(*names); ++i) {
            if (strcmp(argv[1], names[i]) == 0) return convert_to_i32(invalid[i]);
        }
        return 2;
    }
    const double inputs[] = {-2147483648.9999995, -2147483648.0, -1.75, -0.5, -0.0,
                             0.0, 0.5, 1.75, 2147483647.0, 2147483647.9999998};
    for (size_t i = 0; i < sizeof(inputs) / sizeof(*inputs); ++i) {
        if (convert_to_i32(inputs[i]) != (int32_t)inputs[i]) return 1;
    }
    const int32_t integers[] = {INT32_MIN, -123456789, 0, 123456789, INT32_MAX};
    for (size_t i = 0; i < sizeof(integers) / sizeof(*integers); ++i) {
        if (convert_to_f64(integers[i]) != (double)integers[i]) return 1;
    }
    return 0;
}
