#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

typedef struct {
    char **lines;
    size_t count;
    const char *first;
    int label_kind;
    const char *label;
    int64_t label_value;
} LineIndex;

int main(void) {
    const int64_t n = 300000;
    char **lines = (char **)malloc(sizeof(char *) * (size_t)n);
    char **views = (char **)malloc(sizeof(char *) * (size_t)n);
    if (lines == NULL || views == NULL) {
        free(lines);
        free(views);
        return 1;
    }
    for (int64_t i = 0; i < n; i++) {
        char buffer[32];
        int length = snprintf(buffer, sizeof(buffer), "%lld", (long long)i);
        lines[i] = (char *)malloc((size_t)length + 1);
        if (lines[i] == NULL) {
            return 1;
        }
        memcpy(lines[i], buffer, (size_t)length + 1);
        views[i] = lines[i];
    }
    LineIndex index;
    index.lines = views;
    index.count = (size_t)n;
    index.first = views[0];
    index.label_kind = 1;
    index.label = views[0];
    index.label_value = 0;
    int64_t total = 0;
    for (size_t i = 0; i < index.count; i++) {
        total += (int64_t)strlen(index.lines[i]);
    }
    int64_t first_len = (int64_t)strlen(index.first);
    int64_t label_len = index.label_kind == 1 ? (int64_t)strlen(index.label) : index.label_value;
    printf("checksum=%lld,%zu,%lld\n", (long long)total, index.count, (long long)(first_len + label_len));
    for (int64_t i = 0; i < n; i++) {
        free(lines[i]);
    }
    free(views);
    free(lines);
    return 0;
}
