#include <stdio.h>

#include <stdio.h>
#include <stdlib.h>
#include <string.h>

static void bad11(void) {
    int x;
    if (x == 123) puts("equal");
}

//variable sin inicializar. Solucion: inicializarla


//-------------------------------------------------




static void bad12(void) {
    size_t huge = (size_t)1 << 62;
    char *p = (char*)malloc(huge);
    p[0] = 'x'; // maybe NULL deref
    free(p);
}


// De nuevo, malloc no guarda valores extremadamente grandes


static void sol12(void) {
    size_t huge = (size_t)1 << 62;
    char *p = (char*)malloc(huge);
    if (!p) {
        perror("malloc failed");
        return;
    }
    p[0] = 'x';
    free(p);
}

//-------------------------------------------------



static void bad13(void) {
    char *p = (char*)malloc(10);
    if (!p) { perror("malloc"); return; }
    p = (char*)realloc(p, SIZE_MAX/4);
    if (!p) {
        puts("realloc failed");
        return;
    }
    free(p);
}

//si realloc falla, se pierde la referencia a la memoria original

static void sol13(void) {
    char *p = (char*)malloc(10);
    if (!p) { perror("malloc"); return; }
    
    char *temp = (char*)realloc(p, SIZE_MAX/4);
    if (!temp) {
        puts("realloc failed");
        free(p); 
        return;
    }
    p = temp;
    free(p);
}


//-------------------------------------------------



static void bad14(void) {
    char buf[16] = "abcdefgh";
    memcpy(buf+2, buf, 8); // overlap -> UB
    puts(buf);
}

// buf+2 aumenta el puntero, y empieza a copiar el original y se superponen.

static void sol14(void) {
    char buf[16] = "abcdefgh";
    char buf2[16] = "";
    memcpy(buf2, buf, 8);
    puts(buf2);
}

//o usar memmove (copia de derecha a izquierda) no entendi

//-------------------------------------------------



static void bad15(void) {
    char buf[16];
    const char *a = "0123456789";
    const char *b = "ABCDEFGHIJ";
    // can overflow
    sprintf(buf, "%s %s", a, b);
    puts(buf);
}

// quiere copiar 22 bytes en 16, overflow

//se puede extender el buffer o:

static void sol15(void) {
    char buf[16];
    const char *a = "0123456789";
    const char *b = "ABCDEFGHIJ";
    snprintf(buf, sizeof(buf), "%s %s", a, b);
    puts(buf);
}