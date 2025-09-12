#include <stdio.h>


int main() {
    int arrayLarge;
    printf("Ingrese el largo del array: ");
    scanf("%d", &arrayLarge);
    
    int *array = malloc(arrayLarge * sizeof(int));
    
    #define base 2

    for(int i = 0; i < arrayLarge; i++){
        array[i] = base + base*i;
    }

    for (int i = 0; i < arrayLarge; i++) {
        printf("%d ", array[i]);
    }

    free(array);
}