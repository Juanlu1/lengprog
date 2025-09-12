#include <stdio.h>


int main() {

    int asker;
    int result = 1;
    #define end 0

    printf("Ingrese un numero: ");
    scanf("%d", &asker);

    while(asker > end) {
        result *= asker;
        asker -= 1;
    }
    
    printf("%d", result);
}