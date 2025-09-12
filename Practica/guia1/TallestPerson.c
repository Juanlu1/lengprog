#include <stdio.h>

struct Person {
    char name[50];
    int age;
    float height;
};

int main() {
    struct Person people[5];

    for (int i = 0; i < 5; i++) {
        printf("enter name: ");
        scanf("%s", people[i].name);

        printf("enter age: ");
        scanf("%d", &people[i].age);

        printf("enter height: ");
        scanf("%f", &people[i].height);
    }

    int index_max = 0;
    for (int i = 1; i < 5; i++) {
        if (people[i].height > people[index_max].height) {
            index_max = i;
        }
    }

    printf("Name: %s\nAge: %d\nHeight: %.2fcm\n",
           people[index_max].name, people[index_max].age, people[index_max].height);
}
