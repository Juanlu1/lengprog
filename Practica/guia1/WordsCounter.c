#include <stdio.h>
#include <stdbool.h>

int main() {
    FILE *inputFile = fopen("archivo.txt", "r");
    FILE *outputFile = fopen("archivo2.txt", "w");

    int c;
    int counter = 0;
    bool lastSpace = false;

    while ((c = fgetc(inputFile)) != EOF) {
        if (c == '\n') {
            counter ++;
            fprintf(outputFile, "%d\n", counter);
            counter = 0;
        } else if (c == ' ') {
            if (!lastSpace){
                counter ++;
                lastSpace = true;
            }
        } else {
            lastSpace = false;
        }
    }

    if (!lastSpace) {
        counter++;
    }
    if (counter > 0) {
        fprintf(outputFile, "%d\n", counter);
    }

    fclose(inputFile);
    fclose(outputFile);
}
