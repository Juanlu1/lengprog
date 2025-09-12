#include <stdio.h>
#include <ctype.h>

#define MAX_LEN 15

int main() {
    FILE *file = fopen("archivo.txt", "r");

    #define LIMIT 15

    int freq[LIMIT] = {0};
    int c;
    int wordLen = 0;

    while ((c = fgetc(file)) != EOF) {
        if (isalpha(c)) {
            wordLen++;
        } else {
            if (wordLen > 0 && wordLen <= LIMIT) {
                freq[wordLen - 1]++;
            }
            wordLen = 0;
        }
    }

    if (wordLen > 0 && wordLen <= LIMIT) {
        freq[wordLen - 1]++;
    }

    fclose(file);

    for (int i = 0; i < LIMIT; i++) {
        printf("%d | ", i + 1);
        for (int j = 0; j < freq[i]; j++) {
            printf("#");
        }
        printf("\n");
    }

}
