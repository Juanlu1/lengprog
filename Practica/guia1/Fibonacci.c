#include <stdio.h>


int main() {

    int asker;
    int first = 0;
    int second = 1;
    int helper;
    
    printf("Ingrese un numero: ");
    scanf("%d", &asker);

    if(asker == 0) {
        printf("0");
        return 0;   
    }

    printf("%d\n", first);

    while(asker > 1) {
        helper = second;
        second += first;
        first = helper;
        asker -= 1;
        printf("%d\n", second);
    }
    
    
}