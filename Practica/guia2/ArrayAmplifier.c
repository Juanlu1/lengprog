#include <stdio.h>

int* expandIntArray(int* arr, int newSize) {
    int* newArr = realloc(arr, newSize * sizeof(int));
    return newArr;
}
