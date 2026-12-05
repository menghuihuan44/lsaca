#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>

int main(void) {
    const int64_t n = 4000000;
    const size_t capacity = (size_t)n;
    int64_t *values = (int64_t *)malloc(sizeof(int64_t) * capacity);
    int64_t **views = (int64_t **)malloc(sizeof(int64_t *) * capacity);
    if (values == NULL || views == NULL) {
        free(values);
        free(views);
        return 1;
    }
    for (int64_t i = 0; i < n; i++) {
        values[i] = i;
        views[i] = &values[i];
    }
    int64_t checksum = 0;
    for (size_t index = 0; index < capacity; index++) {
        checksum += *views[index];
    }
    int64_t sum = 0;
    for (size_t index = 0; index < capacity; index++) {
        sum += *views[index];
    }
    int64_t last = *views[capacity - 1];
    checksum += last;
    printf("checksum=%lld,%lld\n", (long long)checksum, (long long)sum);
    free(views);
    free(values);
    return 0;
}
