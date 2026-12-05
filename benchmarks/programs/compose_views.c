#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>

typedef struct {
    const int64_t *value;
    int64_t weight;
} Entry;

typedef struct {
    Entry *entries;
    size_t len;
    size_t cap;
    const int64_t *first;
} View;

static void push_entry(View *view, Entry entry) {
    if (view->len == view->cap) {
        size_t cap = view->cap ? view->cap * 2 : 16;
        Entry *grown = realloc(view->entries, cap * sizeof(Entry));
        if (grown == NULL) {
            fprintf(stderr, "out of memory\n");
            exit(1);
        }
        view->entries = grown;
        view->cap = cap;
    }
    view->entries[view->len++] = entry;
}

static View build(const int64_t *values, size_t len) {
    View view = {0};
    for (size_t index = 0; index < len; ++index) {
        Entry entry = {&values[index], (int64_t)(index % 7)};
        push_entry(&view, entry);
    }
    view.first = len > 0 ? &values[0] : NULL;
    return view;
}

static int64_t weighted(const View *view) {
    int64_t total = 0;
    for (size_t index = 0; index < view->len; ++index) {
        total += *view->entries[index].value * view->entries[index].weight;
    }
    return total;
}

int main(void) {
    const size_t count = 2000000;
    int64_t *values = malloc(count * sizeof(int64_t));
    if (values == NULL) {
        fprintf(stderr, "out of memory\n");
        return 1;
    }
    for (size_t index = 0; index < count; ++index) {
        values[index] = (int64_t)index;
    }

    View view = build(values, count);
    int64_t weighted_total = weighted(&view);
    const int64_t *first = view.first;

    int64_t view_sum = 0;
    for (size_t position = 0; position < count; ++position) {
        view_sum += values[position];
    }

    int64_t closure_total = view_sum + *first;
    int64_t tagged_sum = values[1] * 1 + values[2] * 2;
    int64_t first_value = *first;
    free(view.entries);
    free(values);
    printf("checksum=%lld,%lld,%lld,%lld,%lld\n", (long long)weighted_total,
           (long long)view_sum, (long long)closure_total, (long long)tagged_sum,
           (long long)first_value);
    return 0;
}
