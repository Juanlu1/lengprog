#include <stdio.h>
#include <stdbool.h>
#include <string.h>

int main() {
    char str1[100];
    char str2[100];
    #define end '\0'

    printf("Ingrese el primer string: ");
    scanf("%s", str1);
    printf("Ingrese el segundo string: ");
    scanf("%s", str2);

    bool equals = true;
    if (strlen(str1) != strlen(str2)) {
        equals = false;
    } else {
        for (int i = 0; str1[i] != end; i++) {
            if (str1[i] != str2[i]) {
                equals = false;
                break;
            }
        }
    }

    if (equals) {
        printf("Strings are equal");
    } else {
        printf("Strings are different");
    }
}   