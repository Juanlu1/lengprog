#include <stdio.h>
#include <stdbool.h>


int main() {
    #define DIVISOR 2
    int asker;

    printf("Ingrese el numero: ");
    scanf("%d", &asker);

    bool result = asker % DIVISOR == 0;

    if(result) {
        printf("Es par");
    } else{
        printf("Es impar");
    }
}
