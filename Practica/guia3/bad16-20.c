#include <stdio.h>

#include <stdio.h>
#include <stdlib.h>
#include <string.h>


static void rec(int n){ if(n) rec(n-1); }

static void bad16(void) {
    rec(1000000000);
}

//llamada recursiva muy grande. limitar o iterar (for)

//-------------------------------------------------




static int static_x;
static void bad18(void) {
    int local;
    (void)static_x;
    free(&local);
    free(&static_x);
}

//se quiere liberar algo que no fue asignado


//-------------------------------------------------



static void bad20(void) {
    char *p = (char*)malloc(10);
    if (!p) { perror("malloc"); return; }
    char *alias = p;
    free(p);
    alias[0] = 'x';
}


// alias apunta a la memoria que fue liberada. Solucion: chau linea 41