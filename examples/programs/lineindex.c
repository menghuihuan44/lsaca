/* lineindex.c -- C counterpart of lineindex.ls.
 *
 * It implements the same two-pass line index: split the text into owned
 * lines, measure them, then answer every query through the line array. The
 * output is byte-identical to the lsaca program.
 */

#include <errno.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#ifdef _WIN32
#include <fcntl.h>
#include <io.h>
#endif

typedef struct {
    char *data;
    size_t len;
    size_t cap;
} Buffer;

typedef struct {
    char **data;
    size_t len;
    size_t cap;
} LineList;

static void out_of_memory(void) {
    fputs("out of memory\n", stderr);
    exit(1);
}

static void buffer_init(Buffer *buffer) {
    buffer->data = NULL;
    buffer->len = 0;
    buffer->cap = 0;
}

static void buffer_free(Buffer *buffer) {
    free(buffer->data);
    buffer->data = NULL;
    buffer->len = 0;
    buffer->cap = 0;
}

static void buffer_append(Buffer *buffer, const char *data, size_t length) {
    if (buffer->len + length + 1 > buffer->cap) {
        size_t cap = buffer->cap == 0 ? 256 : buffer->cap;
        while (cap < buffer->len + length + 1) {
            cap *= 2;
        }
        char *grown = realloc(buffer->data, cap);
        if (grown == NULL) {
            out_of_memory();
        }
        buffer->data = grown;
        buffer->cap = cap;
    }
    memcpy(buffer->data + buffer->len, data, length);
    buffer->len += length;
    buffer->data[buffer->len] = '\0';
}

static void line_list_init(LineList *lines) {
    lines->data = NULL;
    lines->len = 0;
    lines->cap = 0;
}

static void line_list_free(LineList *lines) {
    size_t index;
    for (index = 0; index < lines->len; index++) {
        free(lines->data[index]);
    }
    free(lines->data);
    lines->data = NULL;
    lines->len = 0;
    lines->cap = 0;
}

static void line_list_push(LineList *lines, const char *start, size_t length) {
    char *copy;
    if (lines->len == lines->cap) {
        size_t cap = lines->cap == 0 ? 16 : lines->cap * 2;
        char **grown = realloc(lines->data, cap * sizeof(char *));
        if (grown == NULL) {
            out_of_memory();
        }
        lines->data = grown;
        lines->cap = cap;
    }
    copy = malloc(length + 1);
    if (copy == NULL) {
        out_of_memory();
    }
    if (length > 0) {
        memcpy(copy, start, length);
    }
    copy[length] = '\0';
    lines->data[lines->len] = copy;
    lines->len += 1;
}

/* Matches String::lines in the lsaca standard library: split on LF, strip one
 * CR before each LF, and keep a final segment that has no terminating LF. */
static void split_lines(const char *text, size_t length, LineList *lines) {
    size_t start = 0;
    size_t index;
    for (index = 0; index < length; index++) {
        if (text[index] == '\n') {
            size_t end = index;
            if (end > start && text[end - 1] == '\r') {
                end -= 1;
            }
            line_list_push(lines, text + start, end - start);
            start = index + 1;
        }
    }
    if (start < length) {
        line_list_push(lines, text + start, length - start);
    }
}

static int ascii_alphanumeric(unsigned char value) {
    return (value >= 'A' && value <= 'Z') || (value >= 'a' && value <= 'z') ||
           (value >= '0' && value <= '9');
}

static size_t word_count(const char *line) {
    const unsigned char *cursor = (const unsigned char *)line;
    size_t total = 0;
    int inside = 0;
    while (*cursor != '\0') {
        if (ascii_alphanumeric(*cursor)) {
            if (!inside) {
                total += 1;
                inside = 1;
            }
        } else {
            inside = 0;
        }
        cursor += 1;
    }
    return total;
}

static size_t count_matches(const LineList *lines, const char *needle) {
    size_t matches = 0;
    size_t index;
    for (index = 0; index < lines->len; index++) {
        if (strstr(lines->data[index], needle) != NULL) {
            matches += 1;
        }
    }
    return matches;
}

static void print_matches(const LineList *lines, const char *needle) {
    size_t index;
    for (index = 0; index < lines->len; index++) {
        if (strstr(lines->data[index], needle) != NULL) {
            printf("  %zu: %s\n", index + 1, lines->data[index]);
        }
    }
}

