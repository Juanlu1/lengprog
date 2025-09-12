#include <stdio.h>

int main() {
    FILE *file;
    char c;

    int lines = 0;
    int spaces = 0;
    int tabs = 0;

    file = fopen("archivo.txt", "r");

    while ((c = fgetc(file)) != EOF) {
        if (c == '\n') lines++;
        else if (c == ' ') spaces++;
        else if (c == '\t') tabs++;
    }

    fclose(file);

    printf("Cantidad de lineas: %d\n", lines);
    printf("Cantidad de espacios: %d\n", spaces);
    printf("Cantidad de tabs : %d\n", tabs);
}
