#include <stdio.h>

#include <stdio.h>
#include <stdlib.h>
#include <string.h>


static int* returns_local_bad(void) {
    static int x = 7;
    return &x;
}


static void try(void) {
    int *p = returns_local_bad();
    // Using p is UB
    printf("dangling value: %d\n", *p);
}






int main(int argc, char **argv) {
    try();    
    return 0;
}