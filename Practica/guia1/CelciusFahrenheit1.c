#include <stdio.h>

int main() {
    #define celsius_fin 300
    int pasos;
    float incremento;
    float celsius, fahrenheit;
    #define multiplier 9
    #define divisor 5
    #define shift 32

    printf("Ingrese la cantidad de pasos: ");
    scanf("%d", &pasos);

    incremento = 300 / pasos;
    celsius = 0;

    printf("Celsius\tFahrenheit\n");

    for (int i = 0; i <= pasos; i++) {
        fahrenheit = (celsius * multiplier / divisor) + shift;
        printf("%.2f.   %.2f.   ", celsius, fahrenheit);
        celsius += incremento;  
    }

}
