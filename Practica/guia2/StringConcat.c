#include <stdio.h>
#include <stdlib.h>

char* concatStrings(char* s1, char* s2) {
    if (s1 == NULL) s1 = "";
    if (s2 == NULL) s2 = "";

    int len1 = stringLength(s1);
    int len2 = stringLength(s2);

    char* result = malloc(len1 + len2 + 1); 
    if (result == NULL) return NULL;

    char* ptr = result;

    for (int i = 0; i < len1; i++) *(ptr++) = *(s1 + i);
    for (int i = 0; i < len2; i++) *(ptr++) = *(s2 + i);
    *ptr = '\0';

    return result;
}
