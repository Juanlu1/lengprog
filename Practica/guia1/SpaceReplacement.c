#include <stdio.h>
#include <stdbool.h>

int main() {
    FILE *inputFile = fopen("archivo.txt", "r");
    FILE *outputFile = fopen("archivo2.txt", "w");

    int c;
    bool multiSpaces = false;

    while ((c = fgetc(inputFile)) != EOF) {
        if (c == ' ') {
            if (!multiSpaces) {
                fputc(c, outputFile);
                multiSpaces = true;
            }
        } else {
            fputc(c, outputFile);
            multiSpaces = false;
        }
    }

    fclose(inputFile);
    fclose(outputFile);
}
