#include <stdio.h>
#include <ctype.h>

#define MAX_LEN 15

int main() {
    FILE *file = fopen("archivo.txt", "r");

    int freq[27] = {0};
    int c;
    #define FIRST_LETTER 'a'

    while ((c = fgetc(file)) != EOF) {
        if (isalpha(c)) {
            c = tolower(c);
            freq[c - FIRST_LETTER]++;
        }
    }

    fclose(file);

    for (int i = 0; i < 27; i++) {
        printf("%c: %d\n", FIRST_LETTER + i, freq[i]);
    }
}
