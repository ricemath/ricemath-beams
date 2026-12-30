/* A second header with the same guarded types, as another ricemath library defines them. */
#ifndef SECOND_MEASURED_H
#define SECOND_MEASURED_H
#include <stdint.h>
#ifndef RM_MEASURED_DEFINED
#define RM_MEASURED_DEFINED
typedef struct { double value, std_dev; } rm_measured;
#endif
#ifndef RM_MEASURED_OUT_DEFINED
#define RM_MEASURED_OUT_DEFINED
typedef struct { double value, std_dev; int32_t note; } rm_measured_out;
#endif
#endif
