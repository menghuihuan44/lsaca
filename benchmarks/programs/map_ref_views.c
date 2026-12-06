#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>

typedef struct {
    int64_t *keys;
    int64_t *values;
    uint64_t mask;
} map;

static void map_init(map *m, uint64_t capacity) {
    m->keys = (int64_t *)malloc(capacity * sizeof(int64_t));
    m->values = (int64_t *)malloc(capacity * sizeof(int64_t));
    if (m->keys == NULL || m->values == NULL) {
        exit(1);
    }
    for (uint64_t i = 0; i < capacity; i++) {
        m->keys[i] = -1;
    }
    m->mask = capacity - 1;
}

static void map_insert(map *m, int64_t key, int64_t value) {
    uint64_t slot = ((uint64_t)key * 11400714819323198485ull) >> 43;
    slot = slot & m->mask;
    while (m->keys[slot] != -1) {
        slot = (slot + 1) & m->mask;
    }
    m->keys[slot] = key;
    m->values[slot] = value;
}

static int64_t map_get(const map *m, int64_t key) {
    uint64_t slot = ((uint64_t)key * 11400714819323198485ull) >> 43;
    slot = slot & m->mask;
    while (m->keys[slot] != key) {
        slot = (slot + 1) & m->mask;
    }
    return m->values[slot];
}

int main(void) {
    const int64_t n = 1000000;
    int64_t *values = (int64_t *)malloc((size_t)n * sizeof(int64_t));
    if (values == NULL) {
        return 1;
    }
    for (int64_t i = 0; i < n; i++) {
        values[i] = i * 3 - 7;
    }

    map m;
    map_init(&m, 2097152);
    for (int64_t i = 0; i < n; i++) {
        map_insert(&m, i, values[i]);
    }

    int64_t sum = 0;
    for (int64_t i = 0; i < n; i++) {
        sum += map_get(&m, i);
    }

    int64_t total = 0;
    for (uint64_t i = 0; i < m.mask + 1; i++) {
        if (m.keys[i] != -1) {
            total += m.values[i];
        }
    }
    printf("checksum=%lld,%lld\n", (long long)sum, (long long)total);
    free(values);
    free(m.keys);
    free(m.values);
    return 0;
}
