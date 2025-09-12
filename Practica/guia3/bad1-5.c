#include <stdio.h>

#include <stdio.h>
#include <stdlib.h>
#include <string.h>
10---
11--
14-----

static void bad1(void) {
    char buf[8];
    const char *s = "AAAAAAAAAAAAAAAA";
    strcpy(buf, s);
    puts(buf);
}

//intenta copiar 17 chars en un buffer de 8

static void sol1(void) {
    char buf[17];
    const char *s = "AAAAAAAAAAAAAAAA";
    strncpy(buf, s);
    puts(buf);
}



//-------------------------------------------------


static void bad2(void) {
    char *p = malloc(8);
    if (!p) { perror("malloc"); return; }

    for (int i = 0; i <= 8; ++i)
        p[i] = 'A';

    free(p);
}

//hace malloc de 8 espacios y quiere guardar 9 "A"

static void sol2(void) {
    char *p = malloc(8);
    if (!p) { perror("malloc"); return; }

    for (int i = 0; i < 8; ++i)
        p[i] = 'A';

    free(p);
}


//-------------------------------------------------



static void bad3(void) {
    char s[4] = "abc";
    s[3] = 'x'; // overwrites '\0'
    puts(s);    // UB
}

//puts espera que haya un "/0", rompe

static void sol3(void) {
    char s[5] = "abc";
    s[3] = 'x';
    puts(s);
}


//-------------------------------------------------




static void bad4(void) {
    size_t n = SIZE_MAX / 2 + 1; //depende la compu ^64/32
    int *a = malloc(n * 2 * sizeof *a);
    if (!a) { puts("malloc failed"); return; }
    a[0] = 1;
    free(a);
}


//n es maximo. cuando se multiplica por 2 se supera el limite 


static void sol4(void) {
    size_t n = SIZE_MAX / 2 + 1;
    if (n * 2 * sizeof *a > SIZE_MAX) { puts("too big"); return; }
    int *a = malloc(n * 2 * sizeof *a);
    if (!a) { puts("malloc failed"); return; }
    a[0] = 1;
    free(a);
}

//-------------------------------------------------



static void bad5(void) {
    int len = -5;
    char *p = (char*)malloc(len);
    if (!p) { perror("malloc"); return; }
    free(p);
}

// len se convierte en size_t, que por como es en binario queda siendo un numero enorme
