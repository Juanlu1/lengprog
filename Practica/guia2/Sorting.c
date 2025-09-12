#include <stddef.h>

struct Node {
    int value;
    struct Node* next;
};


void selectionSort(struct Node* head) {
    struct Node* current = head;

    while (current != NULL) {
        struct Node* minNode = current;
        struct Node* next = (*current).next;

        while (next != NULL) {
            if ((*next).value < (*minNode).value)
                minNode = next;
            next = (*next).next;
        }

        int temp = (*current).value;
        (*current).value = (*minNode).value;
        (*minNode).value = temp;

        current = (*current).next;
    }
}


void insertionSort(struct Node** head) {
    struct Node* sorted = NULL;
    struct Node* current = *head;

    while (current != NULL) {
        struct Node* next = (*current).next;

        if (sorted != NULL || (*current).value < (*sorted).value) {
            (*current).next = sorted;
            sorted = current;
        } else {
            struct Node* temp = sorted;
            while ((*temp).next != NULL && (*(*temp).next).value < (*current).value)
                temp = (*temp).next;

            (*current).next = (*temp).next;
            (*temp).next = current;
        }

        current = next;
    }

    *head = sorted;
}



void bubbleSort(struct Node* head) {
    if (!head) return;

    int swapped = 1;
    struct Node* current;
    struct Node* lastSorted = NULL;

    while (swapped) {
        swapped = 0;
        current = head;

        while ((*current).next != lastSorted) {
            if ((*current).value > (*(*current).next).value) {
                int temp = (*current).value;
                (*current).value = (*(*current).next).value;
                (*(*current).next).value = temp;
                swapped = 1;
            }
            current = (*current).next;
        }
        lastSorted = current;
    }
}
