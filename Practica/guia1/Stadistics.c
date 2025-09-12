#include <stdio.h>

int main() {
    int nums[10];
    int suma = 0;
    int max, min;

    for (int i = 0; i < 10; i++) {
        printf("Ingrese un numero: ");
        scanf("%d", &nums[i]);
        suma += nums[i];

        if (nums[i] > max) max = nums[i];
        if (nums[i] < min) min = nums[i];
    }

    double promedio = suma / 10.0;

    printf("Promedio: %.f\n", promedio);
    printf("Maximo: %d\n", max);
    printf("Minimo: %d\n", min);
}
