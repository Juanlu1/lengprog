#include <stdio.h>

int main() {
    FILE *file;
    char line[512];

    file = fopen("archivo.txt", "r");

    while (fgets(line, sizeof(line), file)) {
        printf("%s", line);
    }

    fclose(file);
}
