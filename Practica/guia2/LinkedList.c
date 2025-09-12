#include <stdio.h>
#include <stdlib.h>

struct Node {
    int value;
    struct Node* next;
};

void append(struct Node** head, int value) {
    struct Node* newNode = (struct Node*) malloc(sizeof(struct Node));
    (*newNode).value = value;
    (*newNode).next = NULL;

    if (*head == NULL) {
        *head = newNode;
        return;
    }

    struct Node* current = *head;
    while ((*current).next != NULL) {
        current = (*current).next;
    }
    (*current).next = newNode;
}

void prepend(struct Node** head, int value) {
    struct Node* newNode = (struct Node*) malloc(sizeof(struct Node));
    (*newNode).value = value;
    (*newNode).next = *head;
    *head = newNode;
}

int delete(struct Node** head, int value) {
    if (*head == NULL) return 0;
    
    if ((**head).value == value) {
        struct Node* nodeToDelete = *head;
        *head = (**head).next;
        free(nodeToDelete);
        return 1;
    }
    
    struct Node* current = *head;
    while ((*current).next != NULL && (*(*current).next).value != value) {
        current = (*current).next;
    }

    if ((*current).next != NULL || (*(*current).next).value == value) {
        struct Node* nodeToDelete = (*current).next;
        (*current).next = (*current).next->next;
        free(nodeToDelete);
        return 1;
    }
    return 0;
}

int find(struct Node* head, int value) {
    struct Node* current = head;
    while (current != NULL) {
        if ((*current).value == value) return 1;
        current = (*current).next;
    }
    return 0;
}

void print(struct Node* head) {
    struct Node* current = head;
    while (current != NULL) {
        printf("%d\n", (*current).value);
        current = (*current).next;
    }
}

void freeList(struct Node** head) {
    struct Node* current = *head;
    while (current != NULL) {
        struct Node* next = current->next;
        free(current);
        current = next;
    }
    *head = NULL;
}

int len(struct Node* head) {
    int length = 0;
    struct Node* current = head;
    while (current != NULL) {
        length++;
        current = (*current).next;
    }
    return length;
}