static const char *first_containing(const LineList *lines, const char *needle) {
    size_t index;
    for (index = 0; index < lines->len; index++) {
        if (strstr(lines->data[index], needle) != NULL) {
            return lines->data[index];
        }
    }
    return NULL;
}

static const char *line_at(const LineList *lines, size_t number) {
    if (number == 0 || number > lines->len) {
        return NULL;
    }
    return lines->data[number - 1];
}

static void print_report(const char *text, size_t length) {
    LineList lines;
    size_t words = 0;
    size_t longest_number = 0;
    size_t longest_len = 0;
    size_t index;
    static const char *const keywords[] = {"line", "the", "zebra"};
    const char *first;
    const char *found;

    line_list_init(&lines);
    split_lines(text, length, &lines);

    for (index = 0; index < lines.len; index++) {
        size_t size = strlen(lines.data[index]);
        words += word_count(lines.data[index]);
        if (size > longest_len) {
            longest_len = size;
            longest_number = index + 1;
        }
    }

    printf("lines: %zu\n", lines.len);
    printf("bytes: %zu\n", length);
    printf("words: %zu\n", words);
    printf("longest line: %zu (%zu bytes)\n", longest_number, longest_len);
    printf("index entries: %zu\n", lines.len);
    printf("word counts:\n");
    for (index = 0; index < lines.len; index++) {
        printf("  %zu: %zu\n", index + 1, word_count(lines.data[index]));
    }

    for (index = 0; index < sizeof(keywords) / sizeof(keywords[0]); index++) {
        size_t matches = count_matches(&lines, keywords[index]);
        if (matches == 0) {
            printf("keyword \"%s\": no match\n", keywords[index]);
        } else {
            printf("keyword \"%s\": %zu matches\n", keywords[index], matches);
            print_matches(&lines, keywords[index]);
        }
    }

    first = first_containing(&lines, "borrowed");
    if (first != NULL) {
        printf("first line with \"borrowed\":\n");
        printf("  %s\n", first);
    } else {
        printf("first line with \"borrowed\": none\n");
    }

    found = line_at(&lines, 3);
    if (found != NULL) {
        printf("line 3: %s\n", found);
    } else {
        printf("line 3: error: line 3 out of range\n");
    }
    found = line_at(&lines, 99);
    if (found != NULL) {
        printf("line 99: %s\n", found);
    } else {
        printf("line 99: error: line 99 out of range\n");
    }

    line_list_free(&lines);
}

static int read_file(const char *path, Buffer *content) {
    FILE *file = fopen(path, "rb");
    char chunk[4096];
    size_t got;
    if (file == NULL) {
        return 0;
    }
    while ((got = fread(chunk, 1, sizeof(chunk), file)) > 0) {
        buffer_append(content, chunk, got);
    }
    if (ferror(file)) {
        int saved = errno;
        fclose(file);
        errno = saved;
        return 0;
    }
    fclose(file);
    return 1;
}

static const char *embedded_text(void) {
    return "A line index keeps borrowed views over owned lines.\n"
           "The first pass owns the text and splits it into lines.\n"
           "The second pass reads the borrowed view without copying.\n"
           "Borrowed line views stay valid because the owned text never moves.\n"
           "Each view is a shared reference; the index owns no line.\n"
           "Word counts, keyword matches and the longest line use the view.\n"
           "A missing keyword returns None and a bad line number returns an error.\n"
           "Index entries are counted in order, so the report is deterministic.\n"
           "The final section prints every line's word count in order.\n"
           "End of the embedded line index.\n";
}

int main(int argc, char **argv) {
    const char *text = embedded_text();
#ifdef _WIN32
    _setmode(_fileno(stdout), _O_BINARY);
#endif
    printf("line index\n");
    print_report(text, strlen(text));

    if (argc > 1) {
        Buffer content;
        buffer_init(&content);
        printf("file: %s\n", argv[1]);
        if (read_file(argv[1], &content)) {
            print_report(content.data == NULL ? "" : content.data, content.len);
        } else {
            printf("file read error: %s (os error %d)\n", strerror(errno), errno);
        }
        buffer_free(&content);
    }
    return 0;
}
