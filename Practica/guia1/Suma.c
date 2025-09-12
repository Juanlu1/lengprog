#include <stdio.h>


int main() {
    int asker;
    int result = 0;

    printf("Ingrese un numero: ");
    scanf("%d", &asker);

    for(int i = 0; i <= asker; i++){
        result += i;
    }

   // int helper = 0;
   
   // while(helper<asker){
   //     helper += 1;
   //     result += helper;
   // }

   printf("%d", result);


}