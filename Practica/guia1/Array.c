#include <stdio.h>

int main() {
    int arrayLarge;
    printf("Ingrese el largo del array: ");
    scanf("%d", &arrayLarge);

    int nums[arrayLarge];
    int result[arrayLarge];

    for (int i = 0; i < arrayLarge; i++) {
        printf("Ingrese un numero del array: ");
        scanf("%d", &nums[i]);
    }

    for (int i = 0; i < arrayLarge; i++) {
        result[(i + 1) % arrayLarge] = nums[i];
    }

    for (int i = 0; i < arrayLarge; i++) {
        printf("%d ", result[i]);
    }
}
