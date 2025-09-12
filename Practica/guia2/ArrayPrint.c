#include <stdio.h>

void printArray(int* arr, int size) {
    int* ptr = arr;
    for (int i = 0; i < size; i++) {
        printf("%d ", *(ptr + i));
    }
    printf("\n");
}
