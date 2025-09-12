#include <stdio.h>

#include <stdio.h>
#include <stdlib.h>
#include <string.h>



static void bad6(void) {
    int *p = (int*)malloc(sizeof *p);
    if (!p) { perror("malloc"); return; }
    *p = 7;
    free(p);
    *p = 42; // UAF write
}

//escribe en memoria liberada. Solucion: eliminar esa linea


//-------------------------------------------------



static void bad7(void) {
    int *p = (int*)malloc(4);
    if (!p) { perror("malloc"); return; }
    free(p);
    free(p); // double free
}


//lo vimos en clase, liberar 2 veces explota. No podes liberar algo que ya esta libre. Solucion: eliminar la linea


//-------------------------------------------------



static void bad8(void) {
    char* p = (char*)malloc(100);
    if (!p) { perror("malloc"); return; }
    // Lost reference without freeing -> leak
    p = (char*)malloc(200);
    if (!p) { perror("malloc"); return; }
    free(p);
}

// se pierde la referencia al malloc de 100. 

static void sol8(void){
    char *p = (char*)malloc(100);
    if (!p) { perror("malloc"); return; }
    free(p);
    p = (char*)malloc(200);
    if (!p) { perror("malloc"); return; }
    free(p);

}


//-------------------------------------------------



static void bad9(void) {
    char *p = (char*)malloc(10);
    if (!p) { perror("malloc"); return; }
    char *q = p + 2;
    free(q); // not the start of allocation
}


//free necesita el puntero original

static void sol9(void) {
    char *p = (char*)malloc(10);
    if (!p) { perror("malloc"); return; }
    char *q = p + 2;
    free(p);
}


//-------------------------------------------------

static int* returns_local_bad(void) {
    int x = 7;
    return &x;
}


static void bad10(void) {
    int *p = returns_local_bad();
    // Using p is UB
    printf("dangling value: %d\n", *p);
}

//x no existe fuera de la funcion

static int* returns_good(void) {
    int *p = malloc(sizeof(int));
    if (p) *p = 7;
    return p;
}

static void sol10(void) {
    int *p = returns_good();
    printf("dangling value: %d\n", *p);
}